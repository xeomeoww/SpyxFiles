// Observe only changes of foreground window. No game input or process modification.
#[derive(Default)]
pub(super) struct Watch {
    last: isize,
    armed: bool,
}

impl Watch {
    pub(super) fn armed(&self) -> bool { self.armed }
    pub(super) fn changed(&self, hwnd: isize) -> bool { hwnd != 0 && hwnd != self.last }

    pub(super) fn observe(&mut self, hwnd: isize, elevated_game: bool, start: bool) -> bool {
        if !self.changed(hwnd) { return false; }
        self.last = hwnd;
        let recover = self.armed && start;
        self.armed = elevated_game;
        recover
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_one_recovery_after_game() {
        let mut w = Watch::default();
        assert!(!w.observe(1, true, false));
        assert!(w.armed());
        assert!(!w.observe(0, false, false));
        assert!(w.observe(2, false, true));
        assert!(!w.observe(2, false, true));
        assert!(!w.armed());
    }
    #[test]
    fn leave_other_transitions_alone() {
        let mut w = Watch::default();
        assert!(!w.observe(2, false, true));
        assert!(!w.observe(1, true, false));
        assert!(!w.observe(3, false, false));
        assert!(!w.observe(2, false, true));
    }
}
