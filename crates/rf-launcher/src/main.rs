//! Start the bundled SpyxFiles application directly.
#![windows_subsystem = "windows"]

use std::os::windows::process::CommandExt;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let Ok(me) = std::env::current_exe() else { return ExitCode::FAILURE };
    let app = me.with_file_name("current").join("spyxfiles.exe");
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    match Command::new(app).args(std::env::args_os().skip(1)).creation_flags(CREATE_NO_WINDOW).spawn() {
        Ok(child) => {
            // the app's window may come to the front: it was the user who started this
            let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(child.id()) };
            ExitCode::SUCCESS
        }
        Err(_) => ExitCode::FAILURE,
    }
}
