# Developer guide

Kumadori's [context and vocabulary](context.md) and
[technical design](kumadori-design.md) define the shared language and the
proposed architecture, and the
[boundary ADR](adrs/adr-0001-analysis-policy-boundary.md) records the accepted
analysis and policy boundary. The [roadmap](roadmap.md) tracks implementation
work; the [repository layout](repository-layout.md) identifies the owning
paths. The tooling guidance below applies to the current scaffold.

This guide explains the contributor workflow for the generated project.

## Local workflow

Use `make all` as the public entrypoint for formatting, linting, tests, and
workflow contracts. `make lint` runs the strict YAML gate, actionlint with
shellcheck over rendered workflows, shellcheck over tracked scripts, rustdoc,
Clippy, and Whitaker. `make lint-yaml` checks every tracked YAML file with
strict yamllint, `make lint-actions` lints rendered GitHub Actions workflows,
and `make lint-shell` checks the tracked shell scripts outside
`tests/corpus/cases/`; corpus inputs are deliberately partial or malformed
shell text and are data, not scripts. `make test` prefers `cargo nextest run`
and falls back to `cargo test` when cargo-nextest is not available.
`.config/nextest.toml` bounds every run with a slow-test and global timeout and
serializes compiler-spawning tests in a `nested-cargo` group. `make test-ui`
runs compile-time contract targets named `tests/compile_*.rs` and reports an
intentional no-op when the project has none; `make all` includes the lane. The
default run excludes those targets when they exist, because each one builds a
nested Cargo project that only the UI lane should run; nextest rejects a filter
that names no binary, so the exclusion is added only when a target is
discovered. Without nextest, `cargo test` cannot express the filter, so
`make test` and `make coverage` run the compile-time targets as ordinary tests.
With nextest, `make coverage` passes the same filter to
`cargo llvm-cov nextest`. The shared CI coverage action accepts no test filter,
so its caller runs the UI lane first and then has
`scripts/exclude-ui-targets.sh` add the same filter to the project's nextest
profile before the instrumented run; those nested Cargo builds contribute no
coverage and would bypass the serialized group. The targets stay in the crate,
so an explicit `[[test]]` declaration keeps pointing at an existing file.
`make check-fmt` verifies Rust formatting with `cargo fmt --all -- --check` and
Markdown formatting with
`mdtablefix --check --git --include-untracked --wrap --renumber
--breaks --ellipsis --fences`;
`make fmt` applies the same selection in place and formats Rust sources with
nightly `rustfmt`. The Markdown selection is Git-aware, so ignored files stay
untouched and untracked non-ignored files are formatted. `make typecheck`
type-checks without building via `cargo check`. `make audit` derives the Rust
workspace root with `cargo metadata`, logs workspace member manifests, and runs
`cargo audit` once from the workspace root. PR CI skips `make audit` and the
audit-only setup when `github.actor` is `dependabot[bot]`; that keeps
whole-lockfile advisories from blocking unrelated Dependabot PRs while human
PRs retain the audit gate. The compensating control is
`.github/workflows/audit.yml`, which runs weekly and can also be triggered
manually. `make coverage` uses `cargo llvm-cov` with `lld`.

A scheduled `.github/workflows/mutation-testing.yml` workflow also runs
`cargo-mutants` via the shared reusable workflow, daily and on manual dispatch.
It is informational and does not gate pull requests. Dependabot keeps its
pinned reusable-workflow SHA current. See the user guide's "Scheduled mutation
testing" section for behaviour, and promote surviving mutants into new tests.

## Corpus and lockfile policy

### Tracked `Cargo.lock` and `make msrv`

Kumadori tracks `Cargo.lock` so local gates and CI resolve the same development
dependencies, and `make audit` audits a known set. A dependent ignores a
library's lockfile, so the lockfile must never be the only resolution that is
built.

