//! The interface languages: English (the language of the strings in the code) and German.
//!
//! The English strings double as lookup keys: `tr!("Open Folder…")` shows that exact text in
//! English and the dictionary's translation otherwise. A missing translation falls back to the
//! English text, so the interface never breaks — it just stays English until translated.

mod de_app;
mod de_git;
mod de_gitui;
mod de_ide;
mod de_menu;
mod de_misc;
mod de_refsync;
mod de_screens;
mod de_templates;
mod de_zotero;

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// A language the interface can be shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    De,
}

impl Lang {
    /// The language's own name, as the settings show it.
    pub fn name(self) -> &'static str {
        match self {
            Self::De => "Deutsch",
            Self::En => "English",
        }
    }

    /// From a locale code ("de-DE", "en_US", "de"), accepting a few near misses.
    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code.split(['-', '_']).next()?.to_lowercase().as_str() {
            "de" | "ger" | "german" | "deutsch" => Self::De,
            "en" | "eng" | "english" => Self::En,
            _ => return None,
        })
    }
}

/// The active language. Only ever changed at startup and from the settings.
static LANG: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == Lang::De as u8 {
        Lang::De
    } else {
        Lang::En
    }
}

pub fn set(lang: Lang) {
    LANG.store(lang as u8, Ordering::Relaxed);
}

/// The system's language, English when the locale is one Typisch doesn't know.
pub fn system_lang() -> Lang {
    sys_locale::get_locale().and_then(|l| Lang::from_code(&l)).unwrap_or(Lang::En)
}

/// The language the `TYPISCH_LANG` environment variable asks for (tests and screenshots).
pub fn env_lang() -> Option<Lang> {
    std::env::var("TYPISCH_LANG").ok().and_then(|l| Lang::from_code(&l))
}

/// Chosen once at startup: the `TYPISCH_LANG` environment variable, then the saved setting,
/// then the system language, then English.
pub fn init(saved: Option<Lang>) {
    set(env_lang().or(saved).unwrap_or_else(system_lang));
}

/// The German text for the English UI string, if it is translated.
pub fn de(en: &str) -> Option<&'static str> {
    DE.get(en).copied()
}

/// Translates an English UI string into the active language. In English the text is the key itself.
pub fn t(en: &'static str) -> &'static str {
    translate(lang(), en)
}

/// The text for the English UI string `en` in `lang`, or the English text itself as the fallback.
pub fn translate(lang: Lang, en: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::De => de(en).unwrap_or(en),
    }
}

/// Like [`t`] for an English word that needs different translations in different places:
/// `tc("View", "Mac menu")` looks up the entry `"View [Mac menu]"`.
pub fn tc(en: &'static str, context: &str) -> &'static str {
    match lang() {
        Lang::En => en,
        Lang::De => de(&format!("{en} [{context}]")).unwrap_or_else(|| translate(Lang::De, en)),
    }
}

/// An English month name in the active language: the release date in Cargo.toml is written in English.
pub fn month(en: &str) -> &str {
    if lang() == Lang::En {
        return en;
    }
    match en {
        "January" => "Januar",
        "February" => "Februar",
        "March" => "März",
        "May" => "Mai",
        "June" => "Juni",
        "July" => "Juli",
        "October" => "Oktober",
        "December" => "Dezember",
        same => same,
    }
}

/// The document of the built-in template with the English name `name`, if it is translated.
pub fn template_source(lang: Lang, name: &str) -> Option<&'static str> {
    match lang {
        Lang::En => None,
        Lang::De => de_templates::SOURCES.iter().find(|(n, _)| *n == name).map(|(_, source)| *source),
    }
}

/// Like [`t`], but fills `{name}` placeholders, because the word order differs between languages.
pub fn tf(en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    fill(lang(), en, args)
}

/// Like [`translate`], with `{name}` placeholders filled in.
pub fn fill(lang: Lang, en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut s = translate(lang, en).to_string();
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), &value.to_string());
    }
    s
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

type Entry = (&'static str, &'static str);

static DE: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| DE_GROUPS.iter().copied().flatten().copied().collect());

