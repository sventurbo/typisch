//! The interface languages: English (the language of the strings in the code) and German.
//!
//! The English strings double as lookup keys: `tr!("Open Folder…")` shows that exact text in
//! English and the dictionary's translation otherwise. A missing translation falls back to the
//! English text, so the interface never breaks — it just stays English until translated.
//!
//! Every crate has its own [`Dictionary`] for the strings in its code and its own `tr!` macro
//! that looks them up there. This one holds the core's strings; the desktop app's dictionary
//! falls back to it, so a text the core translates needs no second entry there.

mod de_core;
mod de_git;
mod de_templates;

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::OnceLock;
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

/// The active language, shared by all crates. Only ever changed at startup and from the settings.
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

/// An English UI string and its German text.
pub type Entry = (&'static str, &'static str);

/// The German texts for one crate's English UI strings.
pub struct Dictionary {
    groups: &'static [&'static [Entry]],
    /// Asked for a text this dictionary lacks: the core's, for the desktop app's.
    fallback: Option<&'static Dictionary>,
    map: OnceLock<HashMap<&'static str, &'static str>>,
}

impl Dictionary {
    pub const fn new(groups: &'static [&'static [Entry]], fallback: Option<&'static Dictionary>) -> Self {
        Self {
            groups,
            fallback,
            map: OnceLock::new(),
        }
    }

    /// The German text for the English UI string, if it is translated.
    pub fn de(&self, en: &str) -> Option<&'static str> {
        let map = self.map.get_or_init(|| self.groups.iter().copied().flatten().copied().collect());
        map.get(en).copied().or_else(|| self.fallback?.de(en))
    }

    /// Translates an English UI string into the active language. In English the text is the key itself.
    pub fn t(&self, en: &'static str) -> &'static str {
        self.translate(lang(), en)
    }

    /// The text for the English UI string `en` in `lang`, or the English text itself as the fallback.
    pub fn translate(&self, lang: Lang, en: &'static str) -> &'static str {
        match lang {
            Lang::En => en,
            Lang::De => self.de(en).unwrap_or(en),
        }
    }

    /// Like [`Self::t`] for an English word that needs different translations in different
    /// places: `tc("View", "Mac menu")` looks up the entry `"View [Mac menu]"`.
    pub fn tc(&self, en: &'static str, context: &str) -> &'static str {
        match lang() {
            Lang::En => en,
            Lang::De => self
                .de(&format!("{en} [{context}]"))
                .unwrap_or_else(|| self.translate(Lang::De, en)),
        }
    }

    /// Like [`Self::t`], but fills `{name}` placeholders, because the word order differs between languages.
    pub fn tf(&self, en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
        self.fill(lang(), en, args)
    }

    /// Like [`Self::translate`], with `{name}` placeholders filled in.
    pub fn fill(&self, lang: Lang, en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
        let mut s = self.translate(lang, en).to_string();
        for (name, value) in args {
            s = s.replace(&format!("{{{name}}}"), &value.to_string());
        }
        s
    }

    /// What is wrong with the entries, for the crates' tests: every entry must be a real
    /// translation (non-empty, changed, with the same {placeholders}), and the same English
    /// text must always be translated the same way, here and in the fallback (a map would
    /// hide the conflict).
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen: HashMap<&'static str, &'static str> = HashMap::new();
        for group in self.groups {
            for &(en, de) in group.iter() {
                if de.is_empty() || en.is_empty() {
                    problems.push(format!("empty entry {en:?}"));
                }
                if de == en {
                    problems.push(format!("unchanged entry {en:?}"));
                }
                if placeholders(de) != placeholders(en) {
                    problems.push(format!("different placeholders for {en:?}"));
                }
                let before = seen.insert(en, de).or_else(|| self.fallback?.de(en));
                if before.is_some_and(|before| before != de) {
                    problems.push(format!("conflicting translations for {en:?}"));
                }
            }
        }
        problems
    }

    /// Every `tr!("…")` and `tc("…", "…")` in the `.rs` files of `src` that has no German text,
    /// with the number of strings found, for the crates' tests. A text that reads the same in
    /// both languages is not wrapped at all, so nothing stays English by accident.
    pub fn untranslated_in(&self, src: &Path) -> (usize, Vec<String>) {
        let mut missing = Vec::new();
        let mut found = 0;
        for entry in std::fs::read_dir(src).unwrap().flatten() {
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
                    if self.de(&key).is_none() {
                        missing.push(format!("{name}: {key:?}"));
                    }
                }
            }
        }
        (found, missing)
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

/// The core's strings.
pub static CORE: Dictionary = Dictionary::new(&[de_core::DE, de_git::DE], None);

/// Translates one of the core's strings into the active language (see [`Dictionary::t`]).
pub fn t(en: &'static str) -> &'static str {
    CORE.t(en)
}

/// Like [`t`], with `{name}` placeholders filled in (see [`Dictionary::tf`]).
pub fn tf(en: &'static str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    CORE.tf(en, args)
}

/// Translates one of the core's UI strings: `tr!("Pull failed")`, with placeholders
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
    fn english_shows_the_key_itself() {
        assert_eq!(CORE.translate(Lang::En, "unknown error"), "unknown error");
    }

    #[test]
    fn german_falls_back_to_english() {
        assert_eq!(
            CORE.translate(Lang::De, "This string is guaranteed never to be translated"),
            "This string is guaranteed never to be translated"
        );
    }

    #[test]
    fn placeholders_are_filled() {
        let en = "Internal compiler error: {panic}";
        assert_eq!(CORE.fill(Lang::En, en, &[("panic", &7)]), "Internal compiler error: 7");
        assert_eq!(CORE.fill(Lang::De, en, &[("panic", &7)]), "Interner Compilerfehler: 7");
    }

    #[test]
    fn a_dictionary_falls_back_to_another() {
        static OWN: Dictionary = Dictionary::new(&[&[("Open", "Öffnen")]], Some(&CORE));
        assert_eq!(OWN.translate(Lang::De, "Open"), "Öffnen");
        assert_eq!(OWN.translate(Lang::De, "unknown error"), "unbekannter Fehler");
    }

    #[test]
    fn locale_codes_are_understood() {
        assert_eq!(Lang::from_code("de-DE"), Some(Lang::De));
        assert_eq!(Lang::from_code("en_US"), Some(Lang::En));
        assert_eq!(Lang::from_code("fr"), None);
    }

    #[test]
    fn entries_are_translations() {
        let problems = CORE.problems();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn every_string_in_the_code_is_translated() {
        let (found, missing) = CORE.untranslated_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
        assert!(found > 40, "the scan found only {found} strings");
        assert!(missing.is_empty(), "without a German text:\n{}", missing.join("\n"));
    }

    /// Template names and descriptions are translated where they are shown (`i18n::t(t.name)`).
    #[test]
    fn templates_are_translated() {
        for t in crate::templates::TEMPLATES {
            assert!(CORE.de(t.description).is_some(), "no German description for {:?}", t.name);
            // "Flyer" reads the same in both languages.
            assert!(CORE.de(t.name).is_some() || t.name == "Flyer", "no German name for {:?}", t.name);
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
}
