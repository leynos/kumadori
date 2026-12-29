//! Exercise the actual total-phase dispatch with a recording analysis function.
//! A wrong label would otherwise silently invalidate the benchmark comparison.
use std::cell::Cell;

use super::*;

#[rstest::rstest]
#[case("short", ("std", "dense"), (Backend::Standard, Layout::Dense), false)]
#[case("nested", ("compat", "ascii"), (Backend::Compat, Layout::Ascii), false)]
#[case("recipe", ("rogue", "vector"), (Backend::Rogue, Layout::Vector), false)]
#[case("composed", ("std", "sparse"), (Backend::Standard, Layout::Sparse), true)]
#[case("unicode", ("rogue", "dense"), (Backend::Rogue, Layout::Dense), false)]
#[case("large", ("std", "ascii"), (Backend::Standard, Layout::Ascii), false)]
#[case("syntax", ("compat", "vector"), (Backend::Compat, Layout::Vector), false)]
#[case("invalid", ("rogue", "sparse"), (Backend::Rogue, Layout::Sparse), false)]
fn total_dispatch(
    #[case] fixture: &str,
    #[case] tokens: (&str, &str),
    #[case] expected: (Backend, Layout),
    #[case] composed: bool,
) {
    let (backend, layout) = tokens;
    let (expected_backend, expected_layout) = expected;
    let calls = Cell::new(0);
    let bytes = corpus(fixture).expect("known fixture");
    let args = [fixture, "total", backend, layout];
    run(
        args.into_iter().map(str::to_owned),
        |input, selected, mapping, derived| {
            assert_eq!(input, bytes, "wrong fixture for {fixture}");
            assert_eq!(selected, expected_backend, "wrong backend for {backend}");
            assert_eq!(mapping, expected_layout, "wrong layout for {layout}");
            assert_eq!(derived, composed, "wrong analysis path for {fixture}");
            calls.set(calls.get() + 1);
            Ok(Outcome::Parsed)
        },
    )
    .expect("total must invoke the selected analysis");
    assert!(calls.get() > 0, "total bypassed analysis for {fixture}");
}
