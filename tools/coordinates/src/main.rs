//! Measure one named fixture, phase, validation backend and coordinate layout.
//! Run validation, construction, lookup, parsing or total analysis for measure.py.
//! Route source through native, validation and index, check composed views in
//! provenance, and exercise the independent oracle in contract tests. The native
//! probe takes no additional options. Never execute the fixture.
#![forbid(unsafe_code)]
#[cfg(test)]
mod contract;
mod index;
mod native;
mod provenance;
mod validation;

use std::{hint::black_box, time::Instant};

use index::{Index, Layout};
use validation::Backend;

#[cfg(feature = "stats_alloc")]
#[global_allocator]
static ALLOCATOR: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;

const RECIPE: &str = include_str!("../netsuke-r1-stages.txt");
const FRAGMENTS: &str = include_str!("../netsuke-r1-composed-fragments.txt");
const SHORT: &str = include_str!("../diapason-r1-redirection.txt");
const NESTED: &str = include_str!("../diapason-r4-nested-substitution.txt");
const SYNTAX: &str = include_str!("../diapason-r5-incomplete-input.txt");

type Probe<T> = Result<T, &'static str>;

fn corpus(name: &str) -> Probe<Vec<u8>> {
    Ok(match name {
        "short" => SHORT.into(),
        "nested" => NESTED.into(),
        "recipe" => RECIPE.into(),
        "composed" => FRAGMENTS.into(),
        "unicode" => RECIPE
            .replace("café", &"界e\u{301}😀".repeat(512))
            .into_bytes(),
        "large" => SHORT.repeat(1024).into_bytes(),
        "syntax" => SYNTAX.into(),
        "invalid" => [SHORT.as_bytes(), b"\xf0\x9f"].concat(),
        _ => return Err("unknown fixture"),
    })
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Invalid,
    Syntax,
    Parsed,
}

fn check_span(map: &Index<'_>, span: &brush_parser::SourceSpan) -> bool {
    let start = span.start.byte_offset;
    let end = span.end.byte_offset;
    start <= end && black_box(map.at_byte(start)).is_some() && black_box(map.at_byte(end)).is_some()
}

fn parse(text: &str, index: Option<&Index<'_>>) -> Probe<Outcome> {
    let options = brush_parser::ParserOptions::default();
    let Ok(tokens) = brush_parser::uncached_tokenize_str(text, &options.tokenizer_options()) else {
        return Ok(Outcome::Syntax);
    };
    if let Some(map) = index {
        for token in &tokens {
            if !check_span(map, token.location()) {
                return Err("Brush supplied an invalid span");
            }
        }
    }
    match black_box(brush_parser::parse_tokens(&tokens, &options)) {
        Ok(_) => Ok(Outcome::Parsed),
        Err(_) => Ok(Outcome::Syntax),
    }
}

fn analyse(bytes: &[u8], backend: Backend, layout: Layout, composed: bool) -> Probe<Outcome> {
    let Ok(text) = backend.read(bytes) else {
        return Ok(Outcome::Invalid);
    };
    if composed {
        provenance::analyse(text, layout)
    } else {
        parse(text, Some(&Index::build(text, layout)))
    }
}

fn batch<T>(operation: &impl Fn() -> Probe<T>, count: usize) -> Probe<u128> {
    let start = Instant::now();
    for _ in 0..count {
        black_box(operation()?);
    }
    Ok(start.elapsed().as_nanos())
}

fn measure<T>(phase: impl std::fmt::Display, operation: impl Fn() -> Probe<T>) -> Probe<()> {
    print!("{phase},");
    #[cfg(feature = "stats_alloc")]
    let region = stats_alloc::Region::new(ALLOCATOR);
    let first = batch(&operation, 1)?;
    #[cfg(feature = "stats_alloc")]
    {
        let stats = region.change();
        println!(
            "{},{},{}",
            stats.allocations, stats.reallocations, stats.bytes_allocated
        );
    }
    #[cfg(not(feature = "stats_alloc"))]
    {
        let count = (2_000_000 / first.max(1)).clamp(1, 100_000) as usize;
        let mut times = [0u128; 11];
        for t in &mut times {
            *t = batch(&operation, count)?;
        }
        times.sort_unstable();
        print!("{first},{:.3},", times[5] as f64 / count as f64);
    }
    black_box(first);
    Ok(())
}

#[cfg(not(feature = "stats_alloc"))]
fn peak_rss(status: &str) -> Probe<&str> {
    status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|field| field.split_whitespace().next())
        .ok_or("missing peak RSS")
}

