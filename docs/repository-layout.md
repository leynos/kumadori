# Repository layout

This document describes the generated repository layout. It is the canonical
reference for where source code, tests, configuration, automation, and
long-lived documentation belong.

## Top-level tree

The tree below shows the generated repository structure. It is intentionally
compact and omits build output such as `target/`.

```plaintext
.
├── .cargo/
│   └── config.toml
├── .config/
│   └── nextest.toml
├── .github/
│   ├── cv005.toml
│   ├── dependabot.yml
│   └── workflows/
│       ├── ci.yml
│       ├── coverage-backstop.yml
│       ├── coverage-main.yml
│       ├── delayed-pr-comment.yml
│       ├── dependabot-automerge.yml
│       └── mutation-testing.yml
├── docs/
│   ├── adrs/
│   │   └── adr-0001-analysis-policy-boundary.md
│   ├── execplans/
│   │   ├── 1-1-establish-the-consumer-contracts-and-reuse-boundary.md
│   │   └── establish-design-foundations.md
│   ├── consumer-baselines.md
│   ├── contents.md
│   ├── context.md
│   ├── developers-guide.md
│   ├── kumadori-design.md
│   ├── polonius.md
│   ├── repository-layout.md
│   ├── roadmap.md
│   ├── terms-of-reference.md
│   ├── users-guide.md
│   └── ...
├── scripts/
│   ├── build-tools-common.sh
│   ├── check-boundary.sh
│   ├── check-build-tools.sh
│   ├── exclude-ui-targets.sh
│   ├── install-build-tools.sh
│   ├── msrv_check.py
│   └── tests/
│       └── test_{check_boundary,msrv_*}.py
├── src/
│   └── lib.rs
├── tests/
│   ├── boundary-controls/
│   │   ├── lib.rs
│   │   ├── dev-only/
│   │   ├── direct/
│   │   ├── middle/
│   │   ├── optional/
│   │   ├── regorus/
│   │   └── transitive/
│   ├── boundary_list.rs
│   ├── corpus/
│   │   ├── cases/
│   │   ├── baselines.toml
│   │   └── manifest.toml
│   ├── corpus_contract/
│   │   └── ...
│   └── features/
│       └── conformance_corpus.feature
├── tools/
│   └── mold/
│       ├── SHA256SUMS
│       └── VERSION
├── .gitattributes
├── .yamllint-estate.yml
├── .yamllint.yml
├── AGENTS.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── deny.toml
├── Makefile
├── README.md
├── clippy.toml
├── codecov.yml
└── rust-toolchain.toml
```

_Table 1: Annotated repository tree, omitting build output and untracked files._

## Path responsibilities

- `.cargo/config.toml`: Configures Cargo defaults for local development,
  including the Linux linker and the thread development flag.
- `.config/nextest.toml`: Bounds test runs with per-test and whole-run timeouts
  and serializes compiler-spawning tests in a `nested-cargo` group.
- `.github/cv005.toml`: Selects the workflows and output policy for the shared
  CV-005 contract checker.
- `.github/dependabot.yml`: Configures grouped dependency updates, cooldowns,
  and `rust-toolchain` tracking.
- `.github/workflows/ci.yml`: Runs the generated project's continuous
  integration checks.
- `.github/workflows/coverage-backstop.yml`: Dispatches the coverage publisher
  daily, so a merge that fires no push event still reaches the ratchet baseline.
- `.github/workflows/coverage-main.yml`: Publishes main-branch coverage through
  the shared coverage workflow. It runs on push to `main` and on dispatch; the
  shared publisher contract permits no other trigger.
- `.github/workflows/delayed-pr-comment.yml`: Posts a requested comment after a
  validated delay, through the shared reusable workflow.
- `.github/workflows/dependabot-automerge.yml`: Delegates Dependabot pull
  requests to the shared automerge workflow with least-privilege permissions.
- `.github/workflows/mutation-testing.yml`: Runs scheduled mutation testing
  through the shared `mutation-cargo` reusable workflow.

- `docs/`: Holds long-lived reference documentation, guides, style rules, and
  design material.
- `docs/contents.md`: Indexes the documentation set and should be updated when
  documentation files are added, renamed, or removed.
- `docs/terms-of-reference.md`: Defines the consumer problem, proposed scope,
  success measures, and unresolved questions.
- `docs/context.md`: Fixes the shared domain vocabulary and the term boundaries
  the other product documents cite.
- `docs/kumadori-design.md`: Defines proposed architecture, evidence contracts,
  consumer boundaries, and verification obligations.
