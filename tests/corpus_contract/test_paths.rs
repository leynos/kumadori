//! Repository paths the tests read, resolved from the manifest directory.
//!
//! Resolving from `CARGO_MANIFEST_DIR` at compile time avoids guessing the
//! working directory and keeps the tests reading this checkout's own files.

use camino::Utf8PathBuf;

/// The repository root, as a UTF-8 path.
pub(crate) fn repository_root() -> Utf8PathBuf { Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")) }
