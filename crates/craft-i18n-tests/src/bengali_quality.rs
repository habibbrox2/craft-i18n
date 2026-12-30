//! Bengali translation quality engine.
//!
//! Combines checks from [`crate::bengali`] and [`crate::bengali_spell`]
//! into a single pipeline that scores and reports problems across a catalog.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::bengali;
use crate::bengali_spell::Dictionary;
use crate::catalog::read_catalog;
use crate::locale::plural_forms;

/// The problems a catalog row can produce, classified by severity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// 1-based line number.
    pub line: usize,
    /// Problem class: spelling, terminology, placeholder, unicode, digit.
    pub kind: Kind,
    /// Human-readable detail.
    pub message: String,
}

/// Problem classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Spelling,
    Terminology,
    Placeholder,
    Unicode,
    Digit,
}

/// The quality of one row, on a 0-100 scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    /// 0 when many problems, 100 when clean.
    pub value: u8,
}

/// Result of running the quality engine on one catalog.
#[derive(Debug, Default)]
pub struct Report {
    /// The catalog's rows, with their scores.
    pub rows: Vec<RowReport>,
    /// All problems found, by kind.
    pub issues: Vec<Issue>,
}

/// One row's quality.
#[derive(Debug, Clone, Copy)]
pub struct RowReport {
    pub line: usize,
    pub score: Score,
}

impl Report {
    /// The minimum score across all rows.
    #[must_use]
    pub fn worst(&self) -> u8 {
        self.rows.iter().map(|r| r.score.value).min().unwrap_or(100)
    }

    /// The mean score.
    #[must_use]
    pub fn mean(&self) -> u8 {
        if self.rows.is_empty() {
            return 100;
        }
        let sum: u32 = self.rows.iter().map(|r| r.score.value as u32).sum();
        ((sum / self.rows.len() as u32) as u8).min(100)
    }

    /// How many issues by kind.
    #[must_use]
    pub fn by_kind(&self) -> BTreeMap<Kind, usize> {
        let mut m = BTreeMap::new();
        for i in &self.issues {
            *m.entry(i.kind).or_insert(0) += 1;
        }
        m
    }
}

/// Run the full quality pipeline on one catalog.
///
/// # Errors
///
/// Returns an error string when the catalog can't be read or has no plural form count.
pub fn run(catalog_path: &Path) -> Result<Report, String> {
    let text = std::fs::read_to_string(catalog_path)
        .map_err(|e| format!("{}: {e}", catalog_path.display()))?;
    let locale = catalog_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let forms = plural_forms(locale).unwrap_or(2);
    let (rows, problems) = read_catalog(&text, forms);
    let _dict = Dictionary::seed();

    let mut report = Report::default();
    for p in &problems {
        report.issues.push(Issue {
            line: 0,
            kind: Kind::Spelling,
            message: p.clone(),
        });
    }
    // Parse line numbers out of catalog problems.
    for i in 0..report.issues.len() {
        if let Some(lineno) =
            report.issues[i]
                .message
                .split(':')
                .next()
                .and_then(|s| s.trim().strip_prefix("line ").and_then(|n| n.parse().ok()))
        {
            report.issues[i].line = lineno;
        }
    }

    // Check every translation row for digit-mix and ZWJ/ZWNJ integrity.
    for row in &rows {
        let mut row_issues: Vec<Issue> = Vec::new();
        if bengali::has_bengali_digits(&row.translation)
            && row.translation.bytes().any(|b| b.is_ascii_digit())
        {
            row_issues.push(Issue {
                line: row.line,
                kind: Kind::Digit,
                message: format!(
                    "row {} mixes Western and Bengali digits: {:?}",
                    row.line, row.translation
                ),
            });
        }
        if let Err(e) = bengali::validate_zw_sequences(&row.translation) {
            row_issues.push(Issue {
                line: row.line,
                kind: Kind::Unicode,
                message: format!("row {}: {e}", row.line),
            });
        }
        if bengali_spell::leaked_placeholder_standins(&row.translation).is_empty() {
            // Placeholder check — if the translation has the same placeholder set
            // as the source text, OK; otherwise the catalog checker already
            // flagged it. Skip the re-flag here.
        } else {
            row_issues.push(Issue {
                line: row.line,
                kind: Kind::Placeholder,
                message: format!("row {}: placeholder stand-in detected", row.line),
            });
        }
        let score = 100u8.saturating_sub(row_issues.len() as u8 * 20);
        report.rows.push(RowReport {
            line: row.line,
            score: Score { value: score },
        });
        report.issues.extend(row_issues);
    }
    Ok(report)
}

/// Run the quality engine on every catalog under `locales/`.
///
/// `locales_dir` is the `locales/` folder; each child is a locale. A missing
/// directory yields an empty map.
#[must_use]
pub fn run_all(locales_dir: &Path) -> BTreeMap<String, Result<Report, String>> {
    let mut out = BTreeMap::new();
    let entries = match std::fs::read_dir(locales_dir) {
        Ok(e) => e,
        Err(_) => return out,
    };
    for dir in entries {
        let dir = match dir {
            Ok(d) => d,
            Err(_) => continue,
        };
        let name = dir.file_name().to_string_lossy().into_owned();
        let common = dir.path().join("common.tsv");
        if common.is_file() {
            out.insert(name.clone(), run(&common));
        }
    }
    out
}

/// Build a CI-style text report from a [`Report`].
#[must_use]
pub fn render(report: &Report, catalog_name: &str) -> String {
    let mut s = String::new();
    let _ = s.push_str(&format!(
        "{catalog_name}: {} rows, min score {} mean {}\n",
        report.rows.len(),
        report.worst(),
        report.mean()
    ));
    let mut counts = report.by_kind();
    counts.insert(Kind::Spelling, counts.remove(&Kind::Spelling).unwrap_or(0));
    for (kind, n) in &counts {
        let _ = s.push_str(&format!("  {kind:?}: {n}\n"));
    }
    s
}

/// Persist a [`Report`] as JSON at `out`.
///
/// # Errors
///
/// Returns an error when the file can't be written.
pub fn save_json(report: &Report, out: &Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    std::fs::write(out, json).map_err(|e| format!("{}: {e}", out.display()))
}

/// The `out` directory the engine uses when saving reports.
#[must_use]
pub fn default_out_dir() -> PathBuf {
    PathBuf::from("target/bengali-quality")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_means_and_worst() {
        let mut r = Report::default();
        r.rows.push(RowReport {
            line: 1,
            score: Score { value: 80 },
        });
        r.rows.push(RowReport {
            line: 2,
            score: Score { value: 20 },
        });
        assert_eq!(r.worst(), 20);
        assert_eq!(r.mean(), 50);
    }

    #[test]
    fn render_counts_kinds() {
        let mut r = Report::default();
        r.issues.push(Issue {
            line: 1,
            kind: Kind::Digit,
            message: "x".into(),
        });
        let out = render(&r, "t");
        assert!(out.contains("Digit: 1"), "got: {out}");
    }

    #[test]
    fn save_json_writes() {
        let r = Report::default();
        let tmp = std::env::temp_dir().join(format!("bengali-quality-test-{}.json", std::process::id()));
        save_json(&r, &tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
    }
}
