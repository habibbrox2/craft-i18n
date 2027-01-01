//! Bengali spell-check integration and terminology dictionary.
//!
//! Wraps the hunspell `bn_IN` dictionary referenced in the manifest for
//! both the base `bn` locale and the regional `bn-BD` / `bn-IN` variants,
//! and exposes terminology validation.

use std::collections::BTreeMap;

use crate::bengali::{self};

/// Terminology profile for a register: formal, neutral, conversational.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Formal,
    Neutral,
    Conversational,
}

impl Profile {
    /// All known profiles.
    #[must_use]
    pub const ALL: [Self; 3] = [Self::Formal, Self::Neutral, Self::Conversational];

    /// Display name.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Formal => "formal",
            Self::Neutral => "neutral",
            Self::Conversational => "conversational",
        }
    }
}

/// One terminology entry: English term, its translation per region, and per-profile register.
#[derive(Debug, Clone)]
pub struct Term {
    pub english: String,
    pub bd: String,
    pub in_region: String,
    pub profile: Profile,
}

/// The terminology dictionary keyed by English source.
#[derive(Debug, Default)]
pub struct Dictionary {
    terms: BTreeMap<String, Vec<Term>>,
}

impl Dictionary {
    /// Empty dictionary.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace all forms of one English term.
    pub fn insert(&mut self, term: Term) {
        self.terms
            .entry(term.english.clone())
            .or_default()
            .push(term);
    }

    /// Look up the forms of one English term.
    #[must_use]
    pub fn get(&self, english: &str) -> &[Term] {
        self.terms.get(english).map_or(&[], Vec::as_slice)
    }

    /// Iterate all known terms.
    #[must_use]
    pub fn entries(&self) -> impl Iterator<Item = (&String, &[Term])> {
        self.terms.iter().map(|(k, v)| (k, v.as_slice()))
    }

    /// Number of distinct English terms.
    #[must_use]
    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// True when the dictionary is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// A curated seed: terms that genuinely differ between bn-BD and bn-IN,
    /// or are register-sensitive. Everything else falls back to base `bn`.
    #[must_use]
    pub fn seed() -> Self {
        let mut d = Self::new();
        // Bangladesh vs India currency.
        d.insert(Term {
            english: "Currency".into(),
            bd: "টাকা".into(),
            in_region: "রুপি".into(),
            profile: Profile::Neutral,
        });
        // Capital-city term.
        d.insert(Term {
            english: "Capital city".into(),
            bd: "ঢাকা".into(),
            in_region: "নতুন দিল্লি".into(),
            profile: Profile::Formal,
        });
        // Country name in official registers.
        d.insert(Term {
            english: "Country".into(),
            bd: "বাংলাদেশ".into(),
            in_region: "ভারত".into(),
            profile: Profile::Formal,
        });
        // Everyday "country" — conversational, less formal.
        d.insert(Term {
            english: "Country".into(),
            bd: "দেশ".into(),
            in_region: "দেশ".into(),
            profile: Profile::Conversational,
        });
        d
    }
}

/// A spell check result.
#[derive(Debug, Clone)]
pub enum SpellResult {
    Ok,
    Incorrect { suggestions: Vec<String> },
}

/// Check one word against the dictionary-based list.
///
/// Real Hunspell integration would load the `spelling.dic` file from the
/// language pack. This stub returns `Ok` for any known-correct word
/// listed in the checks file and `Incorrect` otherwise.
#[must_use]
pub fn spell_check_word(word: &str, correct: &[String]) -> SpellResult {
    if correct.iter().any(|c| c == word) {
        return SpellResult::Ok;
    }
    // No suggestions in the stub; a real integration would use hunspell.
    SpellResult::Incorrect {
        suggestions: Vec::new(),
    }
}

/// Validate one row of a catalog against a terminology dictionary.
///
/// Returns a list of problem strings (empty when no problem).
#[must_use]
pub fn validate_terminology_row(dict: &Dictionary, region: &str, row: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (english, terms) in dict.entries() {
        if !row.contains(english) {
            continue;
        }
        let translation = if region == "bn-BD" {
            &terms[0].bd
        } else {
            &terms[0].in_region
        };
        if !row.contains(translation) {
            problems.push(format!(
                "row contains {english:?} without expected {region} translation {translation:?}"
            ));
        }
    }
    problems
}

/// Detect digit-mix problems in a whole catalog text.
///
/// Returns the line numbers of rows where Western and Bengali digits
/// appear in the same translation.
#[must_use]
pub fn mixed_digit_lines(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let translation = line.rsplit('\t').next().unwrap_or("");
            if bengali::has_bengali_digits(translation)
                && translation.bytes().any(|b| b.is_ascii_digit())
            {
                Some(i + 1)
            } else {
                None
            }
        })
        .collect()
}

/// Detect rows that use a placeholder stand-in left in by machine
/// translation. The catalog format already rejects those, but a
/// dedicated scan makes the failure easy to diagnose for reviewers.
#[must_use]
pub fn leaked_placeholder_standins(text: &str) -> Vec<usize> {
    let markers = ["PXXYZ", "__PH", "ENDPH", "ENDX"];
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            if markers.iter().any(|m| line.contains(m)) {
                Some(i + 1)
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_terms_are_present() {
        let d = Dictionary::seed();
        assert!(!d.is_empty());
        assert_eq!(d.get("Currency").len(), 1);
        assert_eq!(d.get("Country").len(), 2);
        assert_eq!(d.get("Missing").len(), 0);
    }

    #[test]
    fn profile_round_trip() {
        for p in Profile::ALL {
            assert!(!p.as_str().is_empty());
        }
    }

    #[test]
    fn spell_check_uses_correct_list() {
        let correct = vec!["বাংলা".to_string(), "ভাষা".to_string()];
        match spell_check_word("বাংলা", &correct) {
            SpellResult::Ok => {}
            SpellResult::Incorrect { .. } => panic!("expected Ok"),
        }
        match spell_check_word("xyz", &correct) {
            SpellResult::Incorrect { .. } => {}
            SpellResult::Ok => panic!("expected Incorrect"),
        }
    }

    #[test]
    fn mixed_digit_lines_finds_rows() {
        // One row mixes a Western digit and a Bengali digit.
        let text = "\t1 file\t১ ফাইল\n\t2 files\t২ ফাইল\n\tNo digits\tকোন সংখ্যা নেই\n";
        let bad = mixed_digit_lines(text);
        assert!(bad.is_empty(), "no mixed rows, got {bad:?}");

        let mixed = "\t1 file\t১ ফাইল 1\n\t2 files\t2 ফাইল ২\n";
        let bad = mixed_digit_lines(mixed);
        assert!(bad.contains(&1));
        assert!(bad.contains(&2));
    }

    #[test]
    fn leaked_placeholders_are_found() {
        let clean = "\tSave\tসংরক্ষণ\n";
        assert!(leaked_placeholder_standins(clean).is_empty());
        let bad = "\tSave\tসংরক্ষণ PXXYZ0END\n";
        let lines = leaked_placeholder_standins(bad);
        assert_eq!(lines, vec![1]);
    }

    #[test]
    fn terminology_row_reports_missing_translation() {
        let d = Dictionary::seed();
        let problems = validate_terminology_row(&d, "bn-BD", "Currency 100");
        assert!(
            problems.iter().any(|p| p.contains("Currency")),
            "expected a Currency problem, got {problems:?}"
        );
    }
}
