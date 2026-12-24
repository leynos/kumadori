# 1.1 Establish the consumer contracts and reuse boundary

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: DRAFT (expert review in progress; not yet ready for approval)

Branch: `1-1-establish-the-consumer-contracts-and-reuse-boundary`

Roadmap item: step `1.1`, tasks `1.1.1` and `1.1.2`, in `docs/roadmap.md`.

## Purpose / big picture

Kumadori is a planned shared Rust library for source-preserving shell analysis.
It has two first consumers. Netsuke is a build compiler that lowers manifest
recipes into Ninja build files. Diapason is an agent runtime, developed in the
`leynos/vtcode` repository, whose host decides whether an agent-requested shell
command may run. At the inspected base the library is a scaffold: `src/lib.rs`
exports only `greet()`, `tests/stub.rs` is a disposable placeholder, and
`Cargo.toml` has no dependencies.

Roadmap step 1.1 asks two questions before any parser is adopted. First, what
must a common contract preserve for both consumers, and can that be stated as
concrete cases instead of prose? Second, which existing components may supply
the implementation, which must stay out, and where does the library's
responsibility end?

Today those answers exist only as draft prose in `docs/kumadori-design.md` and a
`Proposed` decision record. A reviewer cannot run anything to learn whether
requirement R4 has a Diapason witness, whether a cited consumer revision still
exists, or whether a dependency that carries authorization logic has entered
the library.

After this plan is implemented, a maintainer can observe three things:

