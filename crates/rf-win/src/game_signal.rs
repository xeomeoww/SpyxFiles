use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateSemaphoreW, WaitForSingleObject};
use windows::core::PCWSTR;

pub fn name(pid: u32) -> Vec<u16> {
    format!("Local\\SpyxFiles-GameStart-{pid}\0")
        .encode_utf16()
        .collect()
}

/// Count taps even if the Dock is still drawing the previous frame. No commands, paths, keystrokes or payloads cross the boundary.
pub struct GameSignal(HANDLE);
impl GameSignal {
    pub fn new() -> windows::core::Result<Self> {
        let key = name(std::process::id());
        unsafe { CreateSemaphoreW(None, 0, 64, PCWSTR(key.as_ptr())).map(Self) }
    }
    pub fn take_toggle(&self) -> bool {
        // Two pending taps cancel. Bound work even if a sender misbehaves.
        let mut toggle = false;
        for _ in 0..64 {
            if unsafe { WaitForSingleObject(self.0, 0) } != WAIT_OBJECT_0 {
                break;
            }
            toggle = !toggle;
        }
        toggle
    }
}
impl Drop for GameSignal {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rapid_taps_preserve_toggle_parity_and_disarm() {
        use windows::{
            Win32::{Foundation::CloseHandle, System::Threading::*},
            core::PCWSTR,
        };
        let name = super::name(std::process::id());
        let dock = super::GameSignal::new().unwrap();
        assert!(!dock.take_toggle());
        unsafe {
            let h = OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, false, PCWSTR(name.as_ptr())).unwrap();
            for n in 1..=64 {
                for _ in 0..n {
                    ReleaseSemaphore(h, 1, None).unwrap();
                }
                assert_eq!(dock.take_toggle(), n % 2 == 1);
                assert!(!dock.take_toggle());
            }
            CloseHandle(h).unwrap();
            drop(dock);
            assert!(OpenSemaphoreW(SEMAPHORE_MODIFY_STATE, false, PCWSTR(name.as_ptr())).is_err());
        }
    }
}
