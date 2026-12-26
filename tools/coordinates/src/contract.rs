//! Differential oracle, parser probes and rejection witnesses.
use rstest::rstest;

use crate::index::{Index, Layout, Offset, Point};

fn oracle(text: &str, byte: usize) -> Option<Point> {
    let prefix = text.get(..byte)?;
    Some(Point {
        byte,
        scalar: prefix.chars().count(),
        units: prefix.encode_utf16().count(),
    })
}

fn check(text: &str, layout: Layout) {
    let table = Index::build(text, layout);
    for byte in 0..=text.len() + 1 {
        let expected = oracle(text, byte);
        assert_eq!(
            table.at_byte(byte),
            expected,
            "{layout:?} byte {byte} in {text:?}"
        );
        if let Some(p) = expected {
            assert_eq!(
                table.at_offset(Offset::Scalar(p.scalar)),
                expected,
                "scalar round trip {p:?}"
            );
            assert_eq!(
                table.at_offset(Offset::Units(p.units)),
                expected,
                "unit round trip {p:?}"
            );
            if text[byte..]
                .chars()
                .next()
                .is_some_and(|c| c.len_utf16() == 2)
            {
                assert_eq!(
                    table.at_offset(Offset::Units(p.units + 1)),
                    None,
                    "split surrogate at {p:?}"
                );
            }
        }
    }
    for offset in [
        Offset::Scalar(text.chars().count() + 1),
        Offset::Units(text.encode_utf16().count() + 1),
    ] {
        assert_eq!(table.at_offset(offset), None, "past EOF in {layout:?}");
    }
}

#[rstest]
fn boundaries(
    #[values(Layout::Dense, Layout::Sparse, Layout::Ascii, Layout::Vector)] layout: Layout,
) {
    for text in ["", "a", "\r\n", "e\u{301}😀\n界", "abcdefghijklmnopqr😀aé"] {
        check(&text.repeat(9), layout);
    }
}

#[test]
fn generated_text() {
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    runner
        .run(
            &proptest::collection::vec(proptest::prelude::any::<char>(), 0..96),
            |chars| {
                let text: String = chars.into_iter().collect();
                for layout in [Layout::Dense, Layout::Sparse, Layout::Ascii, Layout::Vector] {
                    check(&text, layout);
                }
                Ok(())
            },
        )
        .expect("generated text must round trip");
}

#[test]
fn brush_positions() {
    let source = "é😀 e\u{301} x\r\ny";
    let tokens =
        brush_parser::uncached_tokenize_str(source, &Default::default()).expect("valid words");
    for (word, range, line, column) in [
        ("é😀", 0..6, 1, 1),
        ("e\u{301}", 7..10, 1, 4),
        ("y", 14..15, 2, 1),
    ] {
        let span = tokens
            .iter()
            .find(|t| t.to_str() == word)
            .expect("probe word")
            .location();
        let start = &span.start;
        assert_eq!(
            (
                start.byte_offset..span.end.byte_offset,
                start.line,
                start.column
            ),
            (range, line, column),
            "Brush coordinates for {word}"
        );
    }
}

#[test]
fn reject_seeded_scalar_as_byte() {
    let source = "😀abcd";
    let table = Index::build(source, Layout::Vector);
    let mut defect = table.at_byte(5).expect("valid byte");
    defect.scalar = defect.byte;
    assert_ne!(
        Some(defect),
        oracle(source, 5),
        "oracle missed scalar-as-byte defect"
    );
    assert_ne!(
        table
            .at_offset(Offset::Scalar(defect.scalar))
            .map(|p| p.byte),
        Some(5),
        "wrong offset survived reverse lookup"
    );
}

#[derive(Debug, PartialEq)]
enum Native<'a> {
    Unix(&'a [u8]),
    Windows(&'a [u16]),
}

enum Request<'a> {
    Source(&'a [u8]),
    Invocation(&'a [Native<'a>]),
}

#[derive(Debug, PartialEq)]
enum Evidence<'a> {
    Syntax(crate::Probe<crate::Outcome>),
    Arguments(&'a [Native<'a>]),
}

fn inspect(request: Request<'_>, backend: crate::Backend) -> Evidence<'_> {
    match request {
        Request::Source(bytes) => {
            Evidence::Syntax(crate::analyse(bytes, backend, Layout::Sparse, false))
        }
        Request::Invocation(args) => Evidence::Arguments(args),
    }
}

#[rstest]
fn separate_native_input(
    #[values(
        crate::Backend::Standard,
        crate::Backend::Compat,
        crate::Backend::Rogue
    )]
    backend: crate::Backend,
) {
    let invalid = &[0xff];
    assert_eq!(
        inspect(Request::Source(invalid), backend),
        Evidence::Syntax(Ok(crate::Outcome::Invalid)),
        "invalid text accepted"
    );
    let unix = [Native::Unix(b""), Native::Unix(invalid)];
    let windows = [Native::Windows(&[]), Native::Windows(&[0xd800])];
    for args in [&unix, &windows] {
        assert_eq!(
            inspect(Request::Invocation(args), backend),
            Evidence::Arguments(args),
            "native values entered text path"
        );
    }
}

#[test]
fn brush_requires_trailing_input() {
    let options = brush_parser::ParserOptions::default();
    let source = "printf é\ntrue\n";
    let tokens = brush_parser::uncached_tokenize_str(source, &options.tokenizer_options())
        .expect("two commands");
    let program = brush_parser::parse_tokens(&tokens, &options).expect("complete program");
    assert_eq!(
        program.complete_commands.len(),
        2,
        "trailing command ignored"
    );
    for token in &tokens {
        let span = token.location();
        assert_eq!(
            source.get(span.start.byte_offset..span.end.byte_offset),
            Some(token.to_str()),
            "incorrect extent for {token:?}"
        );
    }
    let invalid =
        brush_parser::uncached_tokenize_str("printf é\ntrue )", &options.tokenizer_options())
            .expect("lexable suffix");
    assert!(
        brush_parser::parse_tokens(&invalid, &options).is_err(),
        "accepted unconsumed operator"
    );
}

#[test]
fn vectors_cross_non_ascii_boundaries() {
    for padding in 0..16 {
        let text = format!("{}{}", "x".repeat(padding), "é界😀a".repeat(20));
        check(&text, Layout::Vector);
    }
}
