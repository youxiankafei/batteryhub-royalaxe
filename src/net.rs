//! HTTPS downloads and checksums shared by add-ons and file installs.
//!
//! Every URL must be on a GitHub host and every redirect must stay on HTTPS and on those hosts;
//! bodies are capped at `MAX_BODY`. Uses WinHTTP (part of Windows, loaded only on use) and BCrypt.
use std::ffi::c_void;

use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;
use windows::core::{HSTRING, PCWSTR};

pub use crate::report::REPO;

/// Largest download accepted.
const MAX_BODY: usize = 64 * 1024 * 1024;
/// Public key (X || Y, 64 bytes, hex) of the release-signing key, set at build time from
/// `release-signing.pub` when that file exists. None: files are checked with SHA-256 only.
const RELEASE_KEY_HEX: Option<&str> = option_env!("BH_RELEASE_KEY");

/// A download URL of one of this repository's releases (no other host, path or scheme).
pub fn is_release_asset(url: &str) -> bool {
    let prefix = format!("https://github.com/{REPO}/releases/download/");
    url.strip_prefix(&prefix).is_some_and(|rest| {
        let parts: Vec<&str> = rest.split('/').collect();
        parts.len() == 2
            && parts.iter().all(|p| !p.is_empty() && *p != "." && *p != "..")
            && rest.chars().all(|c| c.is_ascii_alphanumeric() || "._-/+".contains(c))
    })
}

/// The expected SHA-256 (lower-case hex) of `name` in a SHA256SUMS.txt.
pub fn expected_hash(sums: &str, name: &str) -> Option<String> {
    sums.lines()
        .filter_map(checksum_entry)
        .find(|(_, n)| *n == name)
        .map(|(h, _)| h.to_lowercase())
        .filter(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()))
}

fn checksum_entry(line: &str) -> Option<(&str, &str)> {
    let mut fields = line.split_whitespace();
    Some((fields.next()?, fields.next()?.trim_start_matches('*')))
}

pub fn sha256(data: &[u8]) -> Result<[u8; 32], String> {
    let mut hash = [0u8; 32];
    let st = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut hash) };
    if st.is_err() {
        return Err("SHA-256 failed".into());
    }
    Ok(hash)
}

pub fn sha256_hex(data: &[u8]) -> Result<String, String> {
    Ok(sha256(data)?.iter().map(|b| format!("{b:02x}")).collect())
}

// ---- release signatures ------------------------------------------------------------------------

fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// The release-signing public key (X || Y) built into this program, if any.
pub fn release_key() -> Option<[u8; 64]> {
    RELEASE_KEY_HEX.and_then(hex_bytes).and_then(|v| v.try_into().ok())
}

/// SHA256SUMS.txt.sig: the 64-byte signature (r || s), raw or as hex text.
pub(crate) fn decode_sig(b: &[u8]) -> Option<Vec<u8>> {
    if b.len() == 64 {
        return Some(b.to_vec());
    }
    hex_bytes(std::str::from_utf8(b).ok()?).filter(|v| v.len() == 64)
}

/// Checks an ECDSA P-256 signature (r || s) of SHA-256(`data`) with public key X || Y.
pub fn verify_signature(data: &[u8], sig: &[u8], key: &[u8; 64]) -> bool {
    let Ok(hash) = sha256(data) else { return false };
    let mut blob = Vec::with_capacity(8 + 64);
    blob.extend_from_slice(&BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend_from_slice(&32u32.to_le_bytes());
    blob.extend_from_slice(key);
    unsafe {
        let mut k = BCRYPT_KEY_HANDLE::default();
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &blob, 0).is_err() {
            return false;
        }
        let ok = BCryptVerifySignature(k, None, &hash, sig, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(k);
        ok
    }
}

// ---- WinHTTP -----------------------------------------------------------------------------------

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Hosts a download may be redirected to (GitHub's API, pages and release file servers).
pub fn trusted_host(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    h == "github.com" || h == "api.github.com" || h.ends_with(".githubusercontent.com") || h == "githubusercontent.com"
}

const MAX_HTTP_STRING_BYTES: u32 = 64 * 1024;
const MAX_REDIRECTS: usize = 5;

fn https_target(url: &str) -> Result<(&str, String), String> {
    let rest = url.strip_prefix("https://").ok_or("only https URLs are used")?;
    if url.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, '\\' | '#')) {
        return Err("invalid character in the download URL".into());
    }
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    if !host.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-')) || !trusted_host(host) {
        return Err("the download address is not on a GitHub host".into());
    }
    let path = if path.starts_with('/') { path.into() } else { format!("/{path}") };
    Ok((host, path))
}

fn redirect_target(host: &str, location: &str) -> Result<String, String> {
    let url = if location.starts_with('/') && !location.starts_with("//") { format!("https://{host}{location}") } else { location.to_string() };
    https_target(&url)?;
    Ok(url)
}