`make msrv` runs `scripts/msrv_check.py`. It moves the committed `Cargo.lock`
aside, resolves a new lockfile with Cargo's `rust-version`-aware fallback
resolver (`CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback`), builds every
target and feature with `--locked`, and attempts to restore the committed file
byte for byte after every run, pass or fail. It does not report success unless
the file is restored. If the repository path is a directory or the copy fails
or is interrupted, the script keeps the backup directory, names the retained
path on standard error, and exits `3`, so the only copy of a local lockfile
change is never lost; a generated or partial `Cargo.lock` can remain at the
repository path alongside the backup. When no lockfile was committed and the
generated one cannot be removed, the script names the file left behind and exits
`3`; there is no backup to retain. A run holds an exclusive advisory lock on
the repository directory, so a concurrent run for the same repository is
refused with exit `4` before it changes `Cargo.lock`; the kernel releases the
lock when the holder exits or is killed. It empties `RUSTFLAGS` and drops
`CARGO_ENCODED_RUSTFLAGS` and any compiler override, so neither an inherited
value nor the repository's nightly-only Cargo flags reach the chosen compiler.
The compiler is the declared `package.rust-version` when the manifest declares
one; Kumadori declares `1.89`, the floor the fresh-consumer check uses, so the
run builds on that stable compiler. When a manifest declares none, the script
uses the channel pinned in `rust-toolchain.toml` and prints that it is running
a fresh-resolution build on the pinned channel, not testing a declared minimum
supported Rust version.

`make msrv` needs the registry, so it is separate from `make all` and runs as
its own, non-required `msrv` CI job. `make test-scripts` runs the script's
`pytest` suite against a stand-in for `cargo`; `make all` includes it. Both
targets run through `uv` with Python 3.13
(`uv run --no-project --python 3.13`), with `pytest` pinned to `PYTEST_VERSION`
(9.0.2) and `pyyaml` to `PYYAML_VERSION` (6.0.3) in the Makefile.

`proptest` is a dev-dependency with `default-features = false` and only the
`std` and `bit-set` features, so its `fork` and `timeout` features are off and
generated cases run in-process without spawning a subprocess. The properties
use their own `proptest::test_runner::TestRunner` rather than the `proptest!`
macro, so `PROPTEST_*` environment variables cannot change the case count.

### Shared conformance corpus

`tests/corpus/` is the single home of the consumer conformance corpus, and the
`tests/corpus_contract/` integration test target owns its validator. The
validator is test-support code: its modules are private to that target, and a
second target that needs the loader triggers promotion under the abstraction
policy in `AGENTS.md` instead of a copy.

The corpus holds byte-exact inputs under `tests/corpus/cases/`, a
`baselines.toml` register of `[[baseline]]` records, and a `manifest.toml` whose
`[[owner]]`, `[[case]]`, and `[[waiver]]` records map every design requirement
R1–R7 to consumer cases. Unknown keys and unknown enumeration values are
rejected when the corpus loads; the register is read as strictly as the
manifest. A load error locates the unknown key or value without echoing its
text, because either may hold a protected value; an unknown value names the
closed vocabulary whose spellings `serde` listed instead. The closed set of
observation kinds and the requirements each may witness are recorded in section
1.4 of [consumer baselines](consumer-baselines.md); the loader's enumeration
must equal that table. Section 1.5 of that document renders the register and a
traceability matrix from the corpus between marker comments, and
`tests/corpus_contract/corpus_tests.rs` compares the parsed cells with the
rendered ones, so a corpus edit must regenerate both tables.

Every case declares an `evidence_state` derived from its baseline's `kind` and
its citation's `class`: a `default-branch` code citation is `implemented`, a
`default-branch` document citation or a `tracker` tracker citation is
`proposed`, and an `open-pull-request` citation is `draft-stack`. A pairing
outside that table is a fault. A case whose relation is
`gap-addressed-by-kumadori` must state the gap; no other relation may.
`.gitattributes` marks corpus inputs `-text` so end-of-line conversion cannot
change their bytes, and `typos.local.toml` excludes corpus inputs and snapshot
files from the spelling gate.

