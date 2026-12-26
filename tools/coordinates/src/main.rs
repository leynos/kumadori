//! Offline measurement harness. Input reaches Brush syntax only.
#![forbid(unsafe_code)]
#[cfg(test)]
mod contract;
mod index;
#[cfg(test)]
mod provenance;
mod validation;

use std::{hint::black_box, time::Instant};

use index::{Index, Layout, Offset};
use validation::Backend;

#[cfg(feature = "stats_alloc")]
#[global_allocator]
static ALLOCATOR: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;

const RECIPE: &str = include_str!("../netsuke-r1-stages.txt");
const FRAGMENTS: &str = include_str!("../netsuke-r1-composed-fragments.txt");
const SHORT: &str = include_str!("../diapason-r1-redirection.txt");
const NESTED: &str = include_str!("../diapason-r4-nested-substitution.txt");
const SYNTAX: &str = include_str!("../diapason-r5-incomplete-input.txt");

fn corpus(name: &str) -> Vec<u8> {
    match name {
        "short" => SHORT.into(),
        "nested" => NESTED.into(),
        "recipe" => RECIPE.into(),
        "composed" => format!(
            "(\n{})\n",
            FRAGMENTS.replace("__NETSUKE_INS_PLACEHOLDER__", "neutral")
        )
        .into_bytes(),
        "unicode" => RECIPE
            .replace("café", &"界e\u{301}😀".repeat(512))
            .into_bytes(),
        "large" => SHORT.repeat(1024).into_bytes(),
        "syntax" => SYNTAX.into(),
        "invalid" => [SHORT.as_bytes(), b"\xf0\x9f"].concat(),
        _ => panic!("unknown fixture"),
    }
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

fn parse(text: &str, index: Option<&Index<'_>>) -> Outcome {
    let options = brush_parser::ParserOptions::default();
    let Ok(tokens) = brush_parser::uncached_tokenize_str(text, &options.tokenizer_options()) else {
        return Outcome::Syntax;
    };
    if let Some(map) = index {
        for token in &tokens {
            assert!(
                check_span(map, token.location()),
                "Brush supplied an invalid span"
            );
        }
    }
    match black_box(brush_parser::parse_tokens(&tokens, &options)) {
        Ok(_) => Outcome::Parsed,
        Err(_) => Outcome::Syntax,
    }
}

fn analyse(bytes: &[u8], backend: Backend, layout: Layout) -> Outcome {
    let Ok(text) = backend.read(bytes) else {
        return Outcome::Invalid;
    };
    parse(text, Some(&Index::build(text, layout)))
}

fn batch<T>(operation: &impl Fn() -> T, count: usize) -> u128 {
    let start = Instant::now();
    for _ in 0..count {
        black_box(operation());
    }
    start.elapsed().as_nanos()
}

fn measure<T>(operation: impl Fn() -> T) {
    #[cfg(feature = "stats_alloc")]
    let region = stats_alloc::Region::new(ALLOCATOR);
    let first = batch(&operation, 1);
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
            *t = batch(&operation, count);
        }
        times.sort_unstable();
        let status =
            std::fs::read_to_string("/proc/self/status").expect("Linux process statistics");
        let peak = status
            .lines()
            .find_map(|line| line.strip_prefix("VmHWM:"))
            .and_then(|field| field.split_whitespace().next())
            .expect("peak RSS");
        println!("{first},{:.3},{peak}", times[5] as f64 / count as f64);
    }
    black_box(first);
}

fn lookup(map: &Index<'_>, probes: &[usize]) {
    for &byte in probes {
        let p = map
            .at_byte(black_box(byte))
            .expect("preselected character boundary");
        black_box(map.at_offset(Offset::Scalar(p.scalar))).expect("scalar lookup");
        black_box(map.at_offset(Offset::Units(p.units))).expect("unit lookup");
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let bytes = corpus(&args.next().expect("case"));
    let phase = args.next().expect("phase");
    let backend = match args.next().as_deref() {
        Some("std") => Backend::Standard,
        Some("compat") => Backend::Compat,
        Some("rogue") => Backend::Rogue,
        _ => panic!("backend"),
    };
    let layout = match args.next().as_deref() {
        Some("dense") => Layout::Dense,
        Some("sparse") => Layout::Sparse,
        Some("ascii") => Layout::Ascii,
        Some("vector") => Layout::Vector,
        _ => panic!("layout"),
    };
    print!("{},", bytes.len());
    match phase.as_str() {
        "validate" => measure(|| backend.read(black_box(&bytes))),
        "total" => measure(|| analyse(black_box(&bytes), backend, layout)),
        _ => measure_valid(
            std::str::from_utf8(&bytes).expect("valid fixture"),
            &phase,
            layout,
        ),
    }
}

fn measure_valid(text: &str, phase: &str, layout: Layout) {
    match phase {
        "build" => measure(|| Index::build(black_box(text), layout)),
        "parse" => measure(|| parse(black_box(text), None)),
        "lookup" => {
            let map = Index::build(text, layout);
            print!("{},", map.storage());
            let probes = [0, text.floor_char_boundary(map.len() / 2), map.len()];
            measure(|| lookup(black_box(&map), black_box(&probes)));
        }
        _ => panic!("phase"),
    }
}

#[cfg(test)]
mod cases {
    //! Prevent a faster early return from being reported as analysis.
    use super::*;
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
                    analyse(&corpus(name), backend, layout),
                    expected,
                    "{name} {backend:?} {layout:?}"
                );
            }
        }
    }
}
