//! Drop only fully hidden popup windows. Their renderer owns swap-chain
//! buffers and sprite textures even after the native window is hidden.
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Cache {
    hidden: HashMap<isize, (u64, Instant)>,
}

impl Cache {
    pub(super) fn expired(&mut self, hwnd: isize, generation: u64, hidden: bool, now: Instant, fullscreen: bool) -> bool {
        if !hidden || hwnd == 0 {
            self.hidden.remove(&hwnd);
            return false;
        }
        let entry = self.hidden.entry(hwnd).or_insert((generation, now));
        if entry.0 != generation {
            *entry = (generation, now);
        }
        let grace = Duration::from_secs(if fullscreen { 10 } else { 60 });
        if now.duration_since(entry.1) < grace {
            return false;
        }
        self.hidden.remove(&hwnd);
        true
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_windows_expire_once_and_games_trim_earlier() {
        for (full, seconds) in [(false, 60), (true, 10)] {
            let mut c = Cache::default();
            let t = Instant::now();
            assert!(!c.expired(1, 1, true, t, full));
            assert!(!c.expired(1, 1, true, t + Duration::from_secs(seconds - 1), full));
            assert!(c.expired(1, 1, true, t + Duration::from_secs(seconds), full));
            assert!(c.hidden.is_empty());
        }
    }
    #[test]
    fn activity_and_reopen_between_ticks_restart_the_grace_period() {
        let mut c = Cache::default();
        let t = Instant::now();
        let later = t + Duration::from_secs(75);
        assert!(!c.expired(1, 1, true, t, false));
        assert!(!c.expired(2, 1, true, t, false));
        assert!(!c.expired(1, 1, false, later, true));
        assert!(!c.expired(1, 1, true, later, true));
        assert!(!c.expired(2, 2, true, later, true));
        assert!(!c.expired(0, 1, true, later, true));
    }
}
