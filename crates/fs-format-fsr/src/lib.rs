//! `fs-format-fsr`: the self-record of a repo, `.fs/repo.toml`, format `fsr/1`.
//!
//! Every repo says about itself what only it can say; tools DISCOVER repos by reading these records and nobody keeps a master list. A catalog (installer
//! library, format directory, program list) is a VIEW built from the records and the index releases, never a source of facts. The reader is pure: text in,
//! a [`Record`] or a list of faults out. Rules: closed keys (an unknown key is a fault), bounded values, a missing key means "not listed" and never a
//! default text, and a key may only ADD a check (this version has no key that could remove one). Define once: where a repo already has a description file
//! (`program.toml` of a program, the sheet of a module) the catalog reads it THERE; the catalog keys of the record are refused for those repos.
//!
//! Pattern: Value Object + pure Parser (no file, no clock, no network).

#![forbid(unsafe_code)]

mod record;

pub use record::{FORMAT, KINDS, MAX_DESCRIPTION, MAX_TEXT, MAX_TITLE, PATH, Record, parse, plain};
