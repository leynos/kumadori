//! Strict TOML loading of the corpus manifest through `cap_std` and `camino`.
//!
//! Loading is the only place a manifest's text is read. It returns a typed
//! [`LoadError`] carrying a location and a category, never the document's
//! source text: the `toml` crate's `Display` output quotes the offending
//! line, so this module renders the error's message and computed line and
//! column instead and never stores or prints the `Display` form.

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{ambient_authority, fs_utf8::Dir};
use serde::Deserialize;
use thiserror::Error;

use crate::{
    load_vocabulary::{Vocabulary, classify},
    records::{Baseline, InputListing, Manifest},
};

/// The file name of the manifest inside the corpus directory.
pub(crate) const MANIFEST_FILE: &str = "manifest.toml";

/// The file name of the baseline register inside the corpus directory.
pub(crate) const BASELINES_FILE: &str = "baselines.toml";

/// The directory name holding corpus input files.
pub(crate) const CASES_DIR: &str = "cases";

/// The baseline register file: a top-level array of baseline records.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineRegister {
    /// Registered baselines, spelled `[[baseline]]` in the document.
    #[serde(default, rename = "baseline")]
    baselines: Vec<Baseline>,
}

/// Why a manifest could not be loaded. A variant names the file and, where the
/// failure has a position in the document, the line and column; none carries
/// source text.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum LoadError {
    /// The file could not be read from the corpus directory.
    #[error("cannot read {path}: {reason}")]
    Read {
        /// The file that could not be read.
        path: String,
        /// The operating-system reason, which names no file content.
        reason: String,
    },
    /// The document is not valid TOML.
    #[error("malformed TOML in {path} at line {line}, column {column}: {message}")]
    Syntax {
        /// The manifest file.
        path: String,
        /// One-based line of the reported span.
        line: usize,
        /// One-based column of the reported span.
        column: usize,
        /// The parser's message, which describes the grammar fault and does
        /// not quote the source line.
        message: String,
    },
    /// The document has a key outside the schema. The key is not echoed
    /// because a key may hold arbitrary document text.
    #[error("unknown field in {path} at line {line}, column {column}")]
    UnknownField {
        /// The manifest file.
        path: String,
        /// One-based line of the reported span.
        line: usize,
        /// One-based column of the reported span.
        column: usize,
    },
    /// A closed enumeration received a value outside its set. The rejected
    /// value is never echoed; the vocabulary names the closed set instead.
    #[error("unknown {vocabulary} value in {path} at line {line}, column {column}")]
    UnknownValue {
        /// The manifest file.
        path: String,
        /// One-based line of the reported span.
        line: usize,
        /// One-based column of the reported span.
        column: usize,
        /// The closed enumeration that rejected the value.
        vocabulary: Vocabulary,
    },
    /// A value has the wrong shape for its key.
    #[error("invalid value shape in {path} at line {line}, column {column}")]
    InvalidShape {
        /// The manifest file.
        path: String,
        /// One-based line of the reported span.
        line: usize,
        /// One-based column of the reported span.
        column: usize,
    },
}

/// Load `manifest.toml` from the corpus directory `dir`.
pub(crate) fn load_manifest(dir: &Dir) -> Result<Manifest, LoadError> {
    let path = Utf8PathBuf::from(MANIFEST_FILE);
    let text = dir.read_to_string(&path).map_err(|err| LoadError::Read {
        path: path.to_string(),
        reason: err.to_string(),
    })?;
    parse_manifest(&text, &path)
}

/// Parse manifest text read from `path`; exposed so tests can feed text
/// directly without a directory.
pub(crate) fn parse_manifest(text: &str, path: &Utf8Path) -> Result<Manifest, LoadError> {
    if let Err(err) = toml::from_str::<toml::Value>(text) {
        return Err(syntax_error(text, path, &err));
    }
    toml::from_str::<Manifest>(text).map_err(|err| shape_error(text, path, &err))
}

/// Load the baseline register `baselines.toml` from the corpus directory.
pub(crate) fn load_baselines(dir: &Dir) -> Result<Vec<Baseline>, LoadError> {
    let path = Utf8PathBuf::from(BASELINES_FILE);
    let text = dir.read_to_string(&path).map_err(|err| LoadError::Read {
        path: path.to_string(),
        reason: err.to_string(),
    })?;
    parse_baselines(&text, &path)
}

/// Parse baseline register text; same strictness and redaction as the manifest.
pub(crate) fn parse_baselines(text: &str, path: &Utf8Path) -> Result<Vec<Baseline>, LoadError> {
    if let Err(err) = toml::from_str::<toml::Value>(text) {
        return Err(syntax_error(text, path, &err));
    }
    toml::from_str::<BaselineRegister>(text)
        .map(|register| register.baselines)
        .map_err(|err| shape_error(text, path, &err))
}

