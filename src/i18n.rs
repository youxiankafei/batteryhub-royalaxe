//! 简体中文界面文案。
//!
//! 界面文本通过 `tr("English text")` / `trf` 查询；`lang/zh-CN.txt` 每行左侧是程序里的英文原文
//! （键），右侧是中文译文，缺失或为空时回退英文原文。`set_language("en")` 可切回英文原文
//! （供命令行 JSON）；其余选择都固定为简体中文。
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, RwLock};

/// Marks an English text for translation where it is kept in a table and translated later with
/// `tr(text)` (the test that checks `lang/zh-CN.txt` finds these too).
pub const fn n_(english: &'static str) -> &'static str {
    english
}

pub const ZH_CN: &str = include_str!("../lang/zh-CN.txt");

/// 内置语言：仅简体中文。保留该表以兼容既有调用方与测试。
pub const BUILT_IN: &[(&str, &str)] = &[("zh-CN", ZH_CN)];

static ZH_TEXTS: LazyLock<RwLock<HashMap<String, String>>> = LazyLock::new(|| RwLock::new(parse(ZH_CN).texts));
/// 默认英文原文，主程序与安装器启动时显式切到中文。
static ENGLISH: AtomicBool = AtomicBool::new(true);
/// Set by the program that runs the add-ons (the setup and the tools leave their code alone).
pub static WITH_ADDONS: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Language {
    pub code: String,
    pub name: String,
    pub texts: HashMap<String, String>,
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
}

/// Parses a language file: lines that are not `text = translation` are ignored.
pub fn parse(src: &str) -> Language {
    let mut l = Language::default();
    for line in src.lines() {
        let line = line.trim_start_matches('\u{FEFF}').trim_end();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once(" = ").or_else(|| line.strip_suffix(" =").map(|k| (k, ""))) else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "@code" => l.code = v.to_string(),
            "@name" => l.name = v.to_string(),
            _ if k.starts_with('@') => {}
            _ if !v.is_empty() => {
                l.texts.insert(unescape(k), unescape(v));
            }
            _ => {}
        }
    }
    l
}

/// What the add-ons say in `code`: an official one brings its texts with it, another add-on may
/// have `lang/<code>.txt` in its folder (the same format as BatteryHub's own files).
fn addon_texts(code: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if WITH_ADDONS.load(Ordering::Relaxed) {
        for text in crate::addons::words(code) {
            out.extend(parse(&text).texts);
        }
    }
    for folder in std::fs::read_dir(crate::addons::dir()).into_iter().flatten().flatten() {
        let Ok(files) = std::fs::read_dir(folder.path().join("lang")) else { continue };
        for f in files.flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            if name.strip_suffix(".txt").is_some_and(|c| c.eq_ignore_ascii_case(code))
                && let Ok(src) = std::fs::read_to_string(f.path())
            {
                out.extend(parse(&src).texts);
            }
        }
    }
    out
}

fn zh_texts() -> HashMap<String, String> {
    let mut texts = parse(ZH_CN).texts;
    for (key, text) in addon_texts("zh-CN") {
        texts.entry(key).or_insert(text);
    }
    texts
}

fn is_chinese(choice: &str) -> bool {
    !choice.eq_ignore_ascii_case("en")
}

/// 只有简体中文与英文原文两种状态；返回实际使用的语言码。
/// 传入的旧语言码（仅非 "en"）一律落到简体中文，兼容系统/测试里的历史取值。
pub fn set_language(choice: &str) -> String {
    let chinese = is_chinese(choice);
    if chinese {
        let texts = zh_texts();
        if let Ok(mut t) = ZH_TEXTS.write() {
            *t = texts;
        }
    }
    ENGLISH.store(!chinese, Ordering::Relaxed);
    if chinese { "zh-CN".into() } else { "en".into() }
}

/// The language in use ("en" until `set_language` is called).
pub fn current() -> String {
    if ENGLISH.load(Ordering::Relaxed) { "en".into() } else { "zh-CN".into() }
}

