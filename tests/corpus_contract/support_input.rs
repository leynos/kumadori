//! In-memory input builders: the listing entry and spec for a text input.
//!
//! These helpers stand in for the on-disk corpus inputs when a test derives a
//! manifest from the admissible one: each stores the exact bytes under the
//! declared path and returns the matching input spec.

use crate::{
    model::InputKind,
    records::{InputListing, InputSpec},
};

/// The shape of a text input: its kind and, for an invocation, its argument
/// count.
#[derive(Debug, Clone, Copy)]
struct TextShape {
    kind: InputKind,
    argument_count: Option<usize>,
}

/// Store `text` under `file` and describe it as an input of `shape`.
fn text_input(listing: &mut InputListing, file: &str, text: &str, shape: TextShape) -> InputSpec {
    let bytes = text.as_bytes().to_vec();
    let length = bytes.len();
    listing.insert(file.to_owned(), bytes);
    InputSpec {
        kind: shape.kind,
        file: file.to_owned(),
        length,
        encoding: Some("utf-8".to_owned()),
        argument_count: shape.argument_count,
    }
}

/// A shell-source input spec for `text`, and its listing entry.
pub(crate) fn shell_input(listing: &mut InputListing, file: &str, text: &str) -> InputSpec {
    text_input(
        listing,
        file,
        text,
        TextShape {
            kind: InputKind::ShellSource,
            argument_count: None,
        },
    )
}

/// A structured-invocation input spec for `text` with `argument_count`, and
/// its listing entry.
pub(crate) fn invocation_input(
    listing: &mut InputListing,
    file: &str,
    text: &str,
    argument_count: usize,
) -> InputSpec {
    text_input(
        listing,
        file,
        text,
        TextShape {
            kind: InputKind::StructuredInvocation,
            argument_count: Some(argument_count),
        },
    )
}

/// One argument-vector file with `count` UTF-8 arguments, each `arg<i>`.
pub(crate) fn invocation_text(count: usize) -> String {
    let mut text = String::new();
    for index in 0..count {
        text.push_str("[[argument]]\nencoding = \"utf-8\"\nvalue = \"arg");
        text.push_str(&index.to_string());
        text.push_str("\"\n\n");
    }
    text
}
