//! Removal of the CPU temperature helper and driver installed by earlier versions.
//!
//! BatteryHub no longer reads processor temperatures. Uninstalling still removes the old helper
//! (and PawnIO, if BatteryHub installed it) because that needs administrator rights.
#![cfg(windows)]

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::{FOLDERID_ProgramFiles, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::core::{HSTRING, Owned, PCWSTR, w};

pub const REMOVE_ARG: &str = "--cpu-temp-remove";
const FOLDER: &str = "BatteryHub CPU temperature";
const EXE: &str = "batteryhub-cputemp.exe";

fn folder() -> PathBuf {
    crate::install::known_folder(&FOLDERID_ProgramFiles).join(FOLDER)
}

/// The administrator-only copy that ran the helper task, whether or not it is still there.
pub fn helper_exe() -> PathBuf {
    folder().join(EXE)
}

/// The PawnIO modules read x86 registers, so the helper was never installed on ARM.
pub fn installed() -> bool {
    cfg!(any(target_arch = "x86", target_arch = "x86_64")) && helper_exe().exists()
}

/// Runs `exe argument` with administrator rights (the UAC prompt) and waits. None when the user
/// declined or it could not start.
pub fn run_elevated(exe: &Path, argument: &str) -> Option<u32> {
    let (file, argument) = (HSTRING::from(exe.as_os_str()), HSTRING::from(argument));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(argument.as_ptr()),
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut info).ok()?;
        let process: Owned<HANDLE> = Owned::new(info.hProcess);
        let wait = WaitForSingleObject(*process, INFINITE);
        let mut code = 1;
        GetExitCodeProcess(*process, &mut code).ok()?;
        (wait == WAIT_OBJECT_0).then_some(code)
    }
}