/// All dictionaries, for the map above and the tests below.
const DE_GROUPS: &[&[Entry]] = &[
    de_app::DE,
    de_git::DE,
    de_gitui::DE,
    de_ide::DE,
    de_menu::DE,
    de_misc::DE,
    de_refsync::DE,
    de_screens::DE,
    de_zotero::DE,
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn english_shows_the_key_itself() {
        assert_eq!(translate(Lang::En, "Open Folder…"), "Open Folder…");
    }

    #[test]
    fn german_falls_back_to_english() {
        assert_eq!(
            translate(Lang::De, "This string is guaranteed never to be translated"),
            "This string is guaranteed never to be translated"
        );
    }

    #[test]
    fn placeholders_are_filled() {
        assert_eq!(fill(Lang::En, "{n} results", &[("n", &7)]), "7 results");
        assert_eq!(fill(Lang::De, "{n} results", &[("n", &7)]), "7 Ergebnisse");
    }

    #[test]
    fn locale_codes_are_understood() {
        assert_eq!(Lang::from_code("de-DE"), Some(Lang::De));
        assert_eq!(Lang::from_code("en_US"), Some(Lang::En));
        assert_eq!(Lang::from_code("fr"), None);
    }

    /// Every entry must be a real translation: non-empty, changed, with the same {placeholders}.
    #[test]
    fn entries_are_translations() {
        for group in DE_GROUPS {
            for &(en, de) in group.iter() {
                assert!(!de.is_empty() && !en.is_empty(), "empty entry {en:?}");
                assert_ne!(de, en, "unchanged entry {en:?}");
                assert_eq!(placeholders(de), placeholders(en), "different placeholders for {en:?}");
            }
        }
    }

    /// The same English text must always be translated the same way (the map would hide the conflict).
    #[test]
    fn entries_are_consistent() {
        let mut seen: HashMap<&'static str, &'static str> = HashMap::new();
        for group in DE_GROUPS {
            for &(en, de) in group.iter() {
                if let Some(prev) = seen.insert(en, de) {
                    assert_eq!(prev, de, "conflicting translations for {en:?}");
                }
            }
        }
    }

    /// Every `tr!("…")` and `tc("…", "…")` in the code has a German text, so nothing stays
    /// English by accident. A text that reads the same in both languages is not wrapped at all.
    #[test]
    fn every_string_in_the_code_is_translated() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut missing = Vec::new();
        let mut found = 0;
        for entry in std::fs::read_dir(&src).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let code = std::fs::read_to_string(&path).unwrap();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            for (marker, with_context) in [("tr!(", false), ("i18n::tc(", true)] {
                for (at, _) in code.match_indices(marker) {
                    let mut rest = code[at + marker.len()..].trim_start();
                    let Some(key) = literal(&mut rest) else { continue };
                    let key = match with_context {
                        false => key,
                        true => {
                            rest = rest.trim_start().trim_start_matches(',').trim_start();
                            format!("{key} [{}]", literal(&mut rest).expect("tc needs a literal context"))
                        }
                    };
                    found += 1;
                    if !DE.contains_key(key.as_str()) {
                        missing.push(format!("{name}: {key:?}"));
                    }
                }
            }
        }
        assert!(found > 300, "the scan found only {found} strings");
        assert!(missing.is_empty(), "without a German text:\n{}", missing.join("\n"));
    }

    /// Template names and descriptions are translated where they are shown (`i18n::t(t.name)`).
    #[test]
    fn templates_are_translated() {
        for t in crate::templates::TEMPLATES {
            assert!(de(t.description).is_some(), "no German description for {:?}", t.name);
            // "Flyer" reads the same in both languages.
            assert!(de(t.name).is_some() || t.name == "Flyer", "no German name for {:?}", t.name);
            assert!(
                t.source.is_empty() || template_source(Lang::De, t.name).is_some(),
                "no German document for {:?}",
                t.name
            );
        }
        for (name, _) in de_templates::SOURCES {
            assert!(
                crate::templates::TEMPLATES.iter().any(|t| t.name == *name),
                "no template is called {name:?}"
            );
        }
    }

    /// Reads the string literal `rest` starts with and moves `rest` behind it.
    fn literal(rest: &mut &str) -> Option<String> {
        let mut chars = rest.strip_prefix('"')?.char_indices();
        let mut out = String::new();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    *rest = &rest[i + 2..];
                    return Some(out);
                }
                '\\' => match chars.next()?.1 {
                    // A backslash at the end of a line: the text goes on after the indentation.
                    '\n' => {
                        while chars.clone().next().is_some_and(|(_, c)| c.is_whitespace()) {
                            chars.next();
                        }
                    }
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    other => out.push(other),
                },
                c => out.push(c),
            }
        }
        None
    }

    fn placeholders(s: &str) -> BTreeSet<String> {
        s.match_indices('{')
            .filter_map(|(i, _)| s[i..].find('}').map(|e| s[i + 1..i + e].to_string()))
            .filter(|p| !p.is_empty())
            .collect()
    }
}
