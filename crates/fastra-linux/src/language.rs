#[derive(Clone, Copy)]
pub(crate) struct Language(pub(crate) bool);

impl Language {
    pub(crate) fn from_environment() -> Self {
        if let Ok(value) = std::env::var("FASTRA_LANGUAGE") {
            if !value.trim().is_empty() {
                return Self::from_locales(None, Some(&value));
            }
        }
        let preferences = std::env::var("LANGUAGE").ok();
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .find_map(|name| {
                std::env::var(name)
                    .ok()
                    .filter(|value| !value.trim().is_empty())
            });
        #[cfg(windows)]
        if preferences
            .as_deref()
            .is_none_or(|value| value.trim().is_empty())
            && locale.is_none()
        {
            return Self::from_locales(None, windows_locale().as_deref());
        }
        Self::from_locales(preferences.as_deref(), locale.as_deref())
    }

    fn from_locales(preferences: Option<&str>, locale: Option<&str>) -> Self {
        fn language_code(value: &str) -> &str {
            value
                .trim()
                .split(['_', '-', '.', '@'])
                .next()
                .unwrap_or("")
        }
        if matches!(locale.map(language_code), Some("C" | "POSIX")) {
            return Self(false);
        }
        let german = preferences
            .into_iter()
            .flat_map(|value| value.split(':'))
            .chain(locale)
            .find_map(|value| match language_code(value) {
                "de" => Some(true),
                "en" | "C" | "POSIX" => Some(false),
                _ => None,
            });
        Self(german.unwrap_or(false))
    }

    pub(crate) fn text(self, de: &'static str, en: &'static str) -> &'static str {
        if self.0 {
            de
        } else {
            en
        }
    }
}

#[cfg(windows)]
fn windows_locale() -> Option<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut count, mut length) = (0, 0);
    unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut length,
        );
    }
    if !(2..=32768).contains(&length) {
        return None;
    }
    let mut buffer = vec![0; length as usize];
    let ok = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            buffer.as_mut_ptr(),
            &mut length,
        )
    };
    (ok != 0)
        .then(|| String::from_utf16_lossy(buffer.split(|unit| *unit == 0).next().unwrap_or(&[])))
}

#[cfg(test)]
mod tests {
    use super::Language;

    #[test]
    fn empty_language_keeps_the_desktop_locale() {
        assert_eq!(
            Language::from_locales(Some(""), Some("de_DE.UTF-8")).text("DE", "EN"),
            "DE"
        );
        assert_eq!(
            Language::from_locales(None, Some("en_GB.UTF-8")).text("DE", "EN"),
            "EN"
        );
    }

    #[test]
    fn c_locale_and_language_fallback_use_english() {
        for locale in ["C", "POSIX", "C.UTF-8"] {
            assert_eq!(
                Language::from_locales(Some("de"), Some(locale)).text("DE", "EN"),
                "EN"
            );
        }
        assert_eq!(
            Language::from_locales(Some("fr:C:de"), Some("de_DE")).text("DE", "EN"),
            "EN"
        );
    }

    #[test]
    fn explicit_languages_take_priority_in_order() {
        assert_eq!(
            Language::from_locales(Some("en_GB:de"), Some("de_DE")).text("DE", "EN"),
            "EN"
        );
        assert_eq!(
            Language::from_locales(Some("fr:de:en"), Some("en_GB")).text("DE", "EN"),
            "DE"
        );
        assert_eq!(
            Language::from_locales(None, Some("C.UTF-8")).text("DE", "EN"),
            "EN"
        );
    }
}
