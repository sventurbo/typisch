//! The desktop app's strings and their German texts. The language itself, and how a text is
//! looked up, live in the core (`typisch_core::i18n`); this dictionary falls back to the
//! core's, so a text the core already translates needs no entry here.

mod de_app;
mod de_gitui;
mod de_ide;
mod de_menu;
mod de_misc;
mod de_refsync;
mod de_screens;
mod de_zotero;

use typisch_core::i18n::{CORE, Dictionary};
pub use typisch_core::i18n::{Lang, env_lang, init, month, set, system_lang};

/// The desktop app's strings.
pub static DESKTOP: Dictionary = Dictionary::new(
    &[
        de_app::DE,
        de_gitui::DE,
        de_ide::DE,
        de_menu::DE,
        de_misc::DE,
        de_refsync::DE,
        de_screens::DE,
        de_zotero::DE,
    ],
    Some(&CORE),
);

/// Translates an English UI string into the active language (see [`Dictionary::t`]).
pub fn t(en: &'static str) -> &'static str {
    DESKTOP.t(en)
}

/// Like [`t`] for an English word that needs different translations in different places:
/// `tc("View", "Mac menu")` looks up the entry `"View [Mac menu]"`.
pub fn tc(en: &'static str, context: &str) -> &'static str {
    DESKTOP.tc(en, context)
}

/// Like [`t`], but fills `{name}` placeholders, because the word order differs between languages.
pub fn tf(en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    DESKTOP.tf(en, args)
}

/// Translates a UI string: `tr!("Open Folder…")`, with placeholders
/// `tr!("Sign in to {host}", host: host)`. The English text is the key and the fallback.
#[macro_export]
macro_rules! tr {
    ($key:literal) => { $crate::i18n::t($key) };
    ($key:literal, $($name:ident : $value:expr),+ $(,)?) => {
        $crate::i18n::tf($key, &[$((stringify!($name), &$value)),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled() {
        assert_eq!(DESKTOP.fill(Lang::En, "{n} results", &[("n", &7)]), "7 results");
        assert_eq!(DESKTOP.fill(Lang::De, "{n} results", &[("n", &7)]), "7 Ergebnisse");
    }

    #[test]
    fn entries_are_translations() {
        let problems = DESKTOP.problems();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn every_string_in_the_code_is_translated() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (found, missing) = DESKTOP.untranslated_in(&src);
        assert!(found > 300, "the scan found only {found} strings");
        assert!(missing.is_empty(), "without a German text:\n{}", missing.join("\n"));
    }

    /// Template names and descriptions, translated by the core, are shown here (`i18n::t(t.name)`).
    #[test]
    fn template_names_reach_the_core() {
        assert_eq!(DESKTOP.translate(Lang::De, "Invoice"), "Rechnung");
    }
}
