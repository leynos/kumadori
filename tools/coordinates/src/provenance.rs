//! Exercise stage and revision checks independently of coordinate units.
use std::ops::Range;

use crate::index::{Index, Layout};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Authored,
    Analysis,
    Emitted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Id {
    document: u32,
    revision: u32,
    stage: Stage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Span(Id, Range<usize>);

struct Document<'a>(Id, Index<'a>);

impl Document<'_> {
    fn continues(&self, span: &Span, start: usize) -> bool {
        self.0 == span.0
            && span.1.start == start
            && !span.1.is_empty()
            && self.1.at_byte(span.1.start).is_some()
            && self.1.at_byte(span.1.end).is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Origin {
    Wrapper,
    Copy(Span),
    Marker(Span),
}

#[derive(Clone)]
struct Region(Span, Origin);

/// Advance both coverage cursors only across complete adjacent regions.
fn advance(
    source: &Document<'_>,
    dest: &Document<'_>,
    ends: (usize, usize),
    region: &Region,
) -> Option<(usize, usize)> {
    let Region(output, origin) = region;
    if !dest.continues(output, ends.1) {
        return None;
    }
    let next = match origin {
        Origin::Wrapper => ends.0,
        Origin::Copy(span) | Origin::Marker(span) => {
            if !source.continues(span, ends.0) {
                return None;
            }
            if matches!(origin, Origin::Copy(_))
                && source.1.slice(span.1.clone()) != dest.1.slice(output.1.clone())
            {
                return None;
            }
            span.1.end
        }
    };
    Some((next, output.1.end))
}

/// The probe supports whole-region relations only.
fn trace<'a>(
    source: &Document<'_>,
    dest: &Document<'_>,
    regions: &'a [Region],
    query: &Span,
) -> Option<&'a Origin> {
    let ends = regions
        .iter()
        .try_fold((0, 0), |ends, region| advance(source, dest, ends, region))?;
    if ends != (source.1.len(), dest.1.len()) {
        return None;
    }
    regions
        .iter()
        .find(|region| &region.0 == query)
        .map(|region| &region.1)
}

#[rstest::rstest]
fn stage_relations(
    #[values(Layout::Dense, Layout::Sparse, Layout::Ascii, Layout::Vector)] layout: Layout,
) {
    let authored = Id {
        document: 42,
        revision: 7,
        stage: Stage::Authored,
    };
    let source = Document(authored, Index::build("é@arg@", layout));
    for (stage, text) in [(Stage::Analysis, "(éX)"), (Stage::Emitted, "(é'😀')")] {
        let id = Id { stage, ..authored };
        let dest = Document(id, Index::build(text, layout));
        let tail = text.len() - 1;
        let regions = [
            Region(Span(id, 0..1), Origin::Wrapper),
            Region(Span(id, 1..3), Origin::Copy(Span(authored, 0..2))),
            Region(Span(id, 3..tail), Origin::Marker(Span(authored, 2..7))),
            Region(Span(id, tail..text.len()), Origin::Wrapper),
        ];
        let lookup = |q: &Span| trace(&source, &dest, &regions, q);
        for Region(output, origin) in &regions {
            assert_eq!(
                lookup(output),
                Some(origin),
                "lost provenance for {output:?}"
            );
        }
        for bad in [
            Span(authored, 1..3),
            Span(Id { document: 41, ..id }, 1..3),
            Span(Id { revision: 6, ..id }, 1..3),
            Span(id, 2..3),
            Span(id, 3..3),
            Span(id, 1..tail),
        ] {
            assert!(lookup(&bad).is_none(), "accepted unsupported query {bad:?}");
        }
        reject_broken_maps(&source, &dest, regions);
    }
}

fn reject_broken_maps(source: &Document<'_>, dest: &Document<'_>, regions: [Region; 4]) {
    let rejects = |bad: &[Region]| trace(source, dest, bad, &regions[2].0).is_none();
    let mut bad = regions.clone();
    bad.swap(1, 2);
    assert!(rejects(&bad), "unordered regions accepted");
    assert!(rejects(&regions[..3]), "missing suffix accepted");
    let id = source.0;
    for invalid in [
        Span(Id { revision: 6, ..id }, 2..7),
        Span(id, 1..7),
        Span(id, 0..7),
        Span(id, 2..8),
        Span(id, 2..6),
    ] {
        let mut bad = regions.clone();
        bad[2].1 = Origin::Marker(invalid);
        assert!(rejects(&bad), "invalid origin accepted");
    }
}