fn query_http_string(
    name: &str,
    mut query: impl FnMut(Option<&mut [u16]>, &mut u32) -> windows::core::Result<()>,
) -> Result<String, String> {
    let mut bytes = 0;
    match query(None, &mut bytes) {
        Err(e) if e.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {}
        Err(e) => return Err(format!("cannot query {name}: {e}")),
        Ok(()) => return Err(format!("missing length for {name}")),
    }
    if !(2..=MAX_HTTP_STRING_BYTES).contains(&bytes) || bytes % 2 != 0 {
        return Err(format!("invalid length for {name}"));
    }
    let mut buf = vec![0u16; bytes as usize / 2];
    query(Some(&mut buf), &mut bytes).map_err(|e| format!("cannot query {name}: {e}"))?;
    if bytes % 2 != 0 || bytes as usize / 2 > buf.len() {
        return Err(format!("invalid length for {name}"));
    }
    let value = String::from_utf16(&buf[..bytes as usize / 2]).map_err(|_| format!("invalid UTF-16 in {name}"))?;
    Ok(value.trim_end_matches('\0').to_string())
}

fn checked_response<T>(
    expected_host: &str,
    final_url: impl FnOnce() -> Result<String, String>,
    read: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let url = final_url()?;
    let (actual_host, _) = https_target(&url)?;
    if !actual_host.eq_ignore_ascii_case(expected_host) {
        return Err("WinHTTP returned a different response host".into());
    }
    read()
}

enum Response {
    Body(Vec<u8>),
    Redirect(String),
}

/// HTTPS GET. Every redirect stays on an allowed GitHub host. Errors on non-200 answers and on bodies over MAX_BODY.
pub fn http_get(url: &str) -> Result<Vec<u8>, String> {
    Ok(http_get_response(url)?.body)
}

struct HttpBody {
    body: Vec<u8>,
}

