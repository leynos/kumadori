//! Exercise both provenance gates with syntactically distinct source stages.
//! Only the neutralized view may reach the checked parser in analyse_views.
use super::*;
use crate::Outcome;

#[rstest::rstest]
fn both_views_gate_analysis(
    #[values(Layout::Dense, Layout::Sparse, Layout::Ascii, Layout::Vector)] layout: Layout,
) {
    let source = Document(AUTHORED, Index::build(MARKER, layout));
    let mut analysis = compose(MARKER, Stage::Analysis, "neutral");
    let mut emitted = compose(MARKER, Stage::Emitted, ")");
    let run = |view: &View, output: &View| analyse_views(&source, view, (output, ")"), layout);
    assert_eq!(
        crate::parse(&emitted.text, None),
        Ok(Outcome::Syntax),
        "extra closing operator must distinguish the emitted fixture"
    );
    assert_eq!(
        run(&analysis, &emitted),
        Ok(Outcome::Parsed),
        "parse only the checked neutral view"
    );
    let error = Err("invalid stage relation");
    analysis.regions.remove(0);
    assert_eq!(
        run(&analysis, &emitted),
        error,
        "ignored broken analysis map"
    );
    let restored = compose(MARKER, Stage::Analysis, "neutral");
    emitted.regions.remove(0);
    assert_eq!(
        run(&restored, &emitted),
        error,
        "ignored broken emitted map"
    );
}

#[rstest::rstest]
#[case(Stage::Analysis, Stage::Analysis)]
#[case(Stage::Emitted, Stage::Emitted)]
#[case(Stage::Emitted, Stage::Analysis)]
fn reject_wrong_stage(#[case] first: Stage, #[case] second: Stage) {
    let layout = Layout::Sparse;
    let source = Document(AUTHORED, Index::build(MARKER, layout));
    let analysis = compose(MARKER, first, "neutral");
    let emitted = compose(MARKER, second, "neutral");
    for view in [&analysis, &emitted] {
        assert!(
            checked_view(&source, view, "neutral", layout).is_ok(),
            "fixture must have internally valid coverage"
        );
    }
    assert_eq!(
        analyse_views(&source, &analysis, (&emitted, "neutral"), layout),
        Err("invalid stage relation"),
        "accepted stage pair {first:?}, {second:?}"
    );
}