/// The languages offered for add-on translation files: English is the program's own text.
pub fn available() -> Vec<(String, String)> {
    vec![("zh-CN".into(), "简体中文".into())]
}

/// The translation of an English text, or the text itself.
pub fn tr(english: &str) -> String {
    if ENGLISH.load(Ordering::Relaxed) {
        return english.to_string();
    }
    ZH_TEXTS.read().ok().and_then(|t| t.get(english).cloned()).unwrap_or_else(|| english.to_string())
}

/// `tr` with `{placeholders}` filled in: `trf("{name}: {level}%", &[("name", &n), ("level", &l)])`.
pub fn trf(english: &str, args: &[(&str, &str)]) -> String {
    fill(&tr(english), args)
}

/// 中文界面的小数点为 `.`。
pub fn decimal_separator() -> char {
    '.'
}

/// 中文界面的小数点为 `.`。
pub fn decimal(x: f64, digits: usize) -> String {
    format!("{x:.digits$}")
}

pub fn fill(text: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        if let Some(j) = after.find('}') {
            let key = &after[..j];
            if !key.contains('{')
                && let Some((_, val)) = args.iter().find(|(k, _)| *k == key)
            {
                out.push_str(val);
                rest = &after[j + 1..];
                continue;
            }
        }
        out.push('{');
        rest = after;
    }
    out.push_str(rest);
    out
}

