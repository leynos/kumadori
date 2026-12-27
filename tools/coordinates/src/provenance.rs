//! Relate authored, analysis and emitted views using index::Index.
//! Check coverage and marker occurrence associations across composed regions,
//! then pass only the checked analysis view to the syntax parser.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MarkerOrdinal(usize);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Origin {
    Wrapper,
    Copy(Span),
    Marker(MarkerOrdinal, Span),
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
        Origin::Copy(span) | Origin::Marker(_, span) => {
            if !source.continues(span, ends.0) {
                return None;
            }
            if matches!(origin, Origin::Copy(_))
                && source.1.text().get(span.1.clone()) != dest.1.text().get(output.1.clone())
            {
                return None;
            }
            span.1.end
        }
    };
    Some((next, output.1.end))
}

const MARKER: &str = "__NETSUKE_INS_PLACEHOLDER__";
const AUTHORED: Id = Id {
    document: 42,
    revision: 7,
    stage: Stage::Authored,
};

struct View {
    id: Id,
    text: String,
    regions: Vec<Region>,
}

impl View {
    fn append(&mut self, part: &str, origin: Origin) {
        if part.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(part);
        self.regions
            .push(Region(Span(self.id, start..self.text.len()), origin));
    }
}

/// Fixture markers have a unique ordinal and authored extent even with identical spelling.
fn compose(text: &str, stage: Stage, replacement: &str) -> View {
    let mut view = View {
        id: Id { stage, ..AUTHORED },
        text: String::new(),
        regions: vec![],
    };
    view.append("(\n", Origin::Wrapper);
    let mut start = 0;
    for (number, (at, marker)) in text.match_indices(MARKER).enumerate() {
        view.append(&text[start..at], Origin::Copy(Span(AUTHORED, start..at)));
        start = at + marker.len();
        view.append(
            replacement,
            Origin::Marker(MarkerOrdinal(number), Span(AUTHORED, at..start)),
        );
    }
    view.append(
        &text[start..],
        Origin::Copy(Span(AUTHORED, start..text.len())),
    );
    view.append(")\n", Origin::Wrapper);
    view
}

fn valid_coverage(source: &Document<'_>, dest: &Document<'_>, regions: &[Region]) -> bool {
    let ends = regions
        .iter()
        .try_fold((0, 0), |ends, region| advance(source, dest, ends, region));
    ends == Some((source.1.len(), dest.1.len()))
}

/// Compare the complete ordered association list with the authored occurrences.
fn associations(text: &str, view: &View, replacement: &str) -> bool {
    let expected = text
        .match_indices(MARKER)
        .enumerate()
        .map(|(n, (start, m))| {
            (
                MarkerOrdinal(n),
                Span(AUTHORED, start..start + m.len()),
                Some(replacement),
            )
        });
    let found = view.regions.iter().filter_map(|Region(output, origin)| {
        let Origin::Marker(number, span) = origin else {
            return None;
        };
        Some((*number, span.clone(), view.text.get(output.1.clone())))
    });
    found.eq(expected)
}

/// For the composed fixture, retain both stage relations and parse only the analysis view.
pub(super) fn analyse(text: &str, layout: Layout) -> crate::Probe<crate::Outcome> {
    let source = Document(AUTHORED, Index::build(text, layout));
    let analysis = compose(text, Stage::Analysis, "neutral");
    let emitted = compose(text, Stage::Emitted, "café😀");
    analyse_views(&source, &analysis, (&emitted, "café😀"), layout)
}

/// Both relations must hold, even though only the neutral text supplies syntax.
fn analyse_views(
    source: &Document<'_>,
    analysis: &View,
    (emitted, replacement): (&View, &str),
    layout: Layout,
) -> crate::Probe<crate::Outcome> {
    let expected = |stage| Id { stage, ..source.0 };
    if analysis.id != expected(Stage::Analysis) || emitted.id != expected(Stage::Emitted) {
        return Err("invalid stage relation");
    }
    let checked = checked_view(source, analysis, "neutral", layout)?;
    let _emitted = checked_view(source, emitted, replacement, layout)?;
    crate::parse(checked.1.text(), Some(&checked.1))
}

fn checked_view<'a>(
    source: &Document<'_>,
    view: &'a View,
    replacement: &str,
    layout: Layout,
) -> crate::Probe<Document<'a>> {
    let dest = Document(view.id, Index::build(&view.text, layout));
    if !valid_coverage(source, &dest, &view.regions)
        || !associations(source.1.text(), view, replacement)
    {
        return Err("invalid stage relation");
    }
    Ok(dest)
}

#[cfg(test)]
mod tests {
    //! Reject broken maps even when each byte interval is in bounds.
    use super::*;
    #[rstest::rstest]
    #[case::changed_text(0..5, "ôabc")]
    #[case::different_source(2..5, "éabc")]
    #[case::empty(0..0, "éabc")]
    #[case::split(0..1, "éabc")]
    fn rejects_corrupt_copy(#[case] range: Range<usize>, #[case] copied: &str) {
        let text = "éabc";
        let source = Document(AUTHORED, Index::build(text, Layout::Sparse));
        let mut view = compose(text, Stage::Analysis, "neutral");
        let valid = |view: &View| checked_view(&source, view, "neutral", Layout::Sparse).is_ok();
        assert!(valid(&view), "unaltered copy must be valid");
        let Region(output, Origin::Copy(span)) = &mut view.regions[1] else {
            panic!("expected a copy between the two wrappers");
        };
        view.text.replace_range(output.1.clone(), copied);
        span.1 = range;
        assert!(!valid(&view), "accepted corrupt copy of {text:?}");
    }

