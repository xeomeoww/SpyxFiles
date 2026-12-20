use std::ffi::OsStr;

// On Windows 11 SearchHost can take focus directly from the game, without
// StartMenuExperienceHost ever becoming the foreground process.
pub(super) fn classify(name: &OsStr) -> (bool, bool) {
    (name.eq_ignore_ascii_case("Marvel-Win64-Shipping.exe"),
     name.eq_ignore_ascii_case("StartMenuExperienceHost.exe")
         || name.eq_ignore_ascii_case("SearchHost.exe"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_start_hosts_match_exactly() {
        for name in ["SearchHost.exe", "STARtMenuExperienceHost.exe"] {
            assert_eq!(classify(name.as_ref()), (false, true));
        }
        for name in ["explorer.exe", "OtherSearchHost.exe", "SpyxFiles.exe"] {
            assert_eq!(classify(name.as_ref()), (false, false));
        }
    }
}
