//! Translated texts, stored as Fluent files in the `locales` folder.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use serde::{Deserialize, Serialize};
use unic_langid::LanguageIdentifier;

/// Languages of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// Portuguese from Portugal.
    #[serde(rename = "pt-PT")]
    Portuguese,
    /// English, also used when a text is missing in another language.
    #[serde(rename = "en")]
    English,
    /// Russian.
    #[serde(rename = "ru")]
    Russian,
    /// Spanish.
    #[serde(rename = "es")]
    Spanish,
}

impl Language {
    /// Every language, in the order of the menu.
    pub const ALL: [Self; 4] = [
        Self::Portuguese,
        Self::English,
        Self::Russian,
        Self::Spanish,
    ];

    /// Code used by the operating systems.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Portuguese => "pt-PT",
            Self::English => "en",
            Self::Russian => "ru",
            Self::Spanish => "es",
        }
    }

    /// Name of the language in the language itself.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Portuguese => "Português (Portugal)",
            Self::English => "English",
            Self::Russian => "Русский",
            Self::Spanish => "Español",
        }
    }

    /// Content of the file with the texts.
    const fn source(self) -> &'static str {
        match self {
            Self::Portuguese => include_str!("../locales/pt-PT.ftl"),
            Self::English => include_str!("../locales/en.ftl"),
            Self::Russian => include_str!("../locales/ru.ftl"),
            Self::Spanish => include_str!("../locales/es.ftl"),
        }
    }

    /// Language of the operating system, or English if we do not have it.
    pub fn of_system() -> Self {
        sys_locale::get_locale()
            .and_then(|locale| Self::matching(&locale))
            .unwrap_or(Self::English)
    }

    /// Finds the language of a code such as `pt_BR.UTF-8`, ignoring the region.
    fn matching(locale: &str) -> Option<Self> {
        let language = locale.split(['-', '_', '.']).next()?.to_lowercase();
        Self::ALL
            .into_iter()
            .find(|known| known.code().split('-').next() == Some(language.as_str()))
    }
}

/// The texts of one language.
pub struct Texts {
    language: Language,
    /// The chosen language and then English.
    bundles: Vec<FluentBundle<FluentResource>>,
}

impl Texts {
    /// Loads the texts of a language.
    pub fn new(language: Language) -> Self {
        Self {
            language,
            bundles: [language, Language::English].map(load).into(),
        }
    }

    /// Language in use.
    pub const fn language(&self) -> Language {
        self.language
    }

    /// Text without variables.
    pub fn get(&self, id: &str) -> String {
        self.format(id, &FluentArgs::new())
    }

    /// Text with one variable.
    pub fn with<'a>(&self, id: &str, name: &'a str, value: impl Into<FluentValue<'a>>) -> String {
        let mut args = FluentArgs::new();
        args.set(name, value);
        self.format(id, &args)
    }

    /// Finds the text in the first language that has it. The identifier itself
    /// is the last resort, so a missing text is visible but harmless.
    fn format(&self, id: &str, args: &FluentArgs<'_>) -> String {
        for bundle in &self.bundles {
            if let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                return bundle
                    .format_pattern(pattern, Some(args), &mut errors)
                    .into_owned();
            }
        }
        id.to_owned()
    }
}

/// Parses the file of a language.
fn load(language: Language) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.code().parse().unwrap_or_default();
    let mut bundle = FluentBundle::new(vec![id]);
    // The invisible marks around variables are meant for mixed right-to-left
    // text, which none of our languages has.
    bundle.set_use_isolating(false);
    // A file with mistakes still gives the messages that are right. A test
    // makes sure that no such file is ever released.
    let resource = FluentResource::try_new(language.source().to_owned())
        .unwrap_or_else(|(resource, _)| resource);
    bundle.add_resource_overriding(resource);
    bundle
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
    use std::collections::{BTreeMap, BTreeSet};

    /// Adds to `found` the variables used in a pattern.
    fn variables(pattern: &Pattern<&str>, found: &mut BTreeSet<String>) {
        for element in &pattern.elements {
            let PatternElement::Placeable { expression } = element else {
                continue;
            };
            let inline = match expression {
                Expression::Inline(inline) => inline,
                Expression::Select { selector, variants } => {
                    for variant in variants {
                        variables(&variant.value, found);
                    }
                    selector
                }
            };
            if let InlineExpression::VariableReference { id } = inline {
                found.insert(id.name.to_owned());
            }
        }
    }

    /// Identifiers and variables of every message of a language.
    fn messages(language: Language) -> BTreeMap<String, BTreeSet<String>> {
        let resource = fluent_syntax::parser::parse(language.source())
            .unwrap_or_else(|(_, errors)| panic!("{language:?}: {errors:?}"));
        let mut found = BTreeMap::new();
        for entry in resource.body {
            if let Entry::Message(message) = entry {
                let mut used = BTreeSet::new();
                variables(&message.value.unwrap(), &mut used);
                let repeated = found.insert(message.id.name.to_owned(), used);
                assert_eq!(repeated, None, "{language:?}: {}", message.id.name);
            }
        }
        found
    }

    #[test]
    fn every_language_has_the_same_messages() {
        let english = messages(Language::English);
        for language in Language::ALL {
            assert_eq!(messages(language), english, "{language:?}");
        }
    }

    #[test]
    fn every_identifier_in_the_code_exists() {
        let known = messages(Language::English);
        let sources = [
            include_str!("app.rs"),
            include_str!("messages.rs"),
            include_str!("play.rs"),
        ];
        // Our identifiers are the only quoted texts made of lowercase words
        // joined by hyphens that start with one of these prefixes.
        let prefixes: BTreeSet<_> = known
            .keys()
            .map(|id| id.split('-').next().unwrap())
            .collect();
        for source in sources {
            for text in source.split('"').skip(1).step_by(2) {
                let is_id = text.contains('-')
                    && text.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                    && prefixes.contains(text.split('-').next().unwrap());
                assert!(!is_id || known.contains_key(text), "{text}");
            }
        }
    }

    #[test]
    fn russian_plurals_have_three_forms() {
        let texts = Texts::new(Language::Russian);
        let count = |faces| texts.with("selection-count", "faces", faces);
        assert_eq!(count(1), "Выбрана 1 грань");
        assert_eq!(count(3), "Выбрано 3 грани");
        assert_eq!(count(11), "Выбрано 11 граней");
        assert_eq!(count(21), "Выбрана 21 грань");
    }

    #[test]
    fn system_codes_are_recognized() {
        assert_eq!(
            Language::matching("pt_BR.UTF-8"),
            Some(Language::Portuguese)
        );
        assert_eq!(Language::matching("es-MX"), Some(Language::Spanish));
        assert_eq!(Language::matching("RU"), Some(Language::Russian));
        assert_eq!(Language::matching("C"), None);
    }
}
