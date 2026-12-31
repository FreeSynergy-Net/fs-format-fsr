//! `fs-format-fsr`: the self-record of a repo, `.fs/repo.toml`, format `fsr/1`.
//!
//! Every repo says about itself what only it can say; tools DISCOVER repos by reading these records and nobody keeps a master list. A catalog (installer
//! library, format directory, program list) is a VIEW built from the records and the index releases, never a source of facts. The reader is pure: text in,
//! a [`Record`] or a list of faults out. Rules: closed keys (an unknown key is a fault), bounded values, a missing key means "not listed" and never a
//! default text, and a key may only ADD a check (this version has no key that could remove one). Define once: where a repo already has a description file
//! (`program.toml` of a program, the sheet of a module) the catalog reads it THERE; the catalog keys of the record are refused for those repos.
//!
//! Pattern: Value Object + pure Parser (no file, no clock, no network).

use fs_core_characters::is_format_character;
use serde::Deserialize;

/// The format word every record names.
pub const FORMAT: &str = "fsr/1";
/// Where a repo keeps its record.
pub const PATH: &str = ".fs/repo.toml";
/// The longest `title` in characters.
pub const MAX_TITLE: usize = 80;
/// The longest `description` in characters.
pub const MAX_DESCRIPTION: usize = 500;

/// The kinds of repo a catalog shows: a closed list.
pub const KINDS: [&str; 8] = [
    "program",
    "module",
    "format",
    "object",
    "connection",
    "engine",
    "tool",
    "data",
];

/// The record of one repo.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// The format word: must be [`FORMAT`].
    pub format: String,
    /// The GitHub repo name (`[a-z0-9-]{1,64}`).
    pub name: String,
    /// What people call it: `[a-z0-9-]{1,64}`, never starts with `fs-` (a display is no repo name).
    pub display: String,
    /// One of [`KINDS`]; none = not listed in a catalog.
    #[serde(default)]
    pub kind: Option<String>,
    /// A short title for a catalog (a text, at most [`MAX_TITLE`] characters); not for a program or module repo.
    #[serde(default)]
    pub title: Option<String>,
    /// An icon NAME (`[a-z0-9-]{1,64}`), never a picture.
    #[serde(default)]
    pub icon: Option<String>,
    /// A short description for a catalog (at most [`MAX_DESCRIPTION`] characters).
    #[serde(default)]
    pub description: Option<String>,
}

/// A name of `[a-z0-9-]{1,64}`.
#[must_use]
pub fn plain(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn text_fault(what: &str, text: &str, longest: usize, one_line: bool) -> Option<String> {
    if text.trim().is_empty() {
        return Some(format!("{what} is empty"));
    }
    if text.chars().count() > longest {
        return Some(format!("{what} is longer than {longest} characters"));
    }
    if one_line && text.contains('\n') {
        return Some(format!("{what} is one line"));
    }
    if text
        .chars()
        .any(|c| (c.is_control() && c != '\n') || is_format_character(c))
    {
        return Some(format!(
            "{what} has a control or invisible format character (direction marks, zero-width characters)"
        ));
    }
    None
}

/// Parses one record.
///
/// # Errors
/// Every fault, each as one line; a record with a fault is not used.
pub fn parse(text: &str) -> Result<Record, Vec<String>> {
    let record: Record = toml::from_str(text).map_err(|e| {
        vec![format!(
            "does not parse: {}",
            e.message().replace('\n', " ")
        )]
    })?;
    let mut faults = Vec::new();
    if record.format != FORMAT {
        faults.push(format!("format is {:?}, not {FORMAT:?}", record.format));
    }
    if !plain(&record.name) {
        faults.push(format!("name {:?} is not [a-z0-9-]{{1,64}}", record.name));
    }
    if !plain(&record.display) || record.display.starts_with("fs-") {
        faults.push(format!(
            "display {:?} is not [a-z0-9-]{{1,64}} or starts with fs-",
            record.display
        ));
    }
    if let Some(kind) = &record.kind {
        if !KINDS.contains(&kind.as_str()) {
            faults.push(format!("kind {kind:?} is not one of {KINDS:?}"));
        }
    }
    // define once: a program or a module has a description file that states title, icon and description (program.toml, the sheet); the record never repeats it
    let has_own_file = record
        .kind
        .as_deref()
        .is_some_and(|k| k == "program" || k == "module");
    let catalog_keys =
        record.title.is_some() || record.icon.is_some() || record.description.is_some();
    if catalog_keys && (has_own_file || record.kind.is_none()) {
        faults.push(
            "title, icon and description are only for a repo without a description file (a format, object, connection, engine, tool or data repo) and need its kind"
                .to_owned(),
        );
    }
    if let Some(icon) = &record.icon {
        if !plain(icon) {
            faults.push(format!("icon {icon:?} is not a name [a-z0-9-]{{1,64}}"));
        }
    }
    if let Some(title) = &record.title {
        faults.extend(text_fault("title", title, MAX_TITLE, true));
    }
    if let Some(description) = &record.description {
        faults.extend(text_fault(
            "description",
            description,
            MAX_DESCRIPTION,
            false,
        ));
    }
    if faults.is_empty() {
        Ok(record)
    } else {
        Err(faults)
    }
}
