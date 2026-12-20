#![windows_subsystem = "windows"]
// Optional single-session companion. No autostart, game injection, or key logs.
use std::{sync::Arc, thread, time::Duration};
use rf_win::winkey::{KeyService, Posted};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT},
    System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject, OpenSemaphoreW, SEMAPHORE_MODIFY_STATE, ReleaseSemaphore},
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, AllowSetForegroundWindow},
};
use windows::core::PCWSTR;

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } }
}
impl Owned {
    fn alive(&self) -> bool { unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT } }
}
fn front_pid() -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)); }
    pid
}
fn named(pid: u32, name: &str) -> bool {
    rf_win::tasklist::process_exe_path(pid)
        .is_some_and(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)))
}

use rf_win::winkey::{Clock, MaskSender, SendInputMask, SystemProbe};
use rf_win::switcher::hook::{LowLevelHook, CanaryHook};

// Keep the handler ready during the Dock animation. Decide at the actual
// release, not on a periodic foreground sample. The Dock handles its own taps.
struct GameOnly(u32);
impl MaskSender for GameOnly {
    fn send(&self) -> bool { false }
    fn release_tap(&self, vk: u32) -> bool {
        front_pid() == self.0 && SendInputMask.release_tap(vk)
    }
}

fn run() -> Option<()> {
    let mut args = std::env::args().skip(1);
    let dock: u32 = args.next()?.parse().ok()?;
    let game: u32 = args.next()?.parse().ok()?;
    let dock_handle = Owned(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, dock).ok()? });
    let game_handle = Owned(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, game).ok()? });
    if !named(dock,"spyxfiles.exe") || !named(game,"Marvel-Win64-Shipping.exe") { return None; }
    let key = rf_win::game_signal::name(dock);
    let mut service = KeyService::new(LowLevelHook::new(), Arc::new(GameOnly(game)),
        Box::new(SystemProbe), Box::new(CanaryHook::new()), Arc::new(move |post| {
        if matches!(post, Posted::StartTap) {
            let key = rf_win::game_signal::name(dock);
            if let Ok(event) = unsafe { OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, false, PCWSTR(key.as_ptr())) } {
                let event = Owned(event);
                unsafe {
                    let _ = AllowSetForegroundWindow(dock);
                    let _ = ReleaseSemaphore(event.0, 1, None);
                }
            }
        }
    }), Arc::new(Clock::real()), false);
    let mut active = false;
    while dock_handle.alive() && game_handle.alive() {
        let front = front_pid();
        // Remain installed through Dock -> game and transient null foreground.
        let enabled = (front == game || (active && (front == dock || front == 0))) && unsafe {
            OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, false, PCWSTR(key.as_ptr())).map(Owned).is_ok()
        };
        if enabled != active {
            if enabled { service.set_wanted(true, false).ok()?; } else { service.stop(); }
            active = enabled;
        }
        if active { service.heartbeat(false); }
        thread::sleep(Duration::from_millis(if active { 16 } else { 20 }));
    }
    service.stop();
    Some(())
}
fn main() {
    if run().is_none() { std::process::exit(1); }
}
