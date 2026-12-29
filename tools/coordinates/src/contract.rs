//! Compare index::Index with an independent string-prefix oracle.
//! Check Brush token locations, complete parsing and rejection of corrupt points.
//! The provenance module tests the corresponding cross-stage relations.
use rstest::rstest;

use crate::index::{Byte, Index, Layout, Offset, Point, Scalar, Units};

fn oracle(text: &str, byte: usize) -> Option<Point> {
    let prefix = text.get(..byte)?;
    Some(Point {
        byte: Byte(byte),
        scalar: Scalar(prefix.chars().count()),
        units: Units(prefix.encode_utf16().count()),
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
                    table.at_offset(Offset::Units(Units(p.units.0 + 1))),
                    None,
                    "split surrogate at {p:?}"
                );
            }
        }
    }
    for offset in [
        Offset::Scalar(Scalar(text.chars().count() + 1)),
        Offset::Units(Units(text.encode_utf16().count() + 1)),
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

#[rstest]
fn reject_seeded_scalar_as_byte(
    #[values(Layout::Dense, Layout::Sparse, Layout::Ascii, Layout::Vector)] layout: Layout,
) {
    let source = "😀abcd";
    let table = Index::build(source, layout);
    let mut defect = table.at_byte(5).expect("valid byte");
    assert!(table.verifies(defect), "valid point must round trip");
    defect.scalar = Scalar(defect.byte.0);
    assert!(
        !table.verifies(defect),
        "checker accepted a byte count as a scalar offset"
    );
}

#[test]
fn checked_parser_rejects_trailing_operator() {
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
    let invalid = "printf é\ntrue )";
    for (input, expected) in [
        (source, crate::Outcome::Parsed),
        (invalid, crate::Outcome::Syntax),
    ] {
        let map = Index::build(input, Layout::Sparse);
        assert_eq!(
            crate::parse(input, Some(&map)),
            Ok(expected),
            "checked parser must account for the entire input {input:?}"
        );
    }
}

#[test]
fn vectors_cross_non_ascii_boundaries() {
    for padding in 0..16 {
        let text = format!("{}{}", "x".repeat(padding), "é界😀a".repeat(20));
        check(&text, Layout::Vector);
    }
}