1. `docs/consumer-baselines.md` lists every consumer source the design relies
   on, with a full commit identifier, the date inspected, and one of three
   evidence states: `implemented` (code on the consumer's default branch),
   `proposed` (merged document text only), or `draft-stack` (an open, unmerged
   pull request).
2. `tests/corpus/` holds a shared conformance corpus: byte-exact inputs and a
   manifest in which every design requirement R1–R7 maps to at least one
   consumer case with a baseline, an expected observation, and an owner. Running
   `make test` validates that mapping and fails, with a named reason, when a
   case loses its revision, owner, observation, or requirement link.
3. `docs/adrs/adr-0001-analysis-policy-boundary.md` records the reuse
   candidates, the exclusions, and whether a serialized boundary is needed.
   Running `make check-boundary` fails if the library's normal dependency
   closure gains Regorus, a shell execution engine, or either consumer.

A small example of the second observation. The corpus manifest will contain an
entry of this shape, and the validator will reject it if any field is missing
or names an unknown baseline:

```toml
[[case]]
id = "diapason-r1-empty-argument"
consumer = "diapason"
requirements = ["R1"]
baseline = "diapason-main"
evidence_state = "proposed"
citation = "docs/design/diapason-shell-policy-design.md#L197-L200"
owner = "diapason-maintainers"

[case.input]
kind = "structured-invocation"
file = "cases/diapason-r1-empty-argument.toml"

[case.observation]
kind = "argument-boundaries-preserved"
statement = """
Three arguments are reported in order; the empty second argument is retained \
and has no shell source span."""
```

No shell analysis behaviour is added. The existing `greet()` function and the
public API are unchanged. The work closes the roadmap decision "whether a
serialized boundary is needed" as a recommendation for the maintainer to
ratify; it does not select a parser, a compiler promise, or a wire format.

## Constraints

- Implementation begins only after the maintainer approves this plan. No
  standing instruction authorizes earlier execution.
- Kumadori remains a library for analysis and qualified transformation. No
  change may add shell execution, authorization, approval, sandbox selection,
  dispatch, host capture, or transport. See `docs/terms-of-reference.md` §6.2
  and `docs/adrs/adr-0001-analysis-policy-boundary.md`.
- Evidence and corpus observations never express permission. No corpus field,
  observation kind, or document introduced here may carry a grant, denial,
  approval token, or `is_safe` meaning.
- `src/lib.rs` and the public API do not change. No parser dependency
  (`brush-parser` or any other) is added; parser qualification is roadmap task
  1.2.1.
- No normal (non-development) dependency is added. The development
  dependencies authorized in `Interfaces and dependencies` are the complete
  list.
- No consumer repository is modified. No task in Netsuke's tracker #1104 and
  no Diapason pull request is marked complete, reopened, or re-scoped by this
  work.
- `implemented`, `proposed`, and `draft-stack` evidence stay distinguishable in
  every artefact. Draft-stack behaviour is never described as merged
  capability, and a merged document is never described as implemented code.
- Corpus inputs are authored for Kumadori. Copying a fixture verbatim from a
  consumer repository is not authorized: Kumadori and Netsuke are ISC, while
  `leynos/vtcode` is Apache-2.0. A verbatim copy needs an explicit maintainer
  licence decision first.
- Tests run no subject shell source, spawn no process, read no ambient
  environment variable, and use no network. A check that needs GitHub is a
  host-only check listed outside the repository gates.
- Repository rules in `AGENTS.md` apply: every module starts with a `//!`
  comment; no file exceeds 400 lines; every `assert!` family macro carries a
  message; no `unwrap` or `expect` outside tests; lints are not silenced;
  filesystem access uses `cap_std` and `camino`; comments and prose use
  en-GB-oxendict spelling.
- `docs/execplans/establish-design-foundations.md` is a completed historical
  plan and must not be edited.
- The roadmap checkboxes for 1.1.1 and 1.1.2 change only when the accepted
  deliverable and its evidence are complete.
- `docs/adrs/adr-0001-analysis-policy-boundary.md` moves from `Proposed` to
  `Accepted` only on the maintainer's explicit, recorded acceptance. An agent
  must not make that status change on its own judgement.
- Every pushed checkpoint commit ends with `[skip ci]`; the commit completing a
  milestone omits it, after the full local gates pass.

If satisfying the objective requires violating a constraint, do not proceed.
Document the conflict in `Decision log` and escalate.

## Tolerances (exception triggers)

The comparison base is `origin/main` at
`7f367dab99ea1618703ec357bbddfd6374bde795`. All limits measure net lines
(additions minus deletions) and are enforced independently. This ExecPlan file
is excluded from every count. `Cargo.lock`, `typos.toml`, and `insta` snapshot
files (`*.snap`) are generated and excluded.

Classification rules: files under `tests/` (including corpus data and feature
files), `scripts/`, and Makefile recipe lines are code. `Cargo.toml`,
`deny.toml`, `.config/`, and `.github/` are configuration. Files under `docs/`
other than `docs/execplans/`, plus `README.md`, are documentation.

Counting commands, run from the repository root:

```sh
git diff --numstat origin/main...HEAD -- tests scripts Makefile \
  ':(exclude)*.snap'
git diff --numstat origin/main...HEAD -- Cargo.toml deny.toml .config .github
git diff --numstat origin/main...HEAD -- docs README.md \
  ':(exclude)docs/execplans'
git diff --name-only origin/main...HEAD -- . ':(exclude)docs/execplans' \
  ':(exclude)Cargo.lock' ':(exclude)typos.toml' ':(exclude)*.snap' | wc -l
```

- Files: more than 60 non-ExecPlan files changed, stop and escalate. The
  estimate is about 12 test-support and test modules, about 28 corpus input
  files, 2 corpus data files, 1 feature file, 4 configuration files, and 9
  documents.
- Code: more than 2,000 net lines, stop and escalate. The estimate is 900
  lines of validator, rendering, and tests, and 700 lines of corpus manifest
  and inputs, with 25% contingency.
- Configuration: more than 150 net lines, stop and escalate. The estimate is
  20 lines of development dependencies, 40 of `deny.toml`, 15 of workflow, and
  10 of nextest overrides.
- Documentation: more than 800 net lines, stop and escalate. The estimate is
  350 lines for `docs/consumer-baselines.md`, 150 for the ADR, and 150 across
  the design, terms of reference, guides, layout, and index.
- Interface: any change to `src/` or the public API, stop and escalate.
- Dependencies: any dependency outside the authorized list, or any normal
  dependency at all, stop and escalate.
- Architecture: if a corpus case cannot be expressed without discarding
  material provenance, inventing complete state, or importing the other
  consumer's runtime, stop. That is the stated failure condition of roadmap
  idea 1 and needs a maintainer decision, not a schema workaround.
- Workflow: if wiring `cargo-deny` into `.github/workflows/ci.yml` needs a
  third-party action the repository does not already use, stop and escalate.
- Iterations: if a focused test still fails after 3 attempts at a fix, stop
  and escalate.
- Time: if one milestone exceeds 6 working hours, stop and escalate.
- Ambiguity: if a consumer source can be read as either `implemented` or
  `proposed` and the choice changes a requirement's coverage, record the case
  as the weaker state and escalate.

Budget evidence: the only comparable history is
`docs/execplans/establish-design-foundations.md`. It set no size budget, so
there is no record of budget increases to learn from. Its recorded lessons do
inform this plan: the spelling gate reads tracked files, so new Markdown must
be staged before `make spelling` sees it, and gate limitations must be reported
separately from passes.

## Risks

- Risk: a consumer baseline moves again between approval and implementation,
  so cited paths or line ranges go stale. Severity: medium. Likelihood: high.
  Mitigation: `EP-M1` re-reads the heads at execution time and records both the
  design-time and the refreshed pins; citations use full commit identifiers and
  never a branch name.
- Risk: the observation vocabulary becomes a speculative API that later tasks
  must honour. Severity: medium. Likelihood: medium. Mitigation: the vocabulary
  is test-support data, changed atomically with its only caller; `D4` records
  that it is not a public contract and 1.2.x may revise it.
- Risk: the dependency gate passes vacuously because the library has no
  dependencies yet. Severity: high. Likelihood: certain without a control.
  Mitigation: `INV-7` requires a negative-control fixture that the same
  configuration must reject.
- Risk: Diapason builds with stable Rust 1.93.0, while Kumadori and Netsuke pin
  Polonius-enabled nightly compilers, and `docs/polonius.md` asks for code that
  relies on Polonius. A core that only compiles under Polonius cannot be
  consumed by Diapason. Severity: high. Likelihood: medium. Mitigation: this
  plan adds no library code. `EP-M4` records the conflict as an outstanding
  decision in the ADR and as an input to roadmap task 1.2.1; it does not
  resolve it.
- Risk: the maintainer does not accept the boundary decision, or accepts it
  with changes. Severity: medium. Likelihood: medium. Mitigation: `EP-M4` ends
  in a coherent state with the ADR still `Proposed`; `EP-M5` is a separate,
  small milestone.
- Risk: a requirement has no honest witness in one consumer. Diapason's
  documents name automatic rewriting as a non-goal, so R6 has no Diapason case.
  Severity: low. Likelihood: certain. Mitigation: `INV-1` admits an explicit
  recorded waiver with a citation; it never admits a fabricated case.
- Risk: corpus cases that mirror a consumer's present defects (for example
  lossy environment decoding in Diapason's snapshot) are read as desired
  behaviour. Severity: medium. Likelihood: medium. Mitigation: each case
  carries a `stance` of `preserve` or `contrast`, and the rendered matrix shows
  it.
- Risk: `cargo-deny` or its advisory database needs network access in a gate.
  Severity: low. Likelihood: low. Mitigation: only the `bans` check runs; it
  reads Cargo metadata and needs no advisory database.

## Progress

- [x] (2026-12-24 18:10Z) Branch, base, and task confirmed; consumer heads and
  tracker state inspected.
- [x] (2026-12-24 18:40Z) Wyvern reconnaissance of the scaffold, both consumer
  baselines, and the draft prototype completed.
- [x] (2026-12-24 19:30Z) Initial draft written.
- [ ] Community-of-experts review applied.
- [ ] Plan approved by the maintainer.
- [ ] `EP-M1` Consumer baselines refreshed and recorded.
- [ ] `EP-M2` Corpus contract validator proven against fixture manifests.
- [ ] `EP-M3` Shared corpus populated for both consumers; roadmap 1.1.1
  evidence complete.
- [ ] `EP-M4` Boundary decision package and dependency gate ready for
  ratification.
- [ ] `EP-M5` Maintainer acceptance recorded; roadmap 1.1.2 evidence complete.

## Surprises & discoveries

- Observation: both consumers moved after the design pinned them.
  Evidence: on 2026-12-24 `leynos/netsuke` was at
  `707f8514710884918cbcc45b35799c61ea7da370`, 19 commits past the design pin,
  and `leynos/vtcode` at `63dc3a68bfc50ed0da355d4bd93fd8406bc8609e`, 9 commits
  past. Of the files the design cites, only Netsuke's `Cargo.toml` changed.
  Impact: `EP-M1` must re-pin, and can expect citations to survive.
- Observation: the design says tracker #1104 "records acceptance" of Netsuke's
  RFC 0036 programme. The tracker body says the RFC was merged to `main` as
  `bf7f9e8ccd0188ebb69ed6e282f4d8639866e769` and that "RFC acceptance
  establishes follow-up work"; the RFC's own status line still reads `Proposed`
  at both the pinned and the current head. Evidence:
  `gh issue view 1104 -R leynos/netsuke`; RFC line 6. Impact: every Netsuke
  case that cites RFC text is `proposed`. `EP-M1` records the wording precisely
  and does not upgrade it.
- Observation: none of the five defects named in the tracker's harmonization
  register has a merged fix; four have open pull requests and one has none.
  Evidence: tracker register, read 2026-12-24. Impact: cases derived from those
  fixes are `draft-stack`, not `implemented`.
- Observation: Diapason's documents cite `brush-parser` 0.4.0 as researched and
  not selected, while the draft prototype pins `=0.5.0`. The crate's current
  release is 0.5.0, MIT-licensed, edition 2024, with a declared minimum Rust
  version of 1.88.0. Evidence: `crates.io` record read 2026-12-24; prototype
  `Cargo.toml`. Impact: recorded in the baseline register as an input to task
  1.2.1 only.
- Observation: the documentation style guide defines ADR status values and an
  amendment banner, but no procedure for promoting `Proposed` to `Accepted`.
  Evidence: `docs/documentation-style-guide.md` lines 717–752. Impact: `D6`
  defines the procedure this plan uses and names it as an assumption for the
  maintainer to confirm.
- Observation: `Cargo.lock` is neither tracked nor ignored.
  Evidence: `git ls-files` and `.gitignore` at the base. Impact: adding
  development dependencies makes the lockfile matter; `D7` proposes tracking it.
- Observation: the prototype's `graph.rs` and `legacy.rs` are not declared in
  its `lib.rs`, and its Diapason design does not mention the sealed memory-file
  handoff the Kumadori design attributes to the prototype. Evidence: prototype
  `src/lib.rs` at `32a7ee70`; searches of the merged design for `seal`,
  `memfd`, and `handoff` find nothing. Impact: the handoff is `draft-stack`
  evidence only. `EP-M1` must fetch the parent module before classifying those
  files.

## Decision log

- D1. Decision: keep the design-time pins of 2026-12-14 as a historical
  baseline set and add a refreshed set captured at the start of `EP-M1`.
  Rationale: the design's footnotes cite the earlier commits and must remain
  resolvable; the corpus must describe consumers as they are when it is
  written. Rewriting the design's Table 1 in place would erase which evidence
  the draft actually used. Rejected alternative: silently re-pinning.
  Date/Author: 2026-12-24, planning agent.
- D2. Decision: the corpus and its validator are test-support assets under
  `tests/`, not library API and not a separate crate. Rationale: the corpus is
  evidence about consumers, not a product feature; `docs/kumadori-design.md`
  §3.1 says not to create a workspace of crates before a consumer needs one.
  Rejected alternative: a public `corpus` module or feature, which would add
  public surface with no consumer. Promotion path: when task 1.2.1 or 1.2.3
  needs the loader from another test target, promote it under the `AGENTS.md`
  abstraction policy. Date/Author: 2026-12-24, planning agent.
- D3. Decision: three evidence states, each derived from a mechanical rule.
  `implemented` requires a baseline of kind `default-branch` and a citation
  path outside `docs/`. `proposed` requires a baseline of kind `default-branch`
  and a citation path under `docs/`, or a tracker reference. `draft-stack`
  requires a baseline of kind `open-pull-request`. Rationale: a rule a test can
  check keeps the three states from drifting into judgement. Rejected
  alternative: a free-text status field. Date/Author: 2026-12-24, planning
  agent.
- D4. Decision: expected observations use a small closed set of kinds plus a
  one-sentence statement, and the set is explicitly provisional. Rationale: a
  closed set lets the validator reject an authority-bearing or misspelt kind; a
  statement keeps each case readable. No analyser exists, so observations are
  stated in the vocabulary of `docs/context.md`, not as API values. Rejected
  alternative: prose only, which cannot be checked. Date/Author: 2026-12-24,
  planning agent.
- D5. Decision: enforce the dependency boundary with `cargo-deny`'s `bans`
  check over the normal dependency closure, with a committed negative control.
  Rationale: it is the established tool for this rule, it distinguishes normal
  from development dependencies, and the host already has it. Rejected
  alternatives: a test that parses `Cargo.toml` (misses transitive
  dependencies) and a test that runs `cargo metadata` (a test that spawns
  Cargo). Roadmap task 1.2.3 extends the same gate to the consumer harness.
  Date/Author: 2026-12-24, planning agent.
- D6. Decision: ratification is a two-step procedure. `EP-M4` revises the ADR
  with status `Proposed`. The maintainer accepts by an approving review or an
  explicit comment on the pull request. Only then does `EP-M5` set the status to
  `Accepted` with the date and a one-paragraph summary. Rationale: the style
  guide names the statuses but no promotion procedure, and acceptance is the
  maintainer's decision. Rejected alternative: setting `Accepted` in the same
  commit as the content. Date/Author: 2026-12-24, planning agent; the
  maintainer must confirm.
- D7. Decision: propose tracking `Cargo.lock` from `EP-M2`.
  Rationale: the design asks for a locked verification fixture; gates that
  resolve development dependencies are otherwise not reproducible. This is a
  repository policy choice the maintainer owns; see `Owner decisions`.
  Date/Author: 2026-12-24, planning agent; the maintainer must confirm.
- D8. Decision: recommend that the core needs no serialized boundary now.
  Rationale: the prototype's serialized schemas exist to isolate Regorus and a
  worker process, both of which are excluded from the core; Netsuke has no
  transport need; Diapason's merged design implies serialization at worker
  boundaries but mandates no format. The recommendation keeps Q4 and GAP6 open
  for a public format and names the evidence that would reopen it. Date/Author:
  2026-12-24, planning agent; the maintainer decides.
- D9. Decision: no Verus proof and no Kani harness is part of this step.
  Rationale: see `Formal verification decision`. Date/Author: 2026-12-24,
  planning agent.
- D10. Decision: delete `tests/stub.rs` in `EP-M2`.
  Rationale: the file's own comment requires deletion once real tests exist.
  Date/Author: 2026-12-24, planning agent.

## Outcomes & retrospective

Not yet started. At completion, compare the delivered corpus and decision
record against the purpose above, and reconcile every discovery with
`docs/terms-of-reference.md`, `docs/kumadori-design.md`, and the ADR before
setting the status to `COMPLETE`.

## Context and orientation

### Repository state at the inspected base

The inspected base is `origin/main` at
`7f367dab99ea1618703ec357bbddfd6374bde795` (2026-12-24).

- `src/lib.rs` exports `greet()` and nothing else. `tests/stub.rs` holds one
  placeholder test. `Cargo.toml` declares edition 2024, the ISC licence, an
  empty `[dependencies]` table, and a strict lint set (for example
  `unwrap_used`, `expect_used`, `indexing_slicing`, `missing_assert_message`,
  and `self_named_module_files` are denied).
- `rust-toolchain.toml` pins `nightly-2026-12-10`.
- No test library is present: `rstest`, `rstest-bdd`, `insta`, `proptest`,
  `googletest`, and `pretty_assertions` are all absent.
- No proof tooling is configured: there is no `kani`, `verus`, or `proof`
  Makefile target and no `tools/kani` or `tools/verus` directory. The host has
  `prover-tools` installed, which is a host fact and not repository
  configuration.
- No `deny.toml` exists. The host has `cargo-deny`; the repository does not
  configure it.
- `docs/repository-layout.md` places tests under `tests/` and documents under
  `docs/`; it prescribes no fixture or corpus location.

### Gates

`make all` runs `check-fmt`, `lint`, `test`, `test-ui`,
`test-workflow-contracts`, and then `spelling`. `make markdownlint` runs
`markdownlint-cli2` and then `spelling`. `make nixie` validates Mermaid
diagrams. `make check-fmt` includes `mdtablefix --check`, which fails on
unwrapped prose or unaligned tables, so run `make fmt` after editing Markdown.
`make spelling` enumerates files with `git ls-files`, so a new file must be
staged before the gate checks it.

Continuous integration (`.github/workflows/ci.yml`) has one job, `build-test`,
with no path filter: a documentation-only pull request runs the full job. It
installs tools with `cargo binstall`. It does not run `make nixie`.

### Consumer evidence gathered during planning

These observations were made on 2026-12-24 from the commits named. They are
inputs to the plan; `EP-M1` re-verifies each before recording it.

| Source                   | Commit read                                | Evidence state | Facts relevant to this step                                                                                                                          |
| ------------------------ | ------------------------------------------ | -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| Netsuke default branch   | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | implemented    | Edition 2024, `nightly-2026-11-10`, no shell parser dependency; uses `shlex` and `shell-quote`. Shared PowerShell lists carry lexical state.         |
| Netsuke RFC 0036         | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | proposed       | Status `Proposed`. Defines provenance, admission, encoding, and replacement contracts, marker neutralization (§4.1), and work items SP-01–SP-09.     |
| Netsuke tracker #1104    | read 2026-12-24                            | proposed       | Programme open; SP-01–SP-03 and the parser and proof-policy decision issues are open; no named defect has a merged fix.                              |
| Diapason default branch  | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | implemented    | Stable Rust `1.93.0`. `ShellSnapshot` captures shell path, kind, environment, and configuration fingerprints by spawning a login shell.              |
| Diapason design and RFC  | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | proposed       | Design status "Draft target architecture; no implementation claim". Analyser returns graph, taints, coverage, diagnostics; host owns Regorus.        |
| Diapason prototype, #372 | `32a7ee70e764c5b6ef6338644ea320af995ff565` | draft-stack    | Open draft. Depends on `brush-parser =0.5.0`, `regorus =0.13.0`, and `rustix`. Syntax graph v2 with byte spans; serialized schemas at worker bounds. |

_Table 1: Planning-time consumer evidence and its state._

The snapshot of `ShellSnapshot` does not capture dialect version, invocation
flags, working directory, options, aliases, functions, traps, or
command-resolution state. A Diapason adapter therefore cannot supply those
fields; the shared contract must let them remain explicitly unknown.

Netsuke's command-list renderer re-quotes each entry into an `eval` payload, so
the text analysed is not the text executed. That is a provenance hazard the
corpus must witness, not hide.

### Signposts

Documents: `docs/terms-of-reference.md` (goals G1–G5, constraints C1–C5,
assumptions A1–A3, questions Q1–Q5), `docs/context.md` (vocabulary),
`docs/kumadori-design.md` (requirements R1–R7 in §2, verification obligations
V1–V8 in §11, gaps GAP1–GAP7 in §12),
`docs/adrs/adr-0001-analysis-policy-boundary.md`, `docs/developers-guide.md`,
`docs/polonius.md`, `docs/reliable-testing-in-rust-via-dependency-injection.md`,
`docs/rust-testing-with-rstest-fixtures.md`, `docs/rust-doctest-dry-guide.md`,
and `docs/documentation-style-guide.md`.

Skills to load when implementing: `rust-router` first, then `rust-unit-testing`
for fixtures and assertions, `proptest` for the mutation property, `nextest` if
a per-test override is needed, `arch-decision-records` for the ADR revision,
`arch-supply-chain` for `cargo-deny`, `en-gb-oxendict-style` for prose, and
`execplans` to keep this plan current. The `kani` and `verus` skills were
loaded during planning and are not needed for implementation; see
`Formal verification decision`. Use `codegraph-mcp` for code exploration and
`firecrawl-mcp` for web lookups.

## Conformance basis

| Upstream artefact                                | Revision inspected                                       | Status   |
| ------------------------------------------------ | -------------------------------------------------------- | -------- |
| `docs/terms-of-reference.md`                     | `7f367dab99ea1618703ec357bbddfd6374bde795`, v0.1         | Draft    |
| `docs/kumadori-design.md`                        | `7f367dab99ea1618703ec357bbddfd6374bde795`, v0.1         | Draft    |
| `docs/adrs/adr-0001-analysis-policy-boundary.md` | `7f367dab99ea1618703ec357bbddfd6374bde795`               | Proposed |
| `docs/roadmap.md`                                | `7f367dab99ea1618703ec357bbddfd6374bde795`               | Proposed |
| `docs/documentation-style-guide.md`              | imported from `826ba3803b1d750d5c26d410ed254996fb9d9f16` | In force |

_Table 2: Upstream artefacts and the revisions this plan conforms to._

None of the product documents is accepted. This plan conforms to them as drafts
and records where it found them stale.

Named requirements derived for this plan:

- `REQ-BASELINE`: every consumer source the design or corpus cites is recorded
  with a full commit identifier, inspection date, and evidence state. From
  roadmap 1.1.1 and design §1.1.
- `REQ-TRACE`: every R1–R7 requirement maps to a consumer case with a baseline,
  expected observation, and owner. From roadmap 1.1.1.
- `REQ-STATE`: implemented, proposed, and draft-stack behaviour remain
  distinguishable. From roadmap 1.1.1 and terms of reference C3.
- `REQ-FIDELITY`: corpus inputs are byte-exact and include the witnesses that
  later obligations V1 and V8 need. From design §11.
- `REQ-BOUNDARY`: the decision records reuse candidates, exclusions, and the
  serialized-boundary answer. From roadmap 1.1.2 and design §§3 and 12.
- `REQ-NO-AUTHORITY`: the core requires neither Regorus, Diapason runtime
  services, nor Ninja, and returns no authority. From roadmap 1.1.2, terms of
  reference C1, and the ADR.

Observed gaps:

- `GAP-STALE-PINS`: the design's baselines are 19 and 9 commits behind.
- `GAP-NO-CORPUS`: no machine-checked mapping from requirement to case exists.
- `GAP-NO-GATE`: nothing fails when an excluded dependency enters the closure.
- `GAP-ADR-PROPOSED`: the boundary decision lists no reuse inventory and does
  not answer the serialized-boundary question.
- `GAP-COMPILER`: the consumers' compilers differ in kind (stable and nightly),
  which the boundary record does not yet mention.

Trace links:

```plaintext
G1,S1 -> R7 -> REQ-BASELINE -> GAP-STALE-PINS -> EP-M1 -> docs/consumer-baselines.md register
G2,G3 -> R1..R6 -> REQ-TRACE -> GAP-NO-CORPUS -> EP-M2,EP-M3 -> corpus_contract::coverage_*
C3 -> REQ-STATE -> EP-M2,EP-M3 -> corpus_contract::state_rules_*
V1,V8 -> REQ-FIDELITY -> EP-M3 -> corpus_contract::input_integrity_*
C1,GAP1 -> REQ-BOUNDARY -> GAP-ADR-PROPOSED -> EP-M4,EP-M5 -> ADR 0001 sections
C1,Q4,GAP6 -> REQ-NO-AUTHORITY -> GAP-NO-GATE -> EP-M4 -> make check-boundary
A2,Q1,GAP2 -> GAP-COMPILER -> EP-M4 -> ADR 0001 outstanding decisions (input to 1.2.1)
```

## Verification plan

### Abstract model

The model is deliberately small. Let `Req = {R1, …, R7}` and
`Consumer = {netsuke, diapason}`.

A baseline is a record `(id, repository, commit, kind, inspected)` where
`kind ∈ {default-branch, open-pull-request}` and `commit` is 40 lowercase
hexadecimal digits. A register is a finite set of baselines with unique `id`.

A case is a record
`(id, consumer, requirements, baseline, state, citation,
input, observation, stance, owner)`
where `requirements ⊆ Req` is non-empty,
`state ∈ {implemented, proposed, draft-stack}`,
`stance ∈ {preserve, contrast}`, and `observation = (kind, statement)` with
`kind` drawn from a closed set.

A waiver is a record `(consumer, requirement, reason, citation)`.

A manifest is `(register, cases, waivers)`. It is admissible when all of the
invariants below hold. Validation is a total function from a manifest and a
directory listing to either `Ok` or a non-empty, ordered list of typed faults.
Malformed TOML, an unknown field, or an unknown enumeration value is a load
fault, reported before validation and never treated as an empty manifest.

### Invariants and lemmas

- `INV-1` (coverage): for every `r ∈ Req` there is at least one case with
  `r ∈ requirements`; and for every `(c, r) ∈ Consumer × Req` there is either a
  case for `c` containing `r` or exactly one waiver for `(c, r)`, never both.
  Establishes `REQ-TRACE`.
- `INV-2` (completeness of a case): `id`, `citation`, `observation.statement`,
  and `owner` are non-empty; `owner` is one of the registered owners; `id` is
  unique. Establishes `REQ-TRACE`.
- `INV-3` (baseline resolution): every case's `baseline` names a register
  entry whose `repository` belongs to the case's `consumer`. Establishes
  `REQ-BASELINE`.
- `INV-4` (state rule): the case's `state` equals the state derived from its
  baseline kind and citation path by the rule in `D3`. Establishes `REQ-STATE`.
- `INV-5` (input integrity): every case input file exists under
  `tests/corpus/cases/`, every file there is referenced by exactly one case, a
  `shell-source` input declared `utf-8` decodes as UTF-8, and a
  `structured-invocation` input preserves argument count and order with each
  argument carrying an encoding tag. Establishes `REQ-FIDELITY`.
- `INV-6` (no authority vocabulary): the closed observation-kind set contains
  no kind that expresses permission, and the loader rejects any kind outside
  the set. Establishes `REQ-NO-AUTHORITY` for corpus content.
- `INV-7` (dependency boundary): the normal dependency closure of the
  `kumadori` package contains no package on the exclusion list, and the same
  configuration rejects a fixture whose closure contains one. Establishes
  `REQ-NO-AUTHORITY` for the build.
- `INV-8` (witness presence): the corpus contains at least one multibyte
  UTF-8 input, one input with an empty argument, one non-UTF-8 argument, one
  composed multi-fragment input, and one benign secret canary. Establishes
  `REQ-FIDELITY`.
- `L-1` (single-fault detection): for an admissible manifest `m` and any
  single mutation from the fault catalogue, validation of the mutated manifest
  returns a list containing the fault that names that mutation. Connects
  `INV-1` to `INV-5` to the claim that the gate can fail.
- `L-2` (document agreement): the traceability matrix in
  `docs/consumer-baselines.md` equals the rendering of the validated manifest.
  Connects the corpus to what a reviewer reads.

### Axioms (trusted, not verified here)

- `AXIOM-GIT`: a 40-digit commit identifier names immutable content on GitHub.
  Source: Git's object model. Depends on it: the baseline register.
- `AXIOM-TOML`: the `toml` crate rejects malformed documents and, with
  `deny_unknown_fields`, unknown keys. Source: crate documentation. Exercised
  by the load-fault tests against the real crate.
- `AXIOM-DENY`: `cargo deny check bans` with `[graph] exclude-dev = true`
  evaluates the normal dependency closure. Source: `cargo-deny` documentation.
  Exercised by the negative control against the real tool.
- `AXIOM-CONSUMER`: a consumer document or source file at a pinned commit says
  what the case's citation claims. Not machine-verified; checked by the
  host-only citation check and by consumer review.

### Methods per obligation

- Obligation: `INV-1`, `INV-2`, `INV-3`, `INV-4`.
  Method: parameterized `rstest` tables over fixture manifests, plus the `L-1`
  property. Rationale: each invariant is a finite partition with named boundary
  cases. Domain: one admissible fixture and one fixture per fault class.
  Artefact: `tests/corpus_contract/validate_tests.rs` and
  `tests/corpus_contract/fixtures/*.toml`. Evidence:
  `cargo nextest run --test corpus_contract validate` fails before
  `validate.rs` exists (unresolved import), then passes. Non-vacuity: the
  admissible fixture is itself a witness that the preconditions are
  satisfiable; each fault fixture must produce exactly its named fault and no
  other.
- Obligation: `INV-5` and `INV-8`.
  Method: `rstest` tables over a temporary directory built with `cap_std`, and
  a test over the real corpus. Rationale: finite classes of file fault. Domain:
  missing file, orphan file, invalid UTF-8 under a `utf-8` declaration,
  argument-count mismatch, missing encoding tag. Artefact:
  `tests/corpus_contract/input_tests.rs`. Evidence: red on an unimplemented
  check, green after. Non-vacuity: the real corpus must contain each witness
  class by name; the test asserts presence, so deleting the multibyte case
  fails the gate.
- Obligation: `INV-6`.
  Method: an `rstest` table of rejected kinds (`allow`, `deny`, `approved`,
  `is-safe`, and a misspelt valid kind) against the loader. Rationale: a closed
  set is finite. Artefact: `tests/corpus_contract/load_tests.rs`. Non-vacuity:
  a valid kind in the same table must load.
- Obligation: `L-1`.
  Method: `proptest`. A strategy builds admissible manifests by construction
  from a small model, picks one mutation from the fault catalogue, and records
  which fault it injected. Rationale: the claim ranges over manifests and
  mutation sites; examples alone would sample it thinly. Domain: 1–6 baselines,
  7–20 cases, 0–7 waivers; mutations: drop a case, blank a field, retarget a
  baseline, flip a state, duplicate an identifier, add a conflicting waiver,
  remove a sole witness. Artefact:
  `tests/corpus_contract/mutation_property.rs`. Evidence:
  `cargo nextest run --test corpus_contract mutation_property`. Non-vacuity:
  the oracle is the generator's own record of the injected fault, which is
  independent of the validator. The test classifies every generated mutation
  and fails if any class is never generated in a run. No input is rejected by
  filtering. A seeded defect (validator skips `INV-3`) must be caught; record
  the transcript and revert it.
- Obligation: `L-2`.
  Method: an example test that renders the matrix from the real manifest and
  compares it with the marked section of the document, using
  `pretty_assertions`. Artefact: `tests/corpus_contract/document_tests.rs`.
  Non-vacuity: editing one cell in the document must fail the test.
- Obligation: fault-report rendering is stable and free of protected content.
  Method: `insta` snapshots of the rendered fault list for each fault class.
  Rationale: one output format across many variants; a snapshot reviews it as a
  whole. Paired with semantic assertions on the typed fault. Artefact:
  `tests/corpus_contract/snapshots/`. Non-vacuity: the canary case's
  secret-shaped value must not appear in any snapshot; a test asserts the
  absence directly.
- Obligation: `INV-7`.
  Method: `make check-boundary`, which runs `cargo deny check bans` on the
  package and then on a negative-control fixture, requiring the first to pass
  and the second to fail. Rationale: this is build configuration, verified
  against the real tool. Artefact: `deny.toml`,
  `tests/boundary-negative-control/`, and the Makefile target. Non-vacuity: the
  negative control is the non-vacuity argument. The fixture is a local path
  package named for an excluded crate, so it needs no network and no
  compilation.

### Formal verification decision

No Verus proof and no Kani harness is warranted in this step. The executable
logic introduced is validation of a finite, human-authored manifest. Its domain
is small and enumerable, it has no arithmetic, no unbounded sequence property,
and no `unsafe` code, and it is not shipped to consumers. Parameter tables and
one mutation property give proportionate assurance. A proof would establish
properties of test support, leaving every product boundary unverified. The
decision is `D9`.

This step does constrain later proofs, and the corpus schema was tested against
them. The statements below are hypotheses about obligations that later tasks
own. They are recorded so the corpus carries the witnesses those tasks will
need. They are not proved here, and no `assume`, `admit`, or trusted proof body
may be added to make them appear so.

- V1, owned by task 1.2.2. Model: a source is a byte sequence `s`; a span is
  `(source, a, b)` with `0 ≤ a ≤ b ≤ |s|` and both ends on UTF-8 boundaries; a
  source map is an ordered sequence of typed segments. Statement to show: for
  an accepted map, the segments partition the output, and every occurrence
  identity maps to exactly one origin span (injectivity). Consequence for this
  step: inputs are stored as bytes, never as normalized strings; the corpus has
  a multibyte witness and a case with two placeholders of equal spelling.
- V5, owned by tasks under phase 4. Model: an edit set is a sequence of
  `(a_i, b_i, r_i)` over a source `s`. Precondition: sorted and non-overlapping,
  `b_i ≤ a_{i+1}`. Statement to show: the output equals the concatenation of
  the untouched intervals and the replacements in order, so every byte outside
  `⋃[a_i, b_i)` is preserved at its mapped offset. Consequence for this step:
  the corpus has adjacent-edit and empty-edit shapes among its Netsuke R6
  cases, and records Netsuke's SP-07, SP-08, and proof-policy prerequisites as
  owner conditions on those cases.
- V3, owned by phase 3. Statement to show: a join of abstract states denotes a
  superset of the behaviours of each operand. Consequence for this step: the
  corpus has an unknown-exit-status case across `&&` and `||` whose expected
  observation requires both successors to remain possible.

### Suggested BDD features

The repository has no behaviour-driven development (BDD) runner today. This
plan authorizes `rstest-bdd` as a development dependency, so these scenarios
are adopted, not merely proposed. Feature file:
`tests/features/conformance_corpus.feature`. Runner:
`cargo nextest run --test corpus_contract behaviour`.

```gherkin
Feature: The shared conformance corpus accounts for every requirement
  Scenario: Every requirement has a consumer case
    Given the committed corpus manifest
    When the corpus contract is validated
    Then validation succeeds
    And each of R1 to R7 has at least one case

  Scenario: A case without an owner is rejected
    Given a manifest in which one case has an empty owner
    When the corpus contract is validated
    Then validation fails with a missing-owner fault naming that case

  Scenario: Draft-stack evidence cannot be recorded as implemented
    Given a case that cites an open pull request baseline
    And the case declares the implemented state
    When the corpus contract is validated
    Then validation fails with a state-mismatch fault naming that case

  Scenario: A requirement with no honest witness needs a waiver
    Given a manifest with no Diapason case for R6 and no waiver
    When the corpus contract is validated
    Then validation fails with an uncovered-requirement fault for diapason R6

  Scenario: An authority-bearing observation is refused
    Given a manifest whose case observes the kind "allow"
    When the manifest is loaded
    Then loading fails and names the unknown observation kind
```

Links: scenario 1 to `INV-1` and `EP-M3`; scenario 2 to `INV-2` and `EP-M2`;
scenario 3 to `INV-4` and `EP-M2`; scenario 4 to `INV-1` and `EP-M2`; scenario
5 to `INV-6` and `EP-M2`.

## Plan of work

### `EP-M1` Refresh and record consumer baselines

Assigned: `REQ-BASELINE`, `REQ-STATE`, `GAP-STALE-PINS`, `D1`.

Create `docs/consumer-baselines.md`. Section 1 is the register: one row per
source, giving the repository, the design-time commit, the refreshed commit
read at the start of this milestone, the inspection date, the baseline kind,
and the licence. Section 2 records the state of each cited programme item: the
RFC 0036 status line quoted verbatim, the open or closed state of tracker #1104
and its child issues, the state and head of pull request #372, and each named
defect with its fix pull request and merge state. Section 3 records the drift
between the two pin sets for every path the design cites. Section 4 records the
compilers: each consumer's `rust-toolchain.toml` verbatim and the candidate
parser's declared minimum Rust version. Section 5 is the refresh procedure with
the exact commands below.

Fetch the prototype's parent module that declares `graph` and `legacy`, and
record whether those modules are part of its library or its binary.

Add the document to `docs/contents.md` and `docs/repository-layout.md`. In
`docs/kumadori-design.md` §1.1, add one sentence pointing to the register as
the current baseline and leave Table 1 as the historical record. Correct the
sentence about tracker #1104 only to match what the tracker says.

This milestone adds no code. There is no red test; the acceptance evidence is
the host-only citation check and the Markdown gates.

### `EP-M2` Corpus contract validator

Assigned: `REQ-TRACE`, `REQ-STATE`, `REQ-NO-AUTHORITY`, `GAP-NO-CORPUS`,
`D2`–`D4`, `D7`, `D10`.

Add the authorized development dependencies to `Cargo.toml`. Create the
integration test target `tests/corpus_contract/main.rs` with these modules,
each beginning with a `//!` comment and each under 400 lines: `model.rs` (the
record types and closed enumerations), `load.rs` (TOML loading through
`cap_std` and `camino`, returning a typed load error), `validate.rs` (one small
function per invariant, composed by `validate`), `render.rs` (matrix and
fault-list rendering), and the test modules named in `Verification plan`.

Work test-first. Write `validate_tests.rs` and the fixture manifests under
`tests/corpus_contract/fixtures/` first and observe the red failure. Add
`model.rs` and `load.rs` until the load tests pass, then one invariant at a
time in `validate.rs`. Add the mutation property and the `insta` snapshots. Add
`tests/features/conformance_corpus.feature` and its step definitions in
`behaviour.rs`, driving scenarios 2 to 5 from fixtures.

Delete `tests/stub.rs`. Track `Cargo.lock` if `D7` is confirmed.

Run the seeded-defect control for `L-1`: temporarily make `validate` skip
baseline resolution, confirm the property and the table both fail for that
reason, restore the code, and record the transcript in `Artefacts and notes`.

Document the corpus layout and the reuse policy in `docs/developers-guide.md`:
test-support modules are private to their target; when a second target needs
the loader, promote it under the `AGENTS.md` abstraction policy instead of
copying it.

### `EP-M3` Populate the shared corpus

Assigned: `REQ-TRACE`, `REQ-FIDELITY`, `REQ-STATE`.

Create `tests/corpus/baselines.toml` from the register and
`tests/corpus/manifest.toml`, with inputs under `tests/corpus/cases/`. Author
every input afresh. Table 3 is the starting inventory; each row becomes one or
more cases, and each citation is re-verified against the refreshed baseline.

| Req | Netsuke case shapes                                                                                                       | Diapason case shapes                                                                                               |
| --- | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| R1  | Shared PowerShell list carrying an open quote across entries (implemented); one disposition per marker (proposed).        | Structured argument list with an empty argument (proposed); redirection operand kept distinct (proposed).          |
| R2  | `eval "$X"` classified unanalysable by the list renderer (implemented); `#` inside a word is not a comment (implemented). | Unknown exit status across the and-list and or-list operators; uncalled function body (both proposed).             |
| R3  | Lexical carry state threaded explicitly between list entries (implemented).                                               | Configuration file created after capture is not fingerprinted (implemented, contrast).                             |
| R4  | Per-list work budget and nesting cap (implemented); manifest-time `shell()` executes its command (implemented, contrast). | Snapshot capture spawns a login shell (implemented, contrast); oversize input yields explicit exhaustion.          |
| R5  | Failure output names attribution and entry index only (implemented).                                                      | Unterminated quote is a parse failure, not an empty result; benign canary absent from diagnostics (both proposed). |
| R6  | Ordered, non-overlapping replacement preserving untouched bytes; marker in a heredoc delimiter rejected (both proposed).  | Waiver: automatic rewriting is a stated non-goal.                                                                  |
| R7  | Advisory lint separate from emission authority (implemented); programme ownership in tracker #1104 (proposed).            | Analysis crate owns the parser, policy crate owns Regorus (proposed); prototype dependency set (draft-stack).      |

_Table 3: Starting case inventory by requirement and consumer._

Add the witness cases `INV-8` requires. Add scenario 1 to the behaviour tests.
Render the matrix into `docs/consumer-baselines.md` between marker comments and
add the `L-2` test.

Open one issue in each consumer repository only if the maintainer asks for it;
by default, request consumer review of the corpus through the pull request and
record the reviewers' confirmation of their cases and owners.

### `EP-M4` Boundary decision package and dependency gate

Assigned: `REQ-BOUNDARY`, `REQ-NO-AUTHORITY`, `GAP-NO-GATE`, `GAP-ADR-PROPOSED`,
`GAP-COMPILER`, `D5`, `D6`, `D8`.

Revise `docs/adrs/adr-0001-analysis-policy-boundary.md`, keeping status
`Proposed`. Add a reuse inventory with three groups, each row citing a baseline
and its evidence state. Table 4 is the planning-time classification to verify
and complete.

| Group                | Items                                                                                                                                                         | Reason                                                                         |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| Reuse candidates     | Prototype syntax-graph model (identifiers, byte spans, edge kinds, depth and node caps); whole-result validation shape; Netsuke RFC 0036 marker contracts.    | Pure, parser-facing or contract-level; each still needs its own qualification. |
| Exclusions           | Regorus and any policy evaluation; precedence and reduction; generation barrier; replacement and catalogue; worker, supervisor, sealed handoff; `rustix` use. | Authority, host runtime, or operating-system adapters owned by Diapason.       |
| Exclusions           | Brush's execution engine (`brush-core`, `brush-shell`); Ninja generation; MiniJinja evaluation; Netsuke's `eval` re-quoting and `shlex` word splitting.       | Execution or consumer-owned composition; word splitting is not a grammar.      |
| Needs evidence first | Prototype manifest validator and strict JSON parser (not yet read); legacy matcher behaviours as corpus cases only; contextual encoders.                      | Unread at planning time, or gated by Netsuke's SP-07, SP-08, and proof policy. |

_Table 4: Planning-time reuse classification for the decision record._

Add a "Serialized boundary" section stating the recommendation in `D8`: the
core's contract is in-process and owned; any serialization across a worker
boundary is host-owned; no public or persisted format is committed. Name the
evidence that would reopen it: a concrete Diapason worker adapter requirement
or an existing persisted-record obligation. Add the exclusion list as normative
text. Add to "Outstanding decisions" the compiler conflict in `GAP-COMPILER`,
with the three options (a core that builds on stable Rust; a consumer-specific
compiler promise; a narrowed shared boundary) and no selection.

Update `docs/kumadori-design.md` §3 and §12 (GAP1 and GAP6 rows) and
`docs/terms-of-reference.md` Q4 to cite the ADR's recommendation as pending
ratification. Do not mark any gap closed.

Add `deny.toml` with `[graph] exclude-dev = true` and a `[bans] deny` list
matching the ADR. Add the negative-control fixture
`tests/boundary-negative-control/`, a minimal manifest with a local path
package named for an excluded crate. Add the Makefile target `check-boundary`,
include it in `all`, and add a pinned `cargo binstall` step and a
`make check-boundary` step to `.github/workflows/ci.yml`. Document the target,
its inherited flags, and its difference from `make audit` in
`docs/developers-guide.md` and `docs/users-guide.md`.

Red-green for the gate: run the target before `deny.toml` lists anything and
observe that the negative control is wrongly accepted (the target fails because
the control passed); add the list; observe the target pass.

### `EP-M5` Record acceptance and close

Assigned: `REQ-BOUNDARY`, `D6`.

Runs only after the maintainer's explicit acceptance. Set the ADR status to
`Accepted` with the date and a one-paragraph summary of what was decided, and
incorporate any changes the maintainer required. Update the words "proposed" in
`docs/contents.md`, `docs/developers-guide.md`, and `docs/roadmap.md` line 13
where they describe this ADR. Tick roadmap tasks 1.1.1 and 1.1.2. Search for
stale claims with
`grep -rn "proposed" docs --include='*.md' | grep -i "adr\|boundary"`, excluding
`docs/execplans/`. Complete `Outcomes & retrospective`.

If the maintainer declines or defers, leave the ADR `Proposed`, leave task
1.1.2 unticked, record the reason in `Decision log`, and set this plan to
`BLOCKED`.

## Milestones and plateaus

- `EP-M1`: the baseline register exists and is current.
  Requirements and gaps: `REQ-BASELINE`, `REQ-STATE`, `GAP-STALE-PINS`.
  Acceptance evidence: `EV-M1-register` — the host-only citation check prints
  one `ok` line per register row; `make markdownlint` and `make nixie` pass.
  Conformance check:
  - Every design footnote source appears in the register.
  - No evidence state was upgraded without a cited merge.
  - No code, dependency, or interface changed.
  - Trace links for `REQ-BASELINE` are current.
  Recovery: documentation only; revert the milestone commit. Remaining gaps: no
  corpus, no gate, ADR unchanged. Compatibility decision: none.
- `EP-M2`: the validator rejects every catalogued fault on fixtures.
  Requirements and gaps: `REQ-TRACE`, `REQ-STATE`, `GAP-NO-CORPUS` (partly).
  Acceptance evidence: `EV-M2-validator` — `make all` passes; the focused run
  reports the fixture tables, the property, and scenarios 2 to 5 passing; the
  seeded-defect transcript shows a failure and a restored pass. Conformance
  check:
  - `INV-1` to `INV-6` and `L-1` are discharged on fixtures.
  - `src/` is unchanged; only authorized development dependencies were added.
  - No normal dependency exists.
  - No persisted or wire format was introduced; the manifest is test data.
  Recovery: revert the milestone commits; `tests/stub.rs` returns with them.
  Remaining gaps: the real corpus is empty. Compatibility decision: none.
- `EP-M3`: both consumers' cases cover R1–R7 and the document agrees.
  Requirements and gaps: `REQ-TRACE`, `REQ-FIDELITY`, `GAP-NO-CORPUS`.
  Acceptance evidence: `EV-M3-corpus` — `make all` passes; scenario 1 passes;
  the rendered matrix in the document matches; consumer reviewers' comments are
  linked in the pull request. Conformance check:
  - Every R1–R7 has a case; every consumer and requirement pair has a case or
    a cited waiver.
  - No input was copied verbatim from a consumer repository.
  - No case could be expressed only by discarding provenance or inventing
    state; if one could not, the architecture tolerance was raised.
  - `INV-8` witnesses are present.
  Recovery: data and documentation only; revert and re-run `make test`.
  Remaining gaps: boundary decision and gate. Compatibility decision: none.
- `EP-M4`: the decision package is reviewable and the gate can fail.
  Requirements and gaps: `REQ-BOUNDARY`, `REQ-NO-AUTHORITY`, `GAP-NO-GATE`,
  `GAP-ADR-PROPOSED`, `GAP-COMPILER`. Acceptance evidence: `EV-M4-gate` —
  `make check-boundary` passes and its log shows the negative control rejected;
  `make all`, `make markdownlint`, and `make nixie` pass; the ADR is `Proposed`
  with the new sections. Conformance check:
  - The ADR lists reuse candidates, exclusions, and the serialized-boundary
    recommendation, each with a baseline and state.
  - The exclusion list in `deny.toml` equals the list in the ADR.
  - No gap or open question was marked closed.
  - The ADR status was not changed.
  Recovery: revert the milestone commits; remove the CI step with them.
  Remaining gaps: acceptance. Compatibility decision: none.
- `EP-M5`: acceptance is recorded and the roadmap reflects it.
  Requirements and gaps: `REQ-BOUNDARY`. Acceptance evidence:
  `EV-M5-accepted` — a link to the maintainer's acceptance; the ADR reads
  `Accepted` with date and summary; both roadmap tasks are ticked; all gates
  pass. Conformance check:
  - The acceptance is the maintainer's own statement.
  - Required changes from the maintainer are incorporated.
  - Upstream documents and trace links are reconciled.
  Recovery: if acceptance is withdrawn, revert the status commit only.
  Remaining gaps: none within step 1.1. Compatibility decision: none.

## Concrete steps

All commands run from the repository root. Use `set -o pipefail` in any shell
that pipes a gate through `tee`.

Host-only citation check (`EP-M1`, and again before `EP-M3` closes). It needs
network access and the maintainer's GitHub credentials, so it is not a
repository gate. For each register row:

```sh
/usr/bin/gh api "repos/<owner>/<repo>/commits/<commit>" --jq .sha
/usr/bin/gh api -H "Accept: application/vnd.github.raw" \
  "repos/<owner>/<repo>/contents/<path>?ref=<commit>" | sed -n '<a>,<b>p'
```

Expected: the first command prints the same 40-digit identifier; the second
prints the cited lines. A `404` means the citation is stale and the row must be
corrected.

Refresh commands for the register (`EP-M1`):

```sh
/usr/bin/gh api repos/leynos/netsuke/commits/HEAD --jq .sha
/usr/bin/gh api repos/leynos/vtcode/commits/HEAD --jq .sha
/usr/bin/gh pr view 372 -R leynos/vtcode \
  --json state,isDraft,headRefOid,mergedAt
/usr/bin/gh issue view 1104 -R leynos/netsuke --json state,body
```

Focused commands for `EP-M2` and `EP-M3`:

```plaintext
Red:   cargo nextest run --test corpus_contract validate
       -> error[E0432]: unresolved import `validate` (before the module exists)
Green: cargo nextest run --test corpus_contract
       -> all tests pass; record the count in Artefacts and notes
BDD:   cargo nextest run --test corpus_contract behaviour
       -> 5 scenarios pass (4 at EP-M2, 5 at EP-M3)
Snap:  cargo insta test --test corpus_contract --check
       -> no pending snapshots
```

Focused command for `EP-M4`:

```plaintext
Red:   make check-boundary  -> fails: "negative control was accepted"
Green: make check-boundary  -> "bans ok" for kumadori; control rejected
```

Gate sequence at every milestone boundary, in this order, sequentially:

```sh
set -o pipefail
BR=$(git branch --show-current)
make fmt
git add -A docs tests
make check-fmt 2>&1 | tee /tmp/check-fmt-kumadori-$BR.out
make lint 2>&1 | tee /tmp/lint-kumadori-$BR.out
make test 2>&1 | tee /tmp/test-kumadori-$BR.out
make test-ui 2>&1 | tee /tmp/test-ui-kumadori-$BR.out
make test-workflow-contracts 2>&1 | tee /tmp/cv005-kumadori-$BR.out
make markdownlint 2>&1 | tee /tmp/markdownlint-kumadori-$BR.out
make nixie 2>&1 | tee /tmp/nixie-kumadori-$BR.out
```

From `EP-M4` onwards, add `make check-boundary` after `make lint`. `make all`
is the equivalent single entry point for the first five gates and spelling; run
it once at each milestone boundary as the final confirmation. Rust builds queue
for a shared compile slot on this host; a waiting build is not a failure.

## Validation and acceptance

Acceptance is behaviour a reviewer can observe:

- Removing the `owner` from any case in `tests/corpus/manifest.toml` and
  running `make test` fails with a missing-owner fault naming the case.
- Changing a `draft-stack` case to `implemented` fails with a state-mismatch
  fault.
- Deleting the only Netsuke case for R3 fails with an uncovered-requirement
  fault for `netsuke R3`.
- Editing one cell of the matrix in `docs/consumer-baselines.md` fails the
  document-agreement test with a readable diff.
- Adding `regorus` as a normal dependency fails `make check-boundary`.
- The ADR shows a reuse inventory, an exclusion list, and a serialized-boundary
  section, and its status changes only in `EP-M5`.

Quality criteria:

- Tests: `make all` passes; new tests fail before their implementation and
  pass after; the stub test is gone.
- Verification: `INV-1` to `INV-8`, `L-1`, and `L-2` are discharged as planned,
  each with its negative control recorded.
- Lint and format: `make check-fmt`, `make lint`, `make markdownlint`, and
  `make nixie` pass with no suppression added.
- Performance: none claimed. The corpus test must finish well inside the
  180-second per-test limit in `.config/nextest.toml`; if it does not, reduce
  the property's case count before adding an override.
- Security: no secret, credential, or real path appears in corpus inputs or
  snapshots; the canary is a benign, obviously synthetic value.

Proof and host-only checks, kept separate from repository gates: there is no
proof check in this step. The host-only checks are the citation check above and
consumer review of the cases.

## Owner decisions

The maintainer alone must decide or do the following. Each is stated as an
exact action with its expected result.

1. Approve this plan. Action: reply with explicit approval or requested
   changes. Result: status becomes `APPROVED` and `EP-M1` may start.
2. Confirm `D7`. Action: state whether `Cargo.lock` is to be tracked. Result:
   `EP-M2` tracks it or leaves it untracked and records the reproducibility
   limit.
3. Confirm `D6`. Action: state that an approving review or explicit comment
   constitutes acceptance of the ADR. Result: `EP-M5` has a defined trigger.
4. Decide the serialized-boundary question (`D8`, Q4, GAP6). Action: accept,
   amend, or reject the recommendation in the `EP-M4` pull request. Result: the
   ADR records the decision.
5. Decide whether consumer maintainers must confirm their cases before 1.1.1
   is ticked, and who they are. Result: named reviewers in the pull request.
6. Decide the compiler conflict (`GAP-COMPILER`) or defer it to task 1.2.1.
   Result: an entry in the ADR's outstanding decisions with an owner.
7. Rule on any request to copy a consumer fixture verbatim. Result: a licence
   decision recorded before any copy.

## Out of scope

- Selecting, adding, or qualifying a parser, its features, or a compiler
  range (task 1.2.1).
- Source stages, coordinate mapping, or any library code (task 1.2.2).
- Building either consumer against Kumadori (task 1.2.3).
- Syntax evidence, semantic analysis, transformation kernels, evidence
  envelopes, redaction, budgets, or cancellation (phases 2 to 4).
- Any change in Netsuke or `leynos/vtcode`, and any adoption claim.
- A public or persisted serialized format.
- Kani or Verus tooling, pins, or targets.
- Removing `greet()`.

## Idempotence and recovery

Every step is re-runnable. The refresh commands are read-only. `make fmt` is
idempotent. Snapshot updates use `cargo insta review`, never a blanket accept.
Each milestone is one or more commits that can be reverted as a unit without
affecting an earlier plateau. The seeded defect in `EP-M2` is applied and
reverted within one working session and never committed; confirm with
`git status --short` that the tree is clean afterwards. If a gate fails midway,
fix the cause and re-run that gate, then the remainder in order.

## Artefacts and notes

Planning-time observations, 2026-12-24, before any implementation:

```plaintext
leynos/netsuke HEAD  707f8514710884918cbcc45b35799c61ea7da370  (pin + 19)
leynos/vtcode  HEAD  63dc3a68bfc50ed0da355d4bd93fd8406bc8609e  (pin + 9)
vtcode PR #372       OPEN, draft, head 32a7ee70e764c5b6ef6338644ea320af995ff565
netsuke #1104        OPEN; #1090 #1091 #1092 #1099 #1102 OPEN
brush-parser         0.5.0, MIT, edition 2024, rust-version 1.88.0
licences             kumadori ISC, netsuke ISC, vtcode Apache-2.0
```

Implementation transcripts (red, green, seeded defect, negative control) are to
be added here by milestone.

## Interfaces and dependencies

No library interface is added. The following are private to the
`corpus_contract` integration test target.

```rust
/// tests/corpus_contract/model.rs
pub(crate) enum Requirement { R1, R2, R3, R4, R5, R6, R7 }
pub(crate) enum Consumer { Netsuke, Diapason }
pub(crate) enum BaselineKind { DefaultBranch, OpenPullRequest }
pub(crate) enum EvidenceState { Implemented, Proposed, DraftStack }
pub(crate) enum Stance { Preserve, Contrast }
pub(crate) struct Manifest { /* register, cases, waivers */ }

/// tests/corpus_contract/load.rs
pub(crate) fn load_manifest(dir: &cap_std::fs_utf8::Dir)
    -> Result<Manifest, LoadError>;

/// tests/corpus_contract/validate.rs
pub(crate) fn validate(manifest: &Manifest, inputs: &InputListing)
    -> Result<(), Vec<Fault>>;

/// tests/corpus_contract/render.rs
pub(crate) fn render_matrix(manifest: &Manifest) -> String;
pub(crate) fn render_faults(faults: &[Fault]) -> String;
```

`LoadError` and `Fault` are `thiserror` enumerations with one variant per fault
class; `Fault` carries the case identifier and never the input bytes.

Authorized development dependencies, all with caret requirements. The versions
are those Netsuke uses at its pinned commit where it has them; the implementer
confirms the current compatible release with `cargo add --dev` and records the
resolved versions in `Decision log`.

| Crate                                | Requirement        | Why it is needed here                                     |
| ------------------------------------ | ------------------ | --------------------------------------------------------- |
| `rstest`                             | `0.26.1`           | Fixtures and fault tables.                                |
| `rstest-bdd`, `rstest-bdd-macros`    | `0.6.0`            | The behaviour scenarios above.                            |
| `googletest`                         | `0.14.3`           | Matcher assertions on fault lists.                        |
| `pretty_assertions`                  | `1.4.1`            | Readable diff for the document-agreement test.            |
| `proptest`                           | `1.11.0`           | The single-fault mutation property.                       |
| `insta`                              | `1` series, pinned | Fault-report snapshots.                                   |
| `serde` (with `derive`), `toml`      | current            | Strict manifest loading; no handwritten parser.           |
| `thiserror`                          | current            | Typed load and validation faults.                         |
| `cap-std` (with `fs_utf8`), `camino` | current            | Capability-oriented file access, as `AGENTS.md` requires. |

_Table 5: Authorized development dependencies and their justification._

No normal dependency is authorized. `cargo-deny` is a build tool, installed in
CI with a pinned `cargo binstall` step, and is not a crate dependency.

Reuse policy: `tests/corpus/` is the single home of consumer cases. Later tasks
add cases there and do not keep parallel fixture sets. The validator is owned
by the `corpus_contract` target; another target that needs it triggers
promotion under the abstraction policy, recorded in `docs/developers-guide.md`.

## Revision note

- 2026-12-24: Initial draft from reconnaissance of the scaffold, both consumer
  baselines, and the draft prototype.