Licence note: the corpus inputs are authored for Kumadori, not copied from a
consumer repository. The register and the cited programme items in
[consumer baselines](consumer-baselines.md) quote short passages (status lines
and `rust-toolchain.toml` files) with their source pinned; Netsuke is
ISC-licensed and `leynos/vtcode` is Apache-2.0. Any further verbatim consumer
material needs an explicit maintainer licence decision first.

### Dependency boundary

`make check-boundary` runs `scripts/check-boundary.sh`, which invokes
`cargo deny --offline check bans` (cargo-deny 0.22.1) against the repository's
own manifest and against the control crates in `tests/boundary-controls/`.
`deny.toml` sets `[graph] exclude-dev = true` and `all-features = true`, so
only the library's normal dependency closure is checked and optional
dependencies behind non-default features are included, and it lists the
excluded packages. The check passes when the repository and the `dev-only`
control are accepted (exit 0), and the `direct`, `transitive`, and `optional`
controls fail with exit status 2 and an `error[banned]` diagnostic naming
`regorus`. A missing tool, a manifest error, or any other exit status fails the
gate; rejection is recognized only by the status code and the diagnostic text.

`make check-boundary` is part of `make all` and runs in CI for every pull
request, Dependabot included. The CI job runs `cargo fetch --locked` before it,
because `cargo deny --offline` invokes `cargo metadata` and fails when a crate
in `Cargo.lock` is absent from the cache; a fresh runner has fetched nothing.
Locally the cache is usually warm from a build, but a cold cache needs the same
fetch first. It differs from `make audit`: `make audit` reports published
advisories across the whole lockfile, including development dependencies, while
`make check-boundary` checks a name list over the normal closure only. A
name-based ban cannot express whether a differently named crate performs
equivalent authority-bearing work, which feature of a permitted crate is used,
or whether library code launches a process or reaches the network; those rest
on review and capability tests.

The normative list lives between `boundary-deny-list` markers in ADR 0001, and
`tests/boundary_list.rs` asserts that `deny.toml`'s list equals it.

## Tooling

### Polonius borrow checker

This project compiles with the Polonius alpha analysis on the dated nightly
pinned in `rust-toolchain.toml`. The analysis is the default on nightlies from
2026-08-06, so no flag selects it. Makefile recipes and workflows that set
`RUSTFLAGS` state every flag they need, because the environment value overrides
Cargo configuration: development recipes restate `-D warnings` and the
build-standard flags, and coverage states `-D warnings` and the `lld` link
flag. See [the Polonius policy](polonius.md) for the borrow-centric API and
audit-tag conventions.

Generated CI and coverage workflows take their base `RUSTFLAGS` from the shared
`setup-rust` action, whose default is `-D warnings`; coverage overrides repeat
it alongside their `lld` linker flag. Library renders do not include
`release.yml`. Contract tests assert these inputs and combined flags.

Development builds use the default LLVM backend. On Linux targets,
`.cargo/config.toml` configures clang to link with `mold` so debug builds link
quickly. Coverage generation uses `lld` because LLVM coverage tooling expects
LLVM-compatible linker behaviour.

### Build tools and effective flags

`make check-rust-toolchain` verifies the pinned toolchain and its required
components without installing anything. `make install-build-tools` installs the
pinned `mold` release, verified against `tools/mold/SHA256SUMS`, and the pinned
toolchain. `make check-build-tools` and `make check-coverage-tools` are
read-only: they report missing tools and never install.
`make install-build-tools` requires `rustup`, and on Linux also needs `curl`,
`tar`, and `sha256sum` to download and verify the pinned `mold` archive.