fn http_get_response(url: &str) -> Result<HttpBody, String> {
    https_target(url)?;
    unsafe {
        let session = Handle(WinHttpOpen(
            &HSTRING::from(format!("BatteryHub/{}", crate::install::VERSION)),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHTTP is not available".into());
        }
        let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000);
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        WinHttpSetOption(Some(session.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy.to_le_bytes()))
            .map_err(|e| format!("cannot disable automatic redirects: {e}"))?;
        let mut url = url.to_string();
        for hop in 0..=MAX_REDIRECTS {
            let (host, path) = https_target(&url)?;
            let connect = Handle(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0));
            if connect.0.is_null() {
                return Err(format!("cannot reach {host}"));
            }
            let request = Handle(WinHttpOpenRequest(
                connect.0,
                windows::core::w!("GET"),
                &HSTRING::from(path),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            ));
            if request.0.is_null() {
                return Err("cannot create the request".into());
            }
            let headers: Vec<u16> = "Accept: application/vnd.github+json\r\n".encode_utf16().collect();
            let _ = WinHttpAddRequestHeaders(request.0, &headers, WINHTTP_ADDREQ_FLAG_ADD);
            WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|e| format!("no connection ({})", e.message()))?;
            WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|e| format!("no answer ({})", e.message()))?;
            let response = checked_response(
                host,
                || query_http_string("the response URL", |buf, len| {
                    WinHttpQueryOption(request.0, WINHTTP_OPTION_URL, buf.map(|b| b.as_mut_ptr().cast()), len)
                }),
                || {
                    let mut status = 0u32;
                    let mut len = 4u32;
                    WinHttpQueryHeaders(
                        request.0,
                        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                        PCWSTR::null(),
                        Some((&mut status as *mut u32).cast()),
                        &mut len,
                        std::ptr::null_mut(),
                    ).map_err(|e| format!("cannot query HTTP status: {e}"))?;
                    if matches!(status, 301 | 302 | 303 | 307 | 308) {
                        if hop == MAX_REDIRECTS {
                            return Err("too many GitHub redirects".into());
                        }
                        let location = query_http_string("the redirect location", |buf, len| {
                            WinHttpQueryHeaders(
                                request.0, WINHTTP_QUERY_LOCATION, PCWSTR::null(), buf.map(|b| b.as_mut_ptr().cast()), len, std::ptr::null_mut(),
                            )
                        })?;
                        return redirect_target(host, &location).map(Response::Redirect);
                    }
                    if status != 200 {
                        return Err(if status == 404 { "not found".into() } else { format!("HTTP {status}") });
                    }
                    let mut body = Vec::new();
                    let mut buf = vec![0u8; 64 * 1024];
                    loop {
                        let mut read = 0u32;
                        WinHttpReadData(request.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut read).map_err(|e| e.message().to_string())?;
                        if read == 0 {
                            return Ok(Response::Body(body));
                        }
                        if body.len() + read as usize > MAX_BODY {
                            return Err("the download is far larger than expected - stopped".into());
                        }
                        body.extend_from_slice(&buf[..read as usize]);
                    }
                },
            )?;
            match response {
                Response::Redirect(next) => url = next,
                Response::Body(body) => return Ok(HttpBody { body }),
            }
        }
    }
    Err("too many GitHub redirects".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_lines() {
        let h = "a".repeat(64);
        let sums = format!("{h}  BatteryHub-Taskbar-Setup-v1.5.exe\n{}  other.exe\n", "b".repeat(64));
        assert_eq!(expected_hash(&sums, "BatteryHub-Taskbar-Setup-v1.5.exe"), Some(h.clone()));
        assert_eq!(expected_hash(&format!("{h} *x.exe"), "x.exe"), Some(h));
        assert_eq!(expected_hash(&sums, "missing.exe"), None);
        assert_eq!(expected_hash("zz  x.exe", "x.exe"), None); // not a SHA-256
    }

    #[test]
    fn response_url_failure_prevents_read_and_long_urls_are_supported() {
        let get_url = || query_http_string("response URL", |_, _| Err(windows::core::Error::from_hresult(windows::core::HRESULT(0x8000_4005_u32 as i32))));
        assert!(checked_response("github.com", get_url, || -> Result<(), String> { panic!("body must not be read") }).is_err());

        let url = format!("https://release-assets.githubusercontent.com/{}", "a".repeat(6000));
        let data: Vec<u16> = url.encode_utf16().chain([0]).collect();
        let get_url = || query_http_string("response URL", |buf, bytes| {
            *bytes = (data.len() * 2) as u32;
            match buf {
                Some(buf) => {
                    buf.copy_from_slice(&data);
                    Ok(())
                }
                None => Err(windows::core::Error::from_hresult(ERROR_INSUFFICIENT_BUFFER.to_hresult())),
            }
        });
        assert_eq!(checked_response("release-assets.githubusercontent.com", get_url, || Ok(vec![42])), Ok(vec![42]));
        assert!(checked_response("github.com", get_url, || -> Result<(), String> { panic!("body must not be read") }).is_err());
    }

    #[test]
    fn redirect_location_is_checked_before_following() {
        assert_eq!(redirect_target("github.com", "/new").unwrap(), "https://github.com/new");
        assert!(redirect_target("github.com", "https://release-assets.githubusercontent.com/file?signature=ok").is_ok());
        for location in ["http://github.com/file", "//example.com/file", "https://github.com@example.com/file", "https://github.com:443@example.com/file"] {
            assert!(redirect_target("github.com", location).is_err());
        }
    }

    #[test]
    fn only_github_hosts() {
        assert!(trusted_host("github.com") && trusted_host("api.github.com") && trusted_host("release-assets.githubusercontent.com"));
        assert!(!trusted_host("github.com.evil.example") && !trusted_host("evilgithubusercontent.com") && !trusted_host("example.com"));
        assert!(http_get("https://example.com/x").is_err());
        assert!(http_get("http://github.com/x").is_err());
    }

    #[test]
    fn sha256_known_value() {
        assert_eq!(sha256_hex(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn signatures_verify_and_tampering_is_caught() {
        // A throw-away key made here: sign with it, verify with its public half.
        unsafe {
            let mut k = BCRYPT_KEY_HANDLE::default();
            BCryptGenerateKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, &mut k, 256, 0).ok().unwrap();
            BCryptFinalizeKeyPair(k, 0).ok().unwrap();
            let data = b"0123  BatteryHub-Taskbar-Setup-v9.exe\n";
            let hash = sha256(data).unwrap();
            let mut sig = vec![0u8; 64];
            let mut n = 0u32;
            BCryptSignHash(k, None, &hash, Some(&mut sig), &mut n, BCRYPT_FLAGS(0)).ok().unwrap();
            let mut blob = vec![0u8; 8 + 64];
            BCryptExportKey(k, None, BCRYPT_ECCPUBLIC_BLOB, Some(&mut blob), &mut n, 0).ok().unwrap();
            let _ = BCryptDestroyKey(k);
            let key: [u8; 64] = blob[8..72].try_into().unwrap();
            assert!(verify_signature(data, &sig, &key));
            assert!(!verify_signature(b"0123  BatteryHub-Taskbar-Setup-v6.exe\n", &sig, &key));
            let mut bad = sig.clone();
            bad[5] ^= 1;
            assert!(!verify_signature(data, &bad, &key));
            let hex: String = sig.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(decode_sig(hex.as_bytes()), Some(sig));
            assert_eq!(decode_sig("€a".as_bytes()), None);
        }
    }
}
