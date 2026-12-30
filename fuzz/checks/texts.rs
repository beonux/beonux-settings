//! Texts in French. Some hold words of other programs, so any text may come here.

use beonux_settings_core::{search, texts::Language};
use std::sync::LazyLock;

static FRENCH: LazyLock<Language> = LazyLock::new(|| Language::new("fr_FR.UTF-8"));

/// Whatever the text is, something is said, and English stays as it is.
pub fn check(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    assert!(FRENCH.is_other());
    assert_eq!(FRENCH.say(&text).is_empty(), text.is_empty(), "{text:?}");
    assert_eq!(Language::new("en_GB.UTF-8").say(&text), text);
    let _ = search::search(&text);
}