pub(crate) fn escape(s: &str) -> String {
    s.replace('\n', "\\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn zh_keys() -> BTreeSet<String> {
        parse(ZH_CN).texts.into_keys().collect()
    }

    /// Every `tr("...")` / `trf("...")` text in the sources (string literals, `\n` and `\"` read).
    fn source_keys() -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut files = vec![PathBuf::from("src/bin/taskbar.rs")];
        let dirs = ["src", "src/lab", "src/addons", "src/bin/taskbar", "installer/src", "installer/src/bin"];
        for e in dirs.iter().flat_map(|d| std::fs::read_dir(d).unwrap().flatten()) {
            if e.path().extension().is_some_and(|x| x == "rs") && !e.path().ends_with("i18n.rs") {
                files.push(e.path());
            }
        }
        for f in files {
            let src = std::fs::read_to_string(&f).unwrap();
            // The text may start on the next line (rustfmt breaks long calls).
            for pat in ["tr(", "trf(", "n_("] {
                let mut rest = src.as_str();
                while let Some(i) = rest.find(pat) {
                    let before = rest[..i].chars().last();
                    rest = &rest[i + pat.len()..];
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue; // e.g. "attr("
                    }
                    let Some(r) = rest.trim_start().strip_prefix('"') else { continue };
                    rest = r;
                    let mut s = String::new();
                    let mut chars = rest.chars();
                    while let Some(c) = chars.next() {
                        match c {
                            '"' => break,
                            '\\' => match chars.next() {
                                Some('n') => s.push('\n'),
                                Some(o) => s.push(o),
                                None => break,
                            },
                            c => s.push(c),
                        }
                    }
                    out.insert(s);
                }
            }
        }
        out
    }

    #[test]
    fn zh_cn_lists_exactly_the_texts_of_the_program() {
        let (src, zh) = (source_keys(), zh_keys());
        let missing: Vec<_> = src.difference(&zh).collect();
        let unused: Vec<_> = zh.difference(&src).collect();
        assert!(missing.is_empty(), "add to lang/zh-CN.txt: {missing:#?}");
        assert!(unused.is_empty(), "not used any more: {unused:#?}");
    }

    /// The connection texts drivers set (`via: "..."`, `.via = "..."`, also in `if` / `else` arms
    /// over several lines): drivers are not scanned for `tr(` / `n_(`, so these reach lang/zh-CN.txt
    /// through `device::CONNECTIONS`.
    fn driver_connection_texts() -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for e in std::fs::read_dir("src/drivers").unwrap().flatten().filter(|e| e.path().is_file()) {
            let src = std::fs::read_to_string(e.path()).unwrap();
            for pat in ["via:", ".via ="] {
                for (i, _) in src.match_indices(pat) {
                    let (before, value) = (&src[..i], &src[i + pat.len()..]);
                    if (pat == "via:" && before.ends_with(|c: char| c == '"' || c == '_' || c.is_alphanumeric())) || value.starts_with('=') {
                        continue; // "via:{...}" in a key, "via_name", a `==` comparison
                    }
                    // String literals up to the end of the value: a `,` or `;` outside brackets.
                    let (mut depth, mut chars) = (0, value.chars());
                    while let Some(c) = chars.next() {
                        match c {
                            '"' => {
                                out.insert(chars.by_ref().take_while(|&c| c != '"').collect());
                            }
                            '(' | '{' => depth += 1,
                            ')' | '}' if depth == 0 => break,
                            ')' | '}' => depth -= 1,
                            ',' | ';' if depth == 0 => break,
                            _ => {}
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn driver_connections_are_translatable() {
        // Names of products, protocols and standards: the same in every language.
        const NAMES: [&str; 7] = ["Bluetooth", "HID", "Jabra Link 380", "Jabra Link 390", "NearLink receiver", "Xbox Wireless", "Xbox Wireless / Bluetooth"];
        let listed: BTreeSet<&str> = crate::device::CONNECTIONS.iter().copied().chain(NAMES).collect();
        let found = driver_connection_texts();
        assert!(found.contains("Logitech receiver") && found.contains("USB cable"), "{found:#?}");
        let missing: Vec<_> = found.iter().filter(|t| !listed.contains(t.as_str())).collect();
        assert!(missing.is_empty(), "add to device::CONNECTIONS (and lang/zh-CN.txt), or to NAMES if it is a name: {missing:#?}");
    }

    #[test]
    fn zh_cn_keeps_placeholders_and_line_breaks() {
        let l = parse(ZH_CN);
        assert_eq!(l.code, "zh-CN");
        assert!(!l.name.is_empty());
        let ph = |s: &str| -> BTreeSet<String> {
            let mut v = BTreeSet::new();
            let mut r = s;
            while let Some(i) = r.find('{') {
                let Some(j) = r[i..].find('}') else { break };
                v.insert(r[i..i + j + 1].to_string());
                r = &r[i + j + 1..];
            }
            v
        };
        for (k, v) in &l.texts {
            assert_eq!(ph(k), ph(v), "placeholders in lang/zh-CN.txt: {k}");
            assert_eq!(k.matches('\n').count() > 0, v.matches('\n').count() > 0, "line breaks in lang/zh-CN.txt: {k}");
        }
    }

    #[test]
    fn parse_and_fallback() {
        let l = parse("\u{FEFF}# c\n@code = zh-CN\n@name = 简体中文\nRefresh = 刷新\nEmpty =\nA\\nB = C\\nD\nnot a line\n");
        assert_eq!((l.code.as_str(), l.name.as_str()), ("zh-CN", "简体中文"));
        assert_eq!(l.texts.get("Refresh").map(String::as_str), Some("刷新"));
        assert!(!l.texts.contains_key("Empty"));
        assert_eq!(l.texts.get("A\nB").map(String::as_str), Some("C\nD"));
        assert_eq!(fill("{name}: {level}%", &[("name", "Mouse"), ("level", "40")]), "Mouse: 40%");
        assert_eq!(fill("{name}: {level}%", &[("name", "{level}"), ("level", "40")]), "{level}: 40%");
        assert_eq!(tr("Text that has no translation"), "Text that has no translation");
        assert_eq!(decimal(3.94, 1), "3.9");
    }

    #[test]
    fn only_english_opts_out_of_chinese() {
        assert!(is_chinese(""));
        assert!(is_chinese("zh-CN"));
        assert!(is_chinese("pl"));
        assert!(!is_chinese("en"));
        assert!(!is_chinese("EN"));
    }
}