- `docs/consumer-baselines.md`: Registers the refreshed consumer baselines,
  evidence states, drift, compilers, the closed observation-kind set, and the
  host-only refresh procedure.
- `docs/roadmap.md`: Sequences the proposed implementation through falsifiable
  ideas, delivery workstreams, and review-sized tasks.
- `docs/adrs/adr-*.md`: Records proposed and accepted architectural decisions
  with explicit status and decision history.
- `docs/execplans/`: Holds bounded execution plans and their validation records;
  completed records describe the revision on which the work occurred.
- `docs/users-guide.md`: Explains how to use the generated project and its
  public build and test commands.
- `docs/developers-guide.md`: Explains the contributor workflow and local
  tooling used to work on the generated project.

- `docs/polonius.md`: Records the Polonius toolchain contract, borrow-centric
  design guidance, and audited borrow-checker classifications.

- `docs/repository-layout.md`: Documents the repository tree and path
  responsibilities.

- `src/lib.rs`: Contains the library crate root and exported public API
  surface.

- `scripts/`: Holds the build-tool installer, the read-only checker shared by
  the Make targets, `check-boundary.sh` behind `make check-boundary`, and
  `msrv_check.py`, the fresh-resolution check behind `make msrv`.
- `scripts/tests/`: Holds the `pytest` suites for `msrv_check.py` and
  `check-boundary.sh`, with stub-command process tests; `make test-scripts`.
- `tests/`: Holds integration and behavioural tests that exercise public
  behaviour.
- `tests/boundary-controls/`: Minimal control crates, each sharing one empty
  `lib.rs`, that reach a local package named `regorus` directly, transitively,
  behind an optional non-default feature, or only as a development dependency;
  `scripts/check-boundary.sh` runs `cargo deny --offline check bans` over them.
  Their `Cargo.lock` files are ignored.
- `tests/boundary_list.rs`: Asserts that the ban list in `deny.toml` equals the
  normative list between the markers in ADR 0001.
- `tests/corpus/`: The shared consumer conformance corpus: byte-exact inputs
  under `cases/`, the baseline register `baselines.toml`, and the case and
  waiver manifest `manifest.toml`.
- `tests/corpus_contract/`: The integration test target that validates the
  corpus and owns its private model, loader, validator, renderer, and test
  support.
- `tests/features/`: Gherkin feature files for the behaviour scenarios,
  including `conformance_corpus.feature`.
- `tools/mold/`: Pins the `mold` release version and the checksums the
  installer verifies.
- `.yamllint.yml`: Extends the shared estate configuration with local ignores
  only.
- `.yamllint-estate.yml`: Shared strict yamllint base, copied from the estate
  and not edited locally.
- `AGENTS.md`: Provides repository-specific working instructions for agents and
  contributors.
- `Cargo.lock`: Fixes the resolution local gates and CI use; `make msrv`
  builds without it.
- `Cargo.toml`: Defines package metadata, dependencies, lint policy, and Cargo
  configuration.
- `deny.toml`: The dependency-boundary policy that `make check-boundary` runs
  with `cargo deny --offline check bans`.
- `.gitattributes`: Marks corpus inputs `-text` so their bytes are preserved;
  `make lint-shell` skips them because they are data, not scripts.
- `LICENSE`: Records the project licence text.
- `Makefile`: Provides the public build, lint, test, coverage, and
  documentation validation commands.
- `README.md`: Introduces the project and gives the shortest useful
  getting-started path.
- `clippy.toml`: Configures Clippy lint behaviour that is not expressed
  directly in `Cargo.toml`.
- `codecov.yml`: Configures coverage reporting behaviour.
- `rust-toolchain.toml`: Pins the Rust toolchain channel and required
  components.

## Ownership boundaries

- Keep generated source code under `src/`. Add modules below `src/` when a
  feature grows beyond a small entrypoint or crate root.
- Keep black-box integration tests and externally observable workflow tests
  under `tests/`.
- Keep reusable documentation under `docs/`. Update `docs/contents.md` whenever
  a documentation file is added, renamed, or removed.
- Keep build and validation entrypoints in `Makefile`; prefer adding or
  extending a Make target over documenting an ad hoc command.
- Keep continuous integration workflow changes under `.github/workflows/` and
  dependency-update policy under `.github/dependabot.yml`.
- Do not commit generated build output such as `target/`, coverage artefacts,
  or local editor state.

## Updating this document

Update this document when the repository gains a new top-level directory, a new
long-lived documentation category, a new workflow file, or a changed ownership
boundary that would otherwise make the tree misleading.