The development flags live in two places. `.cargo/config.toml` supplies
`-Zthreads=8` to bare Cargo commands, and the Makefile composes the same values
into `DEV_RUST_FLAGS` for its recipes. Cargo selects one `rustflags` source
rather than merging them, so the Linux `cfg` table repeats every flag as well
as the `mold` link argument, and an assigned `RUSTFLAGS` environment variable
replaces all of them. Coverage, Whitaker, and release therefore use their own
composed routes and omit the threading default. The release route adds no flags
and builds on the pinned toolchain.

Rendered CI installs `rust-analyzer` with `rustup component add rust-analyzer`
after the toolchain is available, so editors and agents use the same pinned
compiler as the build.

### Workflow contracts

`make test-workflow-contracts` runs the pinned shared CV-005 checker over the
repository. The selection and output policy live in `.github/cv005.toml`, which
Copier renders from the repository answer. The checker runs through
`uv tool run` from the shared-actions revision pinned in the Makefile, so do
not copy the rules into this repository. `make all` includes the target; run it
directly after changing a workflow.

Rendered `ci.yml` declares a workflow-level concurrency group keyed on the
workflow and the pull-request number, falling back to the run ID, with
`cancel-in-progress` bound to the pull-request event. Keep the group and the
cancellation condition intact when editing the workflow: superseded
pull-request runs are cancelled, while a dispatch is never cancelled while it
runs. Each dispatch has a group of its own, so a newer dispatch never replaces
an older pending one. `actionlint` and the workflow contracts cover the shape;
no test pins the block's text.

Install `clang`, `lld`, `mold`, `python3`, `uv`, `cargo-audit`, and
`cargo-deny` before running the full generated workflow locally on Linux.
`make check-boundary` fails with an install message when `cargo-deny` is
missing; install it with `cargo binstall cargo-deny` (CI pins 0.22.1), and
`make all` includes that target, so `cargo-deny` is required for `make all` as
well. `make msrv` and `make test-scripts` additionally need `uv` with Python
3.13 available.

## Consumer check

`[package.metadata.df12.consumer]` in `Cargo.toml` declares how the crate is
checked as a new dependant would use it: built from its packaged archive, at
`rust-version`, with freshly resolved dependencies. `consumer/canary.rs` is the
program the check builds and runs. It must use the public API and need no
network, credential or fixture.

The check is the `fresh-consumer` action in `leynos/shared-actions`; its README
describes every key. When a feature is added that enables an optional
dependency, or that holds `dependency/feature`, name it in the default set, in
a feature set or in `internal-features` with a reason.

## Release workflow

Application projects render `.github/workflows/release.yml`. A tag push matching
`v*.*.*` publishes that tag. A manual dispatch builds every matrix leg and
uploads its artefacts but creates no release by default: set the boolean
`dry-run` input to `false` on a tag ref to publish, so a branch dispatch can
never publish even when it asks to. The release job carries that guard
explicitly rather than relying on the trigger alone.

The matrix keeps `fail-fast` disabled so one broken leg does not hide whether
the others build. Linux, Windows, and FreeBSD targets build inside `cross`;
both macOS targets build natively with `cargo` on `macos-15-intel` and
`macos-latest`, because `cross` has no Apple image. Every leg clears the
development flags, and every cross-built Linux leg overrides the development
`clang` configuration: the container has gcc and no clang. The x86_64 leg links
with `cc`, while `aarch64-*` legs use the image's target-prefixed
`aarch64-linux-gnu-gcc` driver, so the override is written per matrix target
because its variable name carries the target. Releases build on the dated
nightly that `rust-toolchain.toml` pins. Each artefact gets a `shasum -a 256`
checksum file beside the binary.

## Spelling policy

Markdown uses en-GB-oxendict spelling enforced by the shared
`typos-config-builder` gate. Run `make spelling`.

`typos.toml` is generated output and is also tracked. The gate regenerates it
on every run from the live shared estate dictionary and the `typos.local.toml`
overlay, so a word added to the shared dictionary needs no change here. Commit
the regenerated file with the change that caused it, and never hand-edit it:
edits are overwritten on the next run. Because the dictionary is live,
`typos.toml` must never be drift checked in continuous integration, so a
regeneration that changes nothing is not a failure. Add narrow
repository-specific identifier, API, proper-name, or fixture exceptions to
`typos.local.toml`.

