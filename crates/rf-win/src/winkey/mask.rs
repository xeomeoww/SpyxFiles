//! Mask Alt and handled chords with a neutral key. For a bare Win tap,
//! queue the mask and matching Win-up in a single ordered input batch.
//! This layer never generates a Windows-key press.

/// The key that is sent: nothing on a keyboard, nothing a program reacts to.
pub const MASK_VK: u16 = 0xE8;

/// `dwExtraInfo` of the mask key's events: "RFKY".
pub const MASK_TAG: usize = 0x5246_4B59;

/// Something that can send the mask key.
pub trait MaskSender: Send + Sync {
    /// Sends the mask key (down and up). False when the system did not take both events (a window of a higher integrity level can
    /// refuse input from a program of a lower one).
    fn send(&self) -> bool;
    /// True only if the mask pair AND matching release were queued.
    fn release_tap(&self, vk: u32) -> bool;
}

/// The real thing: `SendInput` of the mask key. Constructed by the shell host; never by a test.
pub struct SendInputMask;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_LWIN, VK_RWIN,
};

fn batch(release: Option<u32>) -> Option<([INPUT; 3], usize)> {
    let key = |vk, scan, flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: MASK_TAG } },
    };
    let mask = VIRTUAL_KEY(MASK_VK);
    let mut inputs = [key(mask, 0, KEYBD_EVENT_FLAGS(0)), key(mask, 0, KEYEVENTF_KEYUP), INPUT::default()];
    let Some(vk) = release else { return Some((inputs, 2)) };
    let (win, scan) = match vk {
        super::machine::VK_LWIN => (VK_LWIN, 0x5b),
        super::machine::VK_RWIN => (VK_RWIN, 0x5c),
        _ => return None,
    };
    inputs[2] = key(win, scan, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP);
    Some((inputs, 3))
}

fn submit(release: Option<u32>) -> bool {
    let Some((inputs, count)) = batch(release) else { return false };
    // The release is last. A partial insertion never consumes the real key-up.
    unsafe { SendInput(&inputs[..count], std::mem::size_of::<INPUT>() as i32) as usize == count }
}

impl MaskSender for SendInputMask {
    fn send(&self) -> bool { submit(None) }
    fn release_tap(&self, vk: u32) -> bool { submit(Some(vk)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_win_up_can_follow_the_mask_pair() {
        assert_eq!(batch(None).unwrap().1, 2);
        for vk in 0..=255 {
            let Some((events, count)) = batch(Some(vk)) else {
                assert!(!matches!(vk, 0x5b | 0x5c));
                continue;
            };
            assert!(matches!(vk, 0x5b | 0x5c));
            assert_eq!(count, 3);
            for (i, input) in events.into_iter().enumerate() {
                assert_eq!(input.r#type, INPUT_KEYBOARD);
                let k = unsafe { input.Anonymous.ki };
                assert_eq!(k.dwExtraInfo, MASK_TAG);
                assert_eq!(k.wVk.0, if i < 2 { MASK_VK } else { vk as u16 });
                assert_eq!(k.dwFlags, [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP][i]);
            }
        }
    }

    #[test]
    fn the_mask_key_is_the_one_no_keyboard_has() {
        assert_eq!(MASK_VK, 0xE8);
        // not a letter, a digit, a modifier, a function key or anything the chord or the Windows-key machine looks at
        for used in [0x09u16, 0x0D, 0x10, 0x11, 0x12, 0x1B, 0x25, 0x26, 0x27, 0x28, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5] {
            assert_ne!(MASK_VK, used);
        }
    }

    #[test]
    fn the_real_sender_is_a_unit_value_that_does_nothing_until_it_is_asked() {
        // (constructed only: asking it would put a key into the user's input)
        let _ = SendInputMask;
        fn is_sync<T: Send + Sync>() {}
        is_sync::<SendInputMask>();
    }
}
