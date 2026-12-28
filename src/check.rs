// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test helpers: fail when two descriptions of one thing disagree. Feature `check`.

use std::fmt;

/// What a helper found wrong, as a sentence that names both sides.
#[derive(Clone, PartialEq, Eq)]
pub struct Mismatch(String);

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// `unwrap()` in a test prints `Debug`: show the sentence itself.
impl fmt::Debug for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Mismatch {}

fn fail<T>(message: String) -> Result<T, Mismatch> {
    Err(Mismatch(message))
}

/// Fails unless the README tagline, and the card's `sentence` when there is a card, equal `description`.
///
/// The tagline is the first paragraph under the first `# ` heading; lines that are a badge, an image or
/// a one-line HTML comment are skipped, and the paragraph's lines are joined with one space.
///
/// # Errors
///
/// An empty `description`, a README with no tagline, a card that is not TOML or has no `sentence`, or
/// any text that differs.
pub fn one_sentence(description: &str, readme: &str, card: Option<&str>) -> Result<(), Mismatch> {
    if description.is_empty() {
        return fail("the Cargo description is empty".into());
    }
    let Some(tagline) = tagline(readme) else {
        return fail("the README has no paragraph under a `# ` heading".into());
    };
    same("the README tagline", &tagline, description)?;
    let Some(card) = card else { return Ok(()) };
    let table: toml::Table = match card.parse() {
        Ok(table) => table,
        Err(error) => return fail(format!("the card is not TOML: {error}")),
    };
    let Some(sentence) = table.get("sentence").and_then(|value| value.as_str()) else {
        return fail("the card has no `sentence` string".into());
    };
    same("the card sentence", sentence, description)
}

fn same(what: &str, found: &str, description: &str) -> Result<(), Mismatch> {
    if found == description {
        return Ok(());
    }
    fail(format!(
        "{what} differs from the Cargo description\n  {what}: {found}\n  description: {description}"
    ))
}

fn tagline(readme: &str) -> Option<String> {
    let mut lines = readme.lines().map(str::trim);
    lines.find(|line| line.starts_with("# "))?;
    let skipped = |line: &str| {
        line.starts_with("[![")
            || line.starts_with("![")
            || (line.starts_with("<!--") && line.ends_with("-->"))
    };
    let paragraph: Vec<&str> = lines
        .skip_while(|line| line.is_empty() || skipped(line))
        .take_while(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with("```"))
        .collect();
    (!paragraph.is_empty()).then(|| paragraph.join(" "))
}

/// Fails unless the first table under `heading` lists exactly `codes`, one row per code.
///
/// `heading` is the heading's text without its `#`s. The table's first row is its header, the second the
/// `|---|` line; in every later row the first cell is the code, with or without backticks.
///
/// # Errors
///
/// No such heading, no table before the next heading, a row whose first cell is not a code, a code
/// listed twice, or a code that is in one of the table and `codes` but not the other.
pub fn exit_table(document: &str, heading: &str, codes: &[u8]) -> Result<(), Mismatch> {
    let mut documented = Vec::new();
    for row in table_under(document, heading)?.iter().skip(2) {
        let cell = row.trim_start_matches('|').split('|').next().unwrap_or("");
        let Ok(code) = cell.trim().trim_matches('`').parse::<u8>() else {
            return fail(format!("under `{heading}`: no exit code in the row {row}"));
        };
        if documented.contains(&code) {
            return fail(format!("under `{heading}`: code {code} is listed twice"));
        }
        documented.push(code);
    }
    if let Some(code) = codes.iter().find(|code| !documented.contains(code)) {
        return fail(format!(
            "under `{heading}`: code {code} is not in the table"
        ));
    }
    if let Some(code) = documented.iter().find(|code| !codes.contains(code)) {
        return fail(format!(
            "under `{heading}`: the table lists {code}, which the program does not have"
        ));
    }
    Ok(())
}

fn table_under<'a>(document: &'a str, heading: &str) -> Result<Vec<&'a str>, Mismatch> {
    let mut fenced = false;
    let mut found = false;
    let mut rows = Vec::new();
    for line in document.lines().map(str::trim) {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if fenced {
            continue;
        }
        if found && line.starts_with('|') {
            rows.push(line);
        } else if !rows.is_empty() {
            break;
        } else if line.starts_with('#') {
            if found {
                break;
            }
            found = line.trim_start_matches('#').trim() == heading;
        }
    }
    if !found {
        return fail(format!("no heading `{heading}`"));
    }
    if rows.is_empty() {
        return fail(format!("no table under `{heading}`"));
    }
    Ok(rows)
}