/// Load the corpus from `dir`: the baseline register, the manifest, and the
/// input listing. Baselines from `baselines.toml` join any the manifest
/// declares, so a duplicate identifier is still caught by validation.
pub(crate) fn load_corpus(dir: &Dir) -> Result<(Manifest, InputListing), LoadError> {
    let mut manifest = load_manifest(dir)?;
    manifest.baselines.extend(load_baselines(dir)?);
    let inputs = load_inputs(dir)?;
    Ok((manifest, inputs))
}

/// Classify a TOML grammar error without echoing the source line.
fn syntax_error(text: &str, path: &Utf8Path, err: &toml::de::Error) -> LoadError {
    let (line, column) = position(text, err.span());
    LoadError::Syntax {
        path: path.to_string(),
        line,
        column,
        message: err.message().to_owned(),
    }
}

/// Classify a schema error: an unknown key, an unknown enumeration value, or
/// another shape fault. Neither the unknown key nor the rejected value is
/// echoed, because either may hold a protected value; an unknown value names
/// the closed vocabulary whose declared spellings `serde` listed instead.
fn shape_error(text: &str, path: &Utf8Path, err: &toml::de::Error) -> LoadError {
    let (line, column) = position(text, err.span());
    let message = err.message();
    if message.starts_with("unknown field `") {
        return LoadError::UnknownField {
            path: path.to_string(),
            line,
            column,
        };
    }
    if let Some(vocabulary) = classify(message) {
        return LoadError::UnknownValue {
            path: path.to_string(),
            line,
            column,
            vocabulary,
        };
    }
    LoadError::InvalidShape {
        path: path.to_string(),
        line,
        column,
    }
}

/// Convert a byte span into a one-based line and character column. TOML
/// reports columns by character, so a multibyte character counts once. A
/// missing or out-of-range span maps to the first line and column.
fn position(text: &str, span: Option<std::ops::Range<usize>>) -> (usize, usize) {
    let Some(start) = span.map(|range| range.start.min(text.len())) else {
        return (1, 1);
    };
    let before = text.get(..start).unwrap_or("");
    let line = before.matches('\n').count() + 1;
    let column = before
        .rsplit('\n')
        .next()
        .map_or(1, |tail| tail.chars().count() + 1);
    (line, column)
}

/// Read every file under `cases/` into an in-memory listing keyed by its
/// path relative to `dir`, using forward slashes. A missing `cases/`
/// directory lists nothing; any other metadata or read failure is reported.
pub(crate) fn load_inputs(dir: &Dir) -> Result<InputListing, LoadError> {
    let root = Utf8Path::new(CASES_DIR);
    let mut listing = InputListing::new();
    match dir.metadata(root) {
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(listing),
        Err(err) => return Err(read_error(root, &err)),
    }
    collect_dir(dir, root, &mut listing)?;
    Ok(listing)
}

/// Recursively collect files under `relative`, sorted by path.
fn collect_dir(
    dir: &Dir,
    relative: &Utf8Path,
    listing: &mut InputListing,
) -> Result<(), LoadError> {
    let entries = dir
        .read_dir(relative)
        .map_err(|err| read_error(relative, &err))?;
    for entry in entries {
        let dir_entry = entry.map_err(|err| read_error(relative, &err))?;
        let name = dir_entry
            .file_name()
            .map_err(|err| read_error(relative, &err))?;
        let path = relative.join(&name);
        let file_type = dir_entry
            .file_type()
            .map_err(|err| read_error(&path, &err))?;
        if file_type.is_dir() {
            collect_dir(dir, &path, listing)?;
        } else {
            let bytes = dir.read(&path).map_err(|err| read_error(&path, &err))?;
            listing.insert(listing_key(&path), bytes);
        }
    }
    Ok(())
}

/// A read error naming the path without content.
fn read_error(path: &Utf8Path, err: &std::io::Error) -> LoadError {
    LoadError::Read {
        path: path.to_string(),
        reason: err.to_string(),
    }
}

/// Build a listing key with `/` separators on every platform. Replacing
/// backslashes in the whole string would corrupt a Unix filename that
/// contains a literal backslash.
fn listing_key(path: &Utf8Path) -> String {
    path.components()
        .map(|component| component.as_str())
        .collect::<Vec<_>>()
        .join("/")
}

/// Open the corpus directory `root` as a capability handle.
pub(crate) fn open_corpus(root: &Utf8Path) -> std::io::Result<Dir> {
    Dir::open_ambient_dir(root, ambient_authority())
}
