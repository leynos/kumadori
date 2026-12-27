# Strict source ingestion and coordinate qualification

[Issue 23](https://github.com/leynos/kumadori/issues/23) supports
[task 1.2.2](roadmap.md#12-qualify-syntax-source-coordinates-and-packaging). The
[standalone experiment](../tools/coordinates/) has its own lockfile and cannot
add dependencies or features to Kumadori. All inputs are inert data. The
measurement ends at syntax and checked token endpoints. The production analysis
kernel, policy decisions, process execution, and serialization are outside this
measurement.

## Where to validate

Check raw source once. Keep the successful borrowed slice, or report invalid
encoding with the length of the valid prefix and the invalid sequence length. A
missing length means incomplete input at end of file. Never replace bytes. An
existing Rust string, a checked slice of it, and concatenations of valid
fragments already meet the encoding invariant. A new stage still needs its own
identity and provenance. An arbitrary byte splice reopens validation.

A future stream would retain an incomplete suffix of up to three bytes and its
absolute position until the next chunk or final failure. A future UTF-16 source
profile would need surrogate validation and a separate unit index. Neither
changes today's UTF-8 profile. Structured invocations bypass this route. The
native argument probe preserves empty values, Unix byte 0xff, and an isolated
Windows high surrogate without any field for a shell span. It converts into
owned byte sequences or little-endian pairs and checks recovery against the
original arguments. Replacement-character controls must fail. The host-specific
round trip uses native operating system strings.

## Candidate evidence

The [lockfile](../tools/coordinates/Cargo.lock) pins the experiment. The
minimum supported Rust version (MSRV) and licence below describe each upstream
release. All use default features.

- Standard library `str::from_utf8` ships with each compiler (MIT or Apache
  2.0). It supplies the oracle and has no additional dispatch contract or
  unsafe code for Kumadori to maintain. Its internal optimizations can change
  between builds.
- [simdutf8 0.1.5](https://docs.rs/crate/simdutf8/0.1.5/source/README.md)
  (MIT or Apache 2.0, MSRV 1.38, `std`) offers exact errors through `compat`.
  On generic x86-64 it selects AVX2 or SSE4.2 at run time, with standard
  validation for short inputs below 64 bytes or missing features. AArch64 has
  NEON support from Rust 1.61. Its unsafe surface includes intrinsics, cached
  function-pointer conversion, and unchecked string construction. Upstream
  reports fuzzing and ships sample tests.
- [Rogue Unit 0.2.2](https://docs.rs/crate/rogue-unit/0.2.2/source/README.md)
  (MIT, MSRV 1.89, `std` including `alloc`) checks short ASCII first.
  Compile-time features or cached run-time detection select x86 kernels through
  AVX-512, with SSE2 available on x86-64. Little-endian AArch64 uses NEON.
  Other unsupported targets have scalar code. Pointer loads, target-specific
  kernels, and unchecked conversion make correctness of dispatch and vector
  tails critical. [Upstream](https://github.com/anonrig/rogue-unit) describes
  differential fuzzing, AddressSanitizer, Miri, and emulated architecture
  checks. These are upstream reports, without an independent audit or proof
  here.
- [wide 0.7.33](https://docs.rs/crate/wide/0.7.33) (Zlib, MIT, or Apache
  2.0, MSRV 1.61, `std`) provides a safe 16-lane high-bit mask. It selects
  intrinsics at compile time, including SSE2 here, with portable fallback. The
  experiment forbids local unsafe code.

## Brush and mapping contract

[Brush parser 0.5.0](https://docs.rs/brush-parser/0.5.0/brush_parser/) (MIT,
MSRV 1.88, no optional features) uses its default parsing expression grammar
with extended globbing enabled. The probe calls the uncached tokenizer and
passes its tokens to `parse_tokens`. It checks token positions before using
them as byte indices. In `é😀 é x\r\ny`, the first word spans bytes 0 through 6
exclusive. The next starts at byte 7, column 4. The last starts at byte 14 on
line 2, column 1. Lines and scalar columns start at one. Line feed resets the
column. A combining mark counts separately, and a supplementary scalar uses two
UTF-16 units. Neither graphemes nor terminal widths enter this contract. A
two-command probe checks token spelling against the original slices, counts
both complete commands, and rejects an unexpected closing operator after a
valid prefix. These witnesses qualify only the tested token route. Task 1.2.1
remains open for the full dialect, recovery, nested syntax, complete
consumption matrix, and final parser pin. No strict admission claim relies on
these offsets.

The dense reference stores byte, scalar, and UTF-16 positions at every scalar
boundary. Sparse construction records every 64th scalar and decodes at most 63
further scalars for a valid lookup. ASCII skips whole 16-byte ASCII blocks. The
single instruction, multiple data (SIMD) variant classifies 16 lanes of
validated UTF-8. It excludes any split final scalar, subtracts continuation
bytes from the active width, and adds one UTF-16 unit for each four-byte lead.
Both paths use scalar decoding for tails and blocks that would overshoot the
next checkpoint or target. Lookup uses binary search and a checked suffix scan
for all layouts. Each accelerated layout uses its own classification during
that scan, capped at the requested offset.

The [tests](../tools/coordinates/src/contract.rs) compare with direct prefix
counts, including invalid positions and a deliberately confused byte and scalar
offset. The [stage probe](../tools/coordinates/src/provenance.rs) checks
ordered, complete, half-open regions with a document, revision, and stage. A
generated wrapper has its own origin. A neutral marker and an emitted
replacement relate to the whole authored occurrence. Interior offsets cannot be
interpolated across changed lengths. Each repeated fixture marker has its own
ordinal and authored extent. The test rejects duplicate or swapped ordinals and
an incorrect extent. The
[composition tests](../tools/coordinates/src/provenance/analysis_tests.rs)
break each stage map separately. An extra closing operator makes the emitted
fixture fail syntax while the neutral text parses. Production occurrence
issuance remains a V1 obligation.

The compile-time check uses `static_assertions` 1.1.0 to require pairwise
distinct byte, scalar, and UTF-16 types. Aliasing two units fails compilation
in the test target. The
[compile-fail fixture](../tools/coordinates/tests/ui/units.rs) also passes
incorrect units to both count fields and the scalar lookup variant. The
test-only `trybuild` dependency checks the three diagnostics against Rust
1.93.0. Run the warm-up example first to populate the same offline target
before the timed tests. The runtime control explicitly casts the wrong count
and requires the measured checker to reject it.

## Reproduction

The five text fixtures copy the corresponding shell files from the
[pinned consumer corpus](https://github.com/leynos/kumadori/tree/d015762de8d190c5c7782ce379d6112110fb54dd/tests/corpus/cases).
Its
[baseline manifest](https://github.com/leynos/kumadori/blob/d015762de8d190c5c7782ce379d6112110fb54dd/tests/corpus/baselines.toml)
records Netsuke `707f851`, Diapason `a37de93`, and prototype `32a7ee7`. Short,
nested, and syntax cases use the Diapason redirection, nested substitution, and
incomplete input respectively. Recipe uses Netsuke stages. Composed uses both
Netsuke fragments. Unicode expands the recipe literal with 512 mixed sequences.
Large repeats the redirection 1,024 times. Invalid appends two incomplete bytes
to the short input. The [case builder](../tools/coordinates/src/main.rs)
constructs those inputs outside the timer. The composed total additionally
builds and checks both wrapped views inside the timer. Each placeholder becomes
`neutral` in analysis and `café😀` in emitted text. Only the analysis view
supplies parser positions. Separate phase measurements on this case use the
authored input and cannot be summed to recover the composed total.

Run from the repository root on Linux with Python 3 and both Rust toolchains.
Cargo's encoded flags keep warnings fatal even when `trybuild` clears
`RUSTFLAGS` for nested builds. Bash inserts the Cargo argument separator. These
flags replace the root development flags, omitting nightly frontend options and
the explicit mold argument. The Linux Clang driver and default LLVM backend
remain. No native CPU flags are set. The example records the lowest permitted
logical CPU beside the CSV. The published run used CPU 0. The native probe
prints `4` after both argument pairs survive the evidence conversion.

```sh
cd tools/coordinates
export CARGO_ENCODED_RUSTFLAGS=$'-D\x1fwarnings'
cargo +1.93.0 fetch --locked
cargo +1.93.0 test --release --locked --offline --example warm_ui
cargo +1.93.0 test --locked --offline --release
python3 -m unittest -v
cargo +nightly-2026-11-10 check --locked --offline
cargo +1.93.0 build --locked --offline --release
cp target/release/coordinate-spike target/release/timed
cargo +1.93.0 build --locked --offline --release --features stats_alloc
cp target/release/coordinate-spike target/release/counted
target/release/timed native
cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
printf '%s\n' "$cpu" > target/results.cpu
taskset -c "$cpu" python3 measure.py > target/results.csv
```

Each row starts in a fresh process. The first call includes any dispatch
initialization for that operation. File caches remain warm. Eleven subsequent
batches use a fixed count derived from the first duration, targeting two
milliseconds with one to 100,000 calls. The median batch supplies nanoseconds
per operation and operations per second. One lookup operation covers start, the
boundary at or before midpoint, and end, each converted from bytes and back
through both other units. Retained bytes count vector capacity only. Linux
`VmHWM` covers the timed process including setup. The entrypoint uses `cap-std`
4.0.3 to read process statistics after timing. A separate `stats_alloc` build
counts first-call allocations, reallocations, and allocated bytes. Instrumented
timings are discarded. The driver checks the selected backend, layout, phase,
and row shape from both binaries before pairing results. Only lookup rows
report retained storage. A recording analysis function checks dispatch across
all eight cases, including the composition flag. Process tests exercise all
five phases. Python tests check pairing, fixture sizes, labels, retained
storage, and throughput conversion. The total includes validation,
construction, uncached tokenization, both endpoint checks per token, and
parsing, with early exit on encoding or syntax errors.

The total is the end-to-end cost of the available source analysis probe.
Kumadori's [library](../src/lib.rs) has only a greeting. Issue 23's production
total-analysis measurement remains unmet until an integrated analysis path
exists. These data cannot establish consumer-wide speedups.

## Results and decisions

The [raw results](../tools/coordinates/results.csv) contain seven repetitions
of 132 configurations in shuffled order (seed 23). Measurements used release
Rust 1.93.0 on Linux x86-64, AMD Ryzen 9 3900, logical CPU 0, with shared host
one-minute load averages of 28 at the start and 27 at the end. The locked
experimental binary also passed a compile check with Netsuke's
`nightly-2026-11-10`. Diapason's 1.93.0 ran 94 Rust tests on Linux. Five Python
tests covered the driver. These checks cover the candidate feature set on the
two compilers. Full consumer dependency graphs, native Windows execution,
AArch64, and Apple hardware remain unmeasured.

The tracked CSV has 924 data rows. Its SHA-256 digest is
`0c19a24ea75ed3d9d2f720d650cd68bd390f7505fad839789a112f1fb61f122c`. From the
repository root, `git show HEAD:tools/coordinates/results.csv` retrieves the
original export even when a review tool filters CSV diffs. Group by case,
phase, backend, and layout, then take the median of the seven `warm_ns` values
and divide by 1,000 for the table.

Warm medians across processes are in microseconds per operation. The first
three totals use sparse checkpoints. The final three change only the layout
with standard validation. Invalid input stops before mapping or parsing.

| Case     | Parse | Standard | Compat | Rogue | Dense | ASCII | Vector |
| -------- | ----: | -------: | -----: | ----: | ----: | ----: | -----: |
| Short    | 4.17  | 5.74     | 5.11   | 4.84  | 4.67  | 4.86  | 5.45   |
| Nested   | 3.44  | 4.09     | 4.37   | 4.75  | 4.51  | 4.37  | 3.92   |
| Recipe   | 8.48  | 9.34     | 10.27  | 9.89  | 8.84  | 8.60  | 8.99   |
| Composed | 9.01  | 20.27    | 20.76  | 24.29 | 15.37 | 18.31 | 17.95  |
| Unicode  | 74.77 | 96.07    | 87.61  | 88.26 | 99.76 | 97.84 | 82.76  |
| Large    | 4931  | 7363     | 5878   | 6374  | 4856  | 4950  | 5377   |
| Syntax   | 0.94  | 1.20     | 1.10   | 1.23  | 1.59  | 1.28  | 1.11   |
| Invalid  | —     | 0.017    | 0.024  | 0.033 | —     | —     | —      |

- **Retain standard validation.** All three agreed on the deterministic
  byte corpus, including overlong, surrogate, out-of-range, and truncated
  sequences across vector boundaries. All borrowed valid inputs and made zero
  measured allocations during validation.
- **Defer Rogue Unit.** On 5,200 Unicode-heavy bytes it cut validation
  from 2.935 to 0.304 microseconds. The combined ranges overlapped (83–121
  versus 83–117 microseconds). On the ordinary recipe it took 21.55 nanoseconds
  against 13.61 for standard validation. The extra unsafe implementation and
  dispatch surface lack a demonstrated consumer payoff.
- **Defer simdutf8 compat independently.** Unicode validation took 0.377
  microseconds, but the recipe took 25.47 nanoseconds, and combined results
  showed no consistent advantage. On large ASCII input even eliminating the
  standard check (1.02 microseconds) cannot explain millisecond-scale variation
  in totals. Treat those differences as noise for backend selection.
- **Keep scalar sparse checkpoints as the starting point** where conversion
  is actually needed. Brush byte spans can use checked string slicing directly.
  **Defer dense indexing** to a measured high-lookup workload. On 38,912 bytes
  the dense median was 4.86 versus 7.36 milliseconds, reaching 206 versus 136
  operations per second. Dense retained 1,572,864 versus 24,576 bytes. Median
  peak resident memory rose from 5,448 to 6,960 KiB. Median first calls were
  6.97 versus 9.18 milliseconds. The three-position lookup alone favoured
  sparse (274 versus 417 nanoseconds) because all three positions hit
  checkpoints. The combined path visits every token endpoint. For the recipe,
  dense lookup took 195 versus 947 nanoseconds but retained 3,072 versus 96
  bytes.
- **Prefer the safe ASCII shortcut if conversion is frequent.** It cut
  large construction from 119.99 to 9.38 microseconds and recipe lookup to 365
  nanoseconds. Large totals fell from 6.00–8.35 to 4.50–5.93 milliseconds.
  Short and recipe ranges overlapped. Keep this optional until real consumers
  need these conversions.
- **Defer explicit vector classification.** Counting mixed blocks cut
  Unicode construction from 9.80 to 3.52 microseconds and lookup from 1,462 to
  526 nanoseconds. The combined ranges overlapped (83–121 versus 77–86
  microseconds). On large ASCII input construction took 17.35 microseconds,
  slower than the safe ASCII shortcut. The measured benefit does not justify
  another dependency or a custom unsafe kernel.

Independent processes on a shared host experience different scheduling delays.
The timings cannot be subtracted to infer component costs. A material win here
would need a consistent reduction in combined latency beyond observed variation
on representative inputs.

For 1.2.2, recheck the selected parser version against these witnesses and
measure real endpoint density before allocating any index. V1 still requires
production-linked rejection, occurrence identity, and coverage tests. Repeat
the combined measurement on representative consumer hardware and through the
eventual analysis kernel before revisiting either dependency.