    #[rstest::rstest]
    fn occurrence_identity(#[values(Stage::Analysis, Stage::Emitted)] stage: Stage) {
        let text = crate::FRAGMENTS;
        let mut view = compose(text, stage, "X");
        let source = Document(AUTHORED, Index::build(text, Layout::Sparse));
        let valid = |view: &View| checked_view(&source, view, "X", Layout::Sparse).is_ok();
        assert!(valid(&view), "expected two valid occurrences");
        let markers: Vec<_> = view
            .regions
            .iter()
            .enumerate()
            .filter_map(|(i, r)| matches!(r.1, Origin::Marker(..)).then_some(i))
            .collect();
        assert_eq!(markers.len(), 2, "fixture needs repeated spelling");
        let second = markers[1];
        let Origin::Marker(_, span) = view.regions[second].1.clone() else {
            panic!("missing marker")
        };
        view.regions[second].1 = Origin::Marker(MarkerOrdinal(0), span.clone());
        assert!(!valid(&view), "duplicated ordinal accepted");
        let Origin::Marker(_, first) = view.regions[markers[0]].1.clone() else {
            panic!("missing first marker")
        };
        view.regions[markers[0]].1 = Origin::Marker(MarkerOrdinal(1), first);
        assert!(!valid(&view), "swapped ordinals accepted");
        view.regions[second].1 = Origin::Marker(MarkerOrdinal(1), span);
        view.regions[markers[0]].1 =
            Origin::Marker(MarkerOrdinal(0), Span(AUTHORED, 0..MARKER.len()));
        assert!(!valid(&view), "wrong authored extent accepted");
    }

    #[rstest::rstest]
    fn stage_coverage(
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
                Region(
                    Span(id, 3..tail),
                    Origin::Marker(MarkerOrdinal(0), Span(authored, 2..7)),
                ),
                Region(Span(id, tail..text.len()), Origin::Wrapper),
            ];
            assert!(
                valid_coverage(&source, &dest, &regions),
                "complete {stage:?} relation must cover both documents"
            );
            for bad in [
                Span(authored, 1..3),
                Span(Id { document: 41, ..id }, 1..3),
                Span(Id { revision: 6, ..id }, 1..3),
                Span(id, 2..3),
                Span(id, 3..3),
                Span(id, 1..tail),
            ] {
                let mut damaged = regions.clone();
                damaged[1].0 = bad;
                assert!(
                    !valid_coverage(&source, &dest, &damaged),
                    "accepted invalid destination {:?}",
                    damaged[1].0
                );
            }
            reject_broken_maps(&source, &dest, regions);
        }
    }

    fn reject_broken_maps(source: &Document<'_>, dest: &Document<'_>, regions: [Region; 4]) {
        let rejects = |bad: &[Region]| !valid_coverage(source, dest, bad);
        let mut bad = regions.clone();
        bad.swap(1, 2);
        assert!(rejects(&bad), "unordered regions accepted");
        assert!(rejects(&regions[..3]), "missing suffix accepted");
        let id = source.0;
        for invalid in [
            Span(Id { revision: 6, ..id }, 2..7),
            Span(Id { document: 41, ..id }, 2..7),
            Span(id, 1..7),
            Span(id, 0..7),
            Span(id, 2..8),
            Span(id, 2..6),
        ] {
            let mut bad = regions.clone();
            bad[2].1 = Origin::Marker(MarkerOrdinal(0), invalid);
            assert!(rejects(&bad), "invalid origin accepted");
        }
    }
}

#[cfg(test)]
mod properties {
    //! Exercise arbitrary marker counts, Unicode substitutions and coverage gaps.
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn partitions_and_occurrences() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let data = (
            prop::collection::vec("[a-z界]{1,6}", 1..12),
            "[a-zé😀]{1,10}",
            any::<usize>(),
        );
        runner
            .run(&data, |(parts, replacement, seed)| {
                let text = parts.join(MARKER);
                let source = Document(AUTHORED, Index::build(&text, Layout::Sparse));
                let mut view = compose(&text, Stage::Analysis, &replacement);
                let accepts =
                    |v: &View| checked_view(&source, v, &replacement, Layout::Sparse).is_ok();
                prop_assert!(accepts(&view));
                let index = seed % view.regions.len();
                let removed = view.regions.remove(index);
                prop_assert!(!accepts(&view));
                view.regions.insert(index, removed);
                prop_assert!(accepts(&view));
                if let Some(Region(_, Origin::Marker(n, _))) = view
                    .regions
                    .iter_mut()
                    .find(|r| matches!(r.1, Origin::Marker(..)))
                {
                    *n = MarkerOrdinal(parts.len());
                    prop_assert!(!accepts(&view));
                }
                Ok(())
            })
            .expect("complete ordered relations must reject coverage and ordinal defects");
    }
}

#[cfg(test)]
mod analysis_tests;
