use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::w;

pub(super) fn configure() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(|| {
        let result = std::env::current_exe().and_then(|me| {
            std::process::Command::new(me.with_file_name("SpyxGameMode.exe"))
                .arg("--configure")
                .status()
        });
        if result.is_err() {
            unsafe {
                let _ = MessageBoxW(
                    None,
                    w!("Cannot open Game Mode setup. Please reinstall SpyxFiles."),
                    w!("SpyxFiles"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        BUSY.store(false, Ordering::Release);
    });
}
