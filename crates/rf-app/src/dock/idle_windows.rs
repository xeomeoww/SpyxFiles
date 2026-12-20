//! Keep animations and their render targets intact until a popup is fully hidden.
use gpui_kit::*;
mod policy;
pub(super) use policy::Cache;
use std::time::{Instant, Duration};

impl Cache {
    fn hidden(hwnd: isize) -> bool {
        use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::IsWindowVisible};
        unsafe { !IsWindowVisible(HWND(hwnd as *mut _)).as_bool() }
    }

    pub(super) fn release(&mut self, hwnd: isize, generation: u64, idle: bool, fullscreen: bool) -> bool {
        let idle = idle && Self::hidden(hwnd);
        self.expired(hwnd, generation, idle, Instant::now(), fullscreen)
    }
}

pub(super) fn start(cx: &mut gpui_kit::App) {
    cx.spawn(async move |cx| {
        let mut cache = Cache::default();
        loop {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            if !cx.update(|cx| {
                if !cx.has_global::<super::host::Host>() { return false; }
                let full = super::host::any_fullscreen(cx);
                super::panel::trim_idle(&mut cache, full, cx);
                super::hover_preview::trim_idle(&mut cache, full, cx);
                super::tray_tip::trim_idle(&mut cache, full, cx);
                super::app_menu::trim_idle(&mut cache, full, cx);
                super::sys_menu::trim_idle(&mut cache, full, cx);
                super::island_menu::trim_idle(&mut cache, full, cx);
                true
            }) { break; }
        }
    }).detach();
}