The gate enumerates Markdown with `git ls-files`, so a new Markdown file must
be staged before `make spelling` will check it. `make lint-yaml` and
`make lint-shell` use the same enumeration for YAML and shell scripts.
`make markdownlint` runs `markdownlint-cli2`, which globs `**/*.md` and so
lints untracked Markdown, but it also invokes `make spelling`.

### Security audit ignores

Security audit jobs may set `CARGO_AUDIT_IGNORES` for narrowly scoped RustSec
advisories that affect unused or tooling-only dependency paths. Keep each
ignore tied to a documented runtime impact analysis, and remove it when the
affected dependency leaves the graph or the project starts using the advised
runtime path.

## Workflow pins and Dependabot

Dependabot owns the upgrade of GitHub Actions and reusable workflows, including
calls into `leynos/shared-actions`. The generated policy groups shared-action
callers into one pull request and routine GitHub Action minor and patch updates
into another; Cargo minor and patch updates share a pull request, and the pinned
`rust-toolchain` file is tracked as its own ecosystem. Fresh releases cool
down for seven days, and Cargo major updates for fourteen, so a withdrawn or
broken release is not adopted immediately.

Generated projects also render two pull-request automation callers.
`.github/workflows/dependabot-automerge.yml` delegates to the shared
`dependabot-automerge` reusable workflow, passes only the permissions that
workflow needs, and runs for `dependabot[bot]` or an explicit dispatch.
`.github/workflows/delayed-pr-comment.yml` calls the shared reusable delayed
comment workflow, which validates the numeric dispatch inputs and passes every
input to the shell only through the environment. Both call pinned full commit
SHAs.

Contract tests that assert a caller's exact commit SHA create a lockstep
dependency: every time Dependabot opens a bump PR, the test fails until a human
edits the pinned constant to match. That defeats the purpose of automated
dependency updates and turns a routine bump into a manual chore.

Generated projects keep their `setup-rust` pins in CI, coverage-main, and audit
together at one shared full commit SHA. Application projects also include the
release workflow in that set; library projects do not render the release
workflow. Tests check that the references are consistently full-SHA-pinned
without asserting a literal SHA, leaving routine pin bumps to Dependabot.

The narrow `RUSTFLAGS_PASSTHROUGH_REVISION` exception applies only while no
independent capability probe can establish that the shared `setup-rust` action
accepts the required `rustflags` input. In that case, assert the first revision
that provides the capability and document this boundary beside the test. Remove
the literal revision assertion once an independent capability probe is
available.

Contract tests may still verify the *shape* of a reusable-workflow caller. They
must not verify the specific SHA value.

- Do assert the workflow references the correct reusable workflow path.
- Do assert the ref is pinned to a full 40-character commit SHA, not a
  mutable branch such as `main` or `rolling`.
- Do assert the expected `on:` triggers, least-privilege `permissions:`, and
  the inputs the caller relies on.
- Do not hard-code the current SHA value as an expected string. Match it with
  a pattern instead.
- Do not fail a test purely because Dependabot bumped the pinned SHA.

```python
import re

SHA_RE = re.compile(r"^[0-9a-f]{40}$")

def test_uses_pinned_full_sha(caller_step):
    ref = caller_step["uses"].split("@")[-1]
    assert SHA_RE.match(ref), f"expected a 40-hex commit SHA, got {ref!r}"
```

If a workflow's behaviour genuinely depends on a feature only present from a
particular commit onwards, express that as a comment or a changelog note, not
as a test assertion on the SHA string. The sole exception is the
`RUSTFLAGS_PASSTHROUGH_REVISION` boundary above: until an independent probe can
confirm that `setup-rust` supports `rustflags`, document and assert the first
capable revision. Remove that literal revision assertion once the probe exists.