fn lookup(map: &Index<'_>, probes: &[usize]) -> Probe<()> {
    for &byte in probes {
        let p = map
            .at_byte(black_box(byte))
            .ok_or("preselected character boundary")?;
        if !black_box(map.verifies(p)) {
            return Err("coordinate round trip failed");
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().is_some_and(|case| case == "native") {
        println!("{}", native::probe()?);
        return Ok(());
    }
    run(args, analyse)?;
    #[cfg(not(feature = "stats_alloc"))]
    {
        let process =
            cap_std::fs::Dir::open_ambient_dir("/proc/self", cap_std::ambient_authority())?;
        let status = process.read_to_string("status")?;
        println!("{}", peak_rss(&status)?);
    }
    Ok(())
}

/// Resolve both labels before any row is emitted.
fn selection(args: &mut impl Iterator<Item = String>) -> Probe<(Backend, Layout)> {
    let backend = match args.next().as_deref() {
        Some("std") => Backend::Standard,
        Some("compat") => Backend::Compat,
        Some("rogue") => Backend::Rogue,
        _ => return Err("unknown backend"),
    };
    let layout = match args.next().as_deref() {
        Some("dense") => Layout::Dense,
        Some("sparse") => Layout::Sparse,
        Some("ascii") => Layout::Ascii,
        Some("vector") => Layout::Vector,
        _ => return Err("unknown layout"),
    };
    Ok((backend, layout))
}

/// Only the fragment fixture needs the two derived views.
fn is_composed(case: &str) -> bool { case == "composed" }

fn run(
    mut args: impl Iterator<Item = String>,
    total: impl Fn(&[u8], Backend, Layout, bool) -> Probe<Outcome>,
) -> Probe<()> {
    let case = args.next().ok_or("case")?;
    let bytes = corpus(&case)?;
    let phase = args.next().ok_or("phase")?;
    let (backend, layout) = selection(&mut args)?;
    print!("{backend:?},{layout:?},{},", bytes.len());
    match phase.as_str() {
        "validate" => measure("validate", || Ok(backend.read(black_box(&bytes)))),
        "total" => measure("total", || {
            let evidence = native::inspect(native::Request::Source(black_box(&bytes)), |input| {
                total(input, backend, layout, is_composed(&case))
            });
            match evidence {
                native::Evidence::Syntax(outcome) => outcome,
                native::Evidence::Arguments(_) => Err("source became native evidence"),
            }
        }),
        _ => measure_valid(
            std::str::from_utf8(&bytes).map_err(|_| "phase requires valid UTF-8")?,
            &phase,
            layout,
        ),
    }
}

fn measure_valid(text: &str, phase: &str, layout: Layout) -> Probe<()> {
    match phase {
        "build" => measure("build", || Ok(Index::build(black_box(text), layout))),
        "parse" => measure("parse", || parse(black_box(text), None)),
        "lookup" => {
            let map = Index::build(text, layout);
            let probes = [0, text.floor_char_boundary(map.len() / 2), map.len()];
            measure(format_args!("lookup,{}", map.storage()), || {
                lookup(black_box(&map), black_box(&probes))
            })
        }
        _ => Err("unknown phase"),
    }
}

#[cfg(test)]
mod cases {
    //! Prevent a faster early return from being reported as analysis.
    use super::*;
    #[rstest::rstest]
    #[case("", "case")]
    #[case("missing", "unknown fixture")]
    #[case("short", "phase")]
    #[case("short parse wrong sparse", "unknown backend")]
    #[case("short parse std wrong", "unknown layout")]
    #[case("short wrong std sparse", "unknown phase")]
    #[case("invalid parse std sparse", "phase requires valid UTF-8")]
    fn invalid_arguments(#[case] args: &str, #[case] error: &str) {
        assert_eq!(
            run(args.split_whitespace().map(str::to_owned), analyse),
            Err(error),
            "incorrect failure for {args}"
        );
    }

    #[rstest::rstest]
    #[case("short", Outcome::Parsed)]
    #[case("nested", Outcome::Parsed)]
    #[case("recipe", Outcome::Parsed)]
    #[case("composed", Outcome::Parsed)]
    #[case("unicode", Outcome::Parsed)]
    #[case("large", Outcome::Parsed)]
    #[case("syntax", Outcome::Syntax)]
    #[case("invalid", Outcome::Invalid)]
    fn outcomes(#[case] name: &str, #[case] expected: Outcome) {
        for backend in [Backend::Standard, Backend::Compat, Backend::Rogue] {
            for layout in [Layout::Dense, Layout::Sparse, Layout::Ascii, Layout::Vector] {
                assert_eq!(
                    analyse(
                        &corpus(name).expect("known fixture"),
                        backend,
                        layout,
                        name == "composed"
                    )
                    .expect("checked parser spans"),
                    expected,
                    "{name} {backend:?} {layout:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod measurement_tests {
    //! Exercise measurement phases and the Linux memory observation boundary.
    use super::*;
    #[test]
    fn rejects_short_index() {
        let index = Index::build("x", Layout::Sparse);
        assert_eq!(
            parse("echo é", Some(&index)),
            Err("Brush supplied an invalid span"),
            "token locations exceed the supplied index"
        );
    }

    #[rstest::rstest]
    #[case::whole(0, 3, true)]
    #[case::eof(3, 3, true)]
    #[case::reversed(3, 2, false)]
    #[case::past_end(0, 4, false)]
    #[case::split_start(1, 3, false)]
    #[case::split_end(0, 1, false)]
    fn token_span(#[case] start: usize, #[case] end: usize, #[case] valid: bool) {
        let position = |byte_offset| brush_parser::SourcePosition {
            byte_offset,
            ..Default::default()
        };
        let span = brush_parser::SourceSpan {
            start: position(start).into(),
            end: position(end).into(),
        };
        assert_eq!(
            check_span(&Index::build("éx", Layout::Sparse), &span),
            valid,
            "unexpected acceptance for {start}..{end}"
        );
    }

    #[cfg(not(feature = "stats_alloc"))]
    #[test]
    fn peak_requires_high_water_mark() {
        assert_eq!(
            peak_rss("VmRSS: 4 kB\nVmHWM: 18 kB"),
            Ok("18"),
            "must report peak rather than current usage"
        );
        assert_eq!(
            peak_rss("VmRSS: 4 kB"),
            Err("missing peak RSS"),
            "missing peak must fail explicitly"
        );
    }
}

#[cfg(test)]
mod dispatch_tests;
