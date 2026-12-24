# 1.1 Establish the consumer contracts and reuse boundary

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: DRAFT (expert review applied; awaiting maintainer approval)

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
`Proposed` architectural decision record (ADR). A reviewer cannot run anything
to learn whether requirement R4 has a Diapason witness, whether a cited
consumer revision still exists, or whether a dependency that carries
authorization logic has entered the library.

After this plan is implemented, a maintainer can observe three things:

1. `docs/consumer-baselines.md` lists every consumer source the design relies
   on, with a full commit identifier, the date inspected, and one of three
   evidence states: `implemented` (wired code on the consumer's default branch),
   `proposed` (merged document or tracker text only), or `draft-stack` (an
   open, unmerged pull request).
2. `tests/corpus/` holds a shared conformance corpus: byte-exact inputs and a
   manifest in which every design requirement R1–R7 maps to at least one
   consumer case with a baseline, an expected observation, and its owners.
   Running `make test` validates that mapping and fails, with a named reason,
   when a case loses its revision, owner, observation, or requirement link.
3. `docs/adrs/adr-0001-analysis-policy-boundary.md` records the reuse
   candidates, the exclusions, and the answer to whether a serialized boundary
   is needed. Running `make check-boundary` fails if the library's normal
   dependency closure gains a named excluded package such as Regorus.

A small example of the second observation. The corpus manifest will contain an
entry of this shape, and the validator will reject it if a field is missing,
names an unknown baseline, or uses an observation kind outside the closed set:

```toml
[[case]]
id = "diapason-r1-empty-argument"
consumer = "diapason"
dialect = "structured-invocation"
requirements = ["R1"]
baseline = "diapason-main"
evidence_state = "proposed"
relation = "mirrors"
case_owner = "kumadori-maintainers"
behaviour_owner = "diapason-maintainers"

[case.citation]
class = "document"
path = "docs/design/diapason-shell-policy-design.md"
lines = [197, 200]
document_status = "Draft target architecture; no implementation claim."

[case.input]
kind = "structured-invocation"
file = "cases/diapason-r1-empty-argument.toml"
argument_count = 3

[case.observation]
kind = "argument-boundaries-preserved"
statement = """
Three arguments are reported in order; the empty second argument is retained \
and has no shell source span."""
```

No shell analysis behaviour is added. The existing `greet()` function and the
public API are unchanged. The work answers the roadmap question "whether a
serialized boundary is needed" as a recommendation for the maintainer to
ratify. It does not select a parser, a compiler promise, or a wire format.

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
- The corpus records what a consumer's sources say and do. It does not judge a
  consumer. An observation is stated as evidence Kumadori would report, never
  as a verdict on the consumer's admission or policy.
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
- Nothing is copied verbatim from a consumer repository: no fixture, code,
  schema, or test table. Kumadori and Netsuke are ISC-licensed, while
  `leynos/vtcode` is Apache-2.0. A verbatim copy needs an explicit maintainer
  licence decision first. Corpus inputs are authored for Kumadori.
- Tests run no subject shell source, spawn no process, read no ambient
  environment variable, and use no network. A check that needs GitHub is a
  host-only check listed outside the repository gates.
- Repository rules in `AGENTS.md` apply: every module starts with a `//!`
  comment; no file exceeds 400 lines; every `assert!` family macro carries a
  message; no `unwrap` or `expect` in helpers; lints are not silenced;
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
files (`*.snap`) are generated and excluded. A binary input, which `git`
reports as `-`, counts as one line.

Classification rules, applied to whole files: everything under `tests/` and
`scripts/`, and the `Makefile`, is code. `Cargo.toml`, `deny.toml`,
`.gitattributes`, `.gitignore`, `typos.local.toml`, `.config/`, and `.github/`
are configuration. Files under `docs/` other than `docs/execplans/`, plus
`README.md` and `AGENTS.md`, are documentation.

Counting commands, run from the repository root. Each prints one net total:

```sh
sum() { awk '{ a += ($1 == "-" ? 1 : $1); d += ($2 == "-" ? 0 : $2) }
  END { print a - d }'; }
git diff --numstat origin/main...HEAD -- tests scripts Makefile \
  ':(exclude)*.snap' | sum
git diff --numstat origin/main...HEAD -- Cargo.toml deny.toml .gitattributes \
  .gitignore typos.local.toml .config .github | sum
git diff --numstat origin/main...HEAD -- docs README.md AGENTS.md \
  ':(exclude)docs/execplans' | sum
git diff --name-only origin/main...HEAD -- . ':(exclude)docs/execplans' \
  ':(exclude)Cargo.lock' ':(exclude)typos.toml' ':(exclude)*.snap' | wc -l
```

- Files: more than 85 non-ExecPlan files changed, stop and escalate. The
  estimate is 14 test modules, about 32 corpus input files, 2 corpus data
  files, 1 feature file, 6 dependency-control fixture files, 7 configuration
  files, and 9 documents: 71, with 20% contingency. Fault fixtures are derived
  in code from one admissible manifest and add no files.
- Code: more than 2,400 net lines, stop and escalate. The estimate is 1,100
  lines of validator, rendering, and tests, and 800 lines of corpus manifest
  and inputs, with 25% contingency.
- Configuration: more than 150 net lines, stop and escalate. The estimate is
  25 lines of development dependencies, 30 of `deny.toml`, 20 of workflow, and
  15 across the remaining files.
- Documentation: more than 800 net lines, stop and escalate. The estimate is
  350 lines for `docs/consumer-baselines.md`, 150 for the ADR, and 180 across
  the design, terms of reference, guides, layout, index, and `AGENTS.md`.
- Interface: any change to `src/` or the public API, stop and escalate.
- Dependencies: any dependency outside the authorized list, or any normal
  dependency at all, stop and escalate.
- Architecture: if a corpus case cannot be expressed without discarding
  material provenance, inventing complete state, or importing the other
  consumer's runtime, stop. That is the stated failure condition of roadmap
  idea 1 and needs a maintainer decision, not a schema workaround.
- Workflow: if wiring `cargo-deny` into `.github/workflows/ci.yml` needs
  anything other than a `cargo binstall` step of the kind the workflow already
  uses, stop and escalate.
- Iterations: if a focused test still fails after 3 attempted fixes, or a
  milestone needs more than 4 full gate runs, stop and escalate.
- Ambiguity: if a consumer source can be read as either `implemented` or
  `proposed` and the choice changes a requirement's coverage, record the case
  as the weaker state and escalate.

Budget evidence: the only comparable history is
`docs/execplans/establish-design-foundations.md`. It set no size budget, so
there is no record of budget increases to learn from. Its recorded lessons do
inform this plan: the spelling gate reads tracked files, so new files must be
staged before `make spelling` sees them, and gate limitations must be reported
separately from passes.

## Risks

- Risk: a consumer baseline moves again between approval and implementation,
  so cited paths or line ranges go stale. Severity: medium. Likelihood: high.
  Mitigation: `EP-M1` re-reads the heads at execution time and records both the
  design-time and the refreshed pins; citations use full commit identifiers and
  never a branch name.
- Risk: the observation vocabulary becomes a speculative API that later tasks
  must honour. Severity: medium. Likelihood: medium. Mitigation: the vocabulary
  is test-support data, changed atomically with its only caller. `D4` records
  that it is provisional and not binding on tasks 1.2.x.
- Risk: the corpus is read as Kumadori judging a consumer.
  Severity: medium. Likelihood: medium. Mitigation: `D11` replaces any
  good-or-bad marking with a factual `relation`; a divergence must cite the
  consumer's own document.
- Risk: the dependency gate passes vacuously because the library has no
  dependencies yet. Severity: high. Likelihood: certain without a control.
  Mitigation: `INV-7` requires three committed controls, and the planning probe
  in `Artefacts and notes` shows the tool rejects and accepts them as required.
- Risk: the spelling gate and the Markdown formatter fight the corpus.
  `make spelling` reads every tracked file and `make fmt` re-aligns tables.
  Severity: medium. Likelihood: high without mitigation. Mitigation: `EP-M2`
  excludes `tests/corpus/cases/` from spelling, marks inputs `-text` in
  `.gitattributes`, and `L-2` compares parsed cells, not bytes.
- Risk: Diapason builds with stable Rust 1.93.0, while Kumadori and Netsuke pin
  Polonius-enabled nightly compilers, and `docs/polonius.md` and `AGENTS.md`
  ask for code that relies on Polonius. A core that only compiles under
  Polonius cannot be consumed by Diapason. Severity: high. Likelihood: medium.
  Mitigation: this plan adds no library code. The ADR and design §12 (GAP2)
  already hold compiler choice open for task 1.2.1; `EP-M4` adds this evidence
  to that open item and selects nothing.
- Risk: the maintainer does not accept the boundary decision, or accepts it
  with changes. Severity: medium. Likelihood: medium. Mitigation: `EP-M4` ends
  in a coherent state with the ADR still `Proposed`; `EP-M5` is a separate,
  small milestone.
- Risk: a requirement has no honest witness in one consumer. Diapason's
  documents name automatic rewriting as a non-goal, so R6 has no Diapason case;
  several Netsuke witnesses exist today only for PowerShell, which the design
  defers. Severity: medium. Likelihood: certain. Mitigation: `INV-1` admits an
  explicit cited waiver and never a fabricated case; a missing POSIX or Bash
  witness is a reported finding against roadmap idea 1, not something to paper
  over.
- Risk: name-based bans cannot express "Ninja" or "Diapason runtime services",
  and a renamed crate evades them. Severity: low. Likelihood: medium.
  Mitigation: the ADR states the gate's limits; task 1.2.3 owns confirmation
  against real consumer builds.

## Progress

- [x] (2026-12-24 17:49Z) Branch, base, and task confirmed; reconnaissance of
  the scaffold, both consumer baselines, and the draft prototype completed;
  initial draft committed as `1df6ccd`.
- [x] (2026-12-24 18:00Z) Community-of-experts review (verification,
  consumer-boundary, and delivery lenses) applied; see `Revision note`.
- [ ] Plan approved by the maintainer.
- [ ] `EP-M1` Consumer baselines refreshed and recorded.
- [ ] `EP-M2` Corpus contract validator proven against derived fault
  manifests.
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
- Observation: the design says tracker #1104 "records acceptance" of the
  programme in Netsuke's Request for Comments (RFC) 0036. The tracker body says
  the RFC was merged to `main` as `bf7f9e8ccd0188ebb69ed6e282f4d8639866e769`;
  the RFC's own status line still reads `Proposed` at both the pinned and the
  current head. Evidence: `gh issue view 1104 -R leynos/netsuke`; RFC line 6.
  Impact: every Netsuke case that cites RFC text is `proposed`. `EP-M1` quotes
  both wordings and does not upgrade either.
- Observation: none of the five defects named in the tracker's harmonization
  register has a merged fix; four have open pull requests and one has none. A
  sixth entry, #967, is closed with a merged fix. Evidence: tracker register,
  read 2026-12-24. Impact: cases derived from the open fixes are `draft-stack`;
  #967 can supply an `implemented` byte-preservation case.
- Observation: Netsuke's shared PowerShell list code rejects an entry that
  leaves a quoted region open, while the tracker lists the corresponding fix as
  not yet raised. Evidence:
  `src/ir/from_manifest/support/command_resolution.rs` lines 45–48 at
  `5ab9ea9c`; tracker register. Impact: `EP-M1` records the conflict in the
  register without resolving it.
- Observation: Diapason's documents cite `brush-parser` 0.4.0 as researched and
  not selected, while the draft prototype pins `=0.5.0`. The crate's current
  release is 0.5.0, MIT-licensed, with a declared minimum Rust version of
  1.88.0. Evidence: `crates.io` record read 2026-12-24; prototype `Cargo.toml`.
  Impact: evidence for task 1.2.1 only.
- Observation: the draft prototype puts the parser and Regorus in one crate,
  which differs from the split the merged Diapason design proposes. Evidence:
  prototype `Cargo.toml` lines 10 and 15; design lines 119–122. Impact:
  recorded as a `draft-stack` divergence in the reuse inventory.
- Observation: the documentation style guide defines ADR status values and an
  amendment banner, but no procedure for promoting `Proposed` to `Accepted`.
  Evidence: `docs/documentation-style-guide.md` lines 717–752. Impact: `D6`
  defines the procedure this plan uses.
- Observation: `Cargo.lock` is neither tracked nor ignored.
  Evidence: `git ls-files` and `.gitignore` at the base. Impact: `D7` proposes
  tracking it.
- Observation: the prototype's `graph.rs` and `legacy.rs` are not declared in
  its `lib.rs`, and the merged Diapason design does not mention the sealed
  memory-file handoff that the prototype's guide describes. Evidence: prototype
  `src/lib.rs` at `32a7ee70`; searches of the merged design for `seal`,
  `memfd`, and `handoff` find nothing. Impact: the handoff is `draft-stack`
  evidence only. `EP-M1` must read the parent module before classifying those
  files.

## Decision log

- D1. Decision: keep the design-time pins of 2026-12-14 as a historical
  baseline set and add a refreshed set captured at the start of `EP-M1`.
  Rationale: the design's footnotes cite the earlier commits and must remain
  resolvable; the corpus must describe consumers as they are when it is
  written. Rejected alternative: silently re-pinning, which would erase which
  evidence the draft actually used. Date/Author: 2026-12-24, planning agent.
- D2. Decision: the corpus and its validator are test-support assets under
  `tests/`, not library API and not a separate crate. Rationale: the corpus is
  evidence about consumers, not a product feature; `docs/kumadori-design.md`
  §3.1 says not to create a workspace of crates before a consumer needs one.
  Rejected alternative: a public `corpus` module or feature, which would add
  public surface with no consumer. Promotion path: when task 1.2.1 or 1.2.3
  needs the loader from another test target, promote it under the `AGENTS.md`
  abstraction policy. Date/Author: 2026-12-24, planning agent.
- D3. Decision: three evidence states, each derived from two explicit fields:
  the baseline's kind and the citation's class. Table 3 is the complete rule. A
  citation of a document also records that document's own status line verbatim,
  so an accepted ADR and a proposed RFC stay distinguishable inside the
  `proposed` state. Rationale: a path prefix cannot tell a wired function from
  a README, or an accepted record from a proposal; explicit fields can, and a
  test can check them. Whether a `code` citation is truly wired remains a
  reviewed claim (`AXIOM-CONSUMER`), not something the validator can know.
  Rejected alternative: deriving the state from the path. Date/Author:
  2026-12-24, planning agent; revised after review.
- D4. Decision: expected observations use the closed set of kinds in Table 4
  plus a one-sentence statement, and each kind lists the requirements it may
  witness. The set is provisional. Rationale: a closed set lets the validator
  reject a misspelt or authority-bearing kind, and the kind-to-requirement
  relation stops one case from claiming all seven requirements. No analyser
  exists, so observations use the vocabulary of `docs/context.md`, not API
  values. Rejected alternative: prose only, which cannot be checked.
  Date/Author: 2026-12-24, planning agent; revised after review.
- D5. Decision: seed the dependency boundary with `cargo-deny`'s `bans` check
  over the normal dependency closure, with committed controls. Rationale: it is
  the established tool, it separates normal from development dependencies, and
  the planning probe confirmed its behaviour offline. Rejected alternatives: a
  test that parses `Cargo.toml` (misses transitive dependencies) and a test
  that runs `cargo metadata` (a test that spawns Cargo). This is a seed, not
  the confirmation: roadmap task 1.2.3 owns "dependency checks confirm the
  agreed boundary" against consumer builds. Date/Author: 2026-12-24, planning
  agent.
- D6. Decision: ratification is a two-step procedure inside one pull request.
  `EP-M4` revises the ADR with status `Proposed`. The maintainer accepts by an
  explicit comment on the pull request that names the ADR. Only then does
  `EP-M5` set the status to `Accepted` with the date and a one-paragraph
  summary. Rationale: the style guide names the statuses but no promotion
  procedure; acceptance is the maintainer's decision; and GitHub does not let
  an author approve their own pull request, so a comment is the workable
  record. Rejected alternative: setting `Accepted` in the same commit as the
  content. Date/Author: 2026-12-24, planning agent; the maintainer must confirm.
- D7. Decision: propose tracking `Cargo.lock` from `EP-M2`.
  Rationale: the design asks for a locked verification fixture; gates that
  resolve development dependencies are otherwise not reproducible, and
  `make audit` then audits a known set. This is a repository policy choice the
  maintainer owns. Date/Author: 2026-12-24, planning agent; the maintainer must
  confirm.
- D8. Decision: recommend a three-part answer to the serialized-boundary
  question. (a) No public or persisted serialized format is committed; Q4 and
  GAP6 stay open. (b) The core's contract must include a whole-result
  validation entry that accepts untrusted, already-decoded parts, so a host
  that runs analysis in a worker can re-establish validated evidence on its own
  side. (c) The codec, sealing, and transport across that worker boundary
  remain the host's. Rationale: Diapason's merged design runs analysis itself
  in restricted workers, and design §7.2 says a worker payload is untrusted and
  that deserialization alone cannot construct validated evidence. A purely
  in-process answer would leave that host unable to validate. Netsuke has no
  transport need. Rejected alternatives: committing a wire format now (no
  consumer has stated one) and declaring serialization entirely out of the
  core's concern (contradicts §7.2). Date/Author: 2026-12-24, planning agent;
  revised after review; the maintainer decides.
- D9. Decision: no Verus proof and no Kani harness is part of this step.
  Rationale: see `Formal verification decision`. Date/Author: 2026-12-24,
  planning agent.
- D10. Decision: delete `tests/stub.rs` in `EP-M2`.
  Rationale: the file's own comment requires deletion once real tests exist.
  Date/Author: 2026-12-24, planning agent.
- D11. Decision: each case carries a factual `relation` to the consumer's
  cited source: `mirrors` (the observation restates what the source says or
  does), `diverges-from-cited-contract` (the consumer's code differs from the
  consumer's own cited document; both are cited), or `consumer-owned-surface`
  (the behaviour belongs to a surface Kumadori does not analyse, recorded to
  mark the boundary). Rationale: the first draft used `preserve` and
  `contrast`, which made Kumadori the judge of a consumer's behaviour. A
  relation states a fact a consumer maintainer can confirm. Rejected
  alternative: omitting such cases, which would hide the boundary the step
  exists to establish. Date/Author: 2026-12-24, planning agent, after review.
- D12. Decision: each case names a `dialect`, and coverage is counted for the
  initial POSIX and Bash profile separately from PowerShell. Rationale: design
  §12 defers PowerShell from the initial qualified implementation. A
  requirement witnessed only by a PowerShell case has no witness in the profile
  that step 1.2 will qualify. Date/Author: 2026-12-24, planning agent, after
  review.
- D13. Decision: each case names two owners: a `case_owner` in Kumadori and a
  `behaviour_owner` in the consumer, with a tracker reference where one exists.
  Rationale: the roadmap asks for an owner per mapping; the party that keeps
  the case current and the party that owns the behaviour are different.
  Date/Author: 2026-12-24, planning agent, after review.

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
  empty `[dependencies]` table, and a strict lint set. `unwrap_used`,
  `expect_used`, `indexing_slicing`, `panic_in_result_fn`,
  `missing_assert_message`, and `self_named_module_files` are denied;
  `clippy.toml` relaxes only `expect` inside tests.
- `rust-toolchain.toml` pins `nightly-2026-12-10`.
- No test library is present: `rstest`, `rstest-bdd`, `insta`, `proptest`,
  `googletest`, and `pretty_assertions` are all absent.
- No proof tooling is configured: there is no `kani`, `verus`, or `proof`
  Makefile target and no `tools/kani` or `tools/verus` directory. The host has
  `prover-tools` installed, which is a host fact and not repository
  configuration.
- No `deny.toml` exists. The host has `cargo-deny` 0.22.1; the repository does
  not configure it.
- No `.gitattributes` exists. `typos.local.toml` has an empty file exclusion
  list.
- `docs/repository-layout.md` places tests under `tests/` and documents under
  `docs/`; it prescribes no fixture or corpus location.

### Gates

`make all` runs `check-fmt`, `lint`, `test`, `test-ui`,
`test-workflow-contracts`, and then `spelling`. `make markdownlint` runs
`markdownlint-cli2` and then `spelling`. `make nixie` validates Mermaid
diagrams. `make check-fmt` includes `mdtablefix --check`, which fails on
unwrapped prose or unaligned tables, so run `make fmt` after editing Markdown.
`make spelling` enumerates files with `git ls-files`, so a new file must be
staged before the gate checks it. `make audit` runs `cargo audit`.

Continuous integration (CI), in `.github/workflows/ci.yml`, has one job,
`build-test`, triggered only by `pull_request` events and with no path filter:
a documentation-only pull request runs the full job, and a push runs CI only
while a pull request is open. It installs tools with `cargo binstall`. It does
not run `make nixie`.

On this host, the `scrutineer` subagent is the designated runner for full gate
sequences; other subagents do not run them.

### Consumer evidence gathered during planning

These observations were made on 2026-12-24 from the commits named. They are
inputs to the plan; `EP-M1` re-verifies each before recording it.

| Source                   | Commit read                                | Evidence state | Facts relevant to this step                                                                                                                                |
| ------------------------ | ------------------------------------------ | -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Netsuke default branch   | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | implemented    | Edition 2024, `nightly-2026-11-10`, no shell parser dependency; uses `shlex` and `shell-quote`. Entries are re-quoted into an `eval` payload.              |
| Netsuke RFC 0036         | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | proposed       | Status `Proposed`. Defines provenance, admission, encoding, and replacement contracts, marker neutralization (§4.1), and work items SP-01–SP-09.           |
| Netsuke ADR 0043         | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | proposed       | Status `Accepted`; integration planned. Keeps direct argument-vector templates separate from shell mode.                                                   |
| Netsuke tracker #1104    | read 2026-12-24                            | proposed       | Programme open; SP-01–SP-03 and the parser and proof-policy decision issues are open; no named defect has a merged fix.                                    |
| Diapason default branch  | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | implemented    | Stable Rust `1.93.0`. `ShellSnapshot` records shell path, kind, environment, and configuration fingerprints, captured by a login shell.                    |
| Diapason design and RFC  | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | proposed       | Design status "Draft target architecture; no implementation claim". Analysis runs in restricted workers; analyser returns no authority; host owns Regorus. |
| Diapason prototype, #372 | `32a7ee70e764c5b6ef6338644ea320af995ff565` | draft-stack    | Open draft. Depends on `brush-parser =0.5.0`, `regorus =0.13.0`, and `rustix`. Syntax graph v2 with byte spans, bound to the parser's syntax-tree types.   |

_Table 1: Planning-time consumer evidence and its state._

`ShellSnapshot` does not record dialect version, invocation flags, working
directory, options, aliases, functions, traps, or command-resolution state. A
Diapason adapter therefore cannot supply those fields; the shared contract must
let them remain explicitly unknown.

### Signposts

Documents: `docs/terms-of-reference.md` (goals G1–G5, success criteria S1–S5,
constraints C1–C5, assumptions A1–A3, questions Q1–Q5), `docs/context.md`
(vocabulary), `docs/kumadori-design.md` (requirements R1–R7 in §2, verification
obligations V1–V8 in §11, gaps GAP1–GAP7 in §12),
`docs/adrs/adr-0001-analysis-policy-boundary.md`, `docs/developers-guide.md`,
`docs/polonius.md`, `docs/reliable-testing-in-rust-via-dependency-injection.md`,
`docs/rust-testing-with-rstest-fixtures.md`, `docs/rust-doctest-dry-guide.md`,
and `docs/documentation-style-guide.md`.

Skills to load when implementing: `rust-router` first, then `rust-unit-testing`
for fixtures and assertions, `proptest` for the mutation properties, `nextest`
if a per-test override is needed, `arch-decision-records` for the ADR revision,
`arch-supply-chain` for `cargo-deny`, `en-gb-oxendict-style` for prose,
`pr-creation` for the pull request, and `execplans` to keep this plan current.
The `kani` and `verus` skills were loaded during planning and are not needed
for implementation; see `Formal verification decision`. Use `codegraph-mcp` for
code exploration and `firecrawl-mcp` for web lookups.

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
  with a full commit identifier or tracker retrieval time, an inspection date,
  and an evidence state. From roadmap 1.1.1 and design §1.1.
- `REQ-TRACE`: every R1–R7 requirement maps to a consumer case with a baseline,
  expected observation, and owners. From roadmap 1.1.1.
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
- `GAP-COMPILER-EVIDENCE`: the open compiler decision does not yet record that
  one consumer builds on stable Rust and the other on a nightly.

Trace links:

```plaintext
G1,S1 -> R7 -> REQ-BASELINE -> GAP-STALE-PINS -> EP-M1 -> register in docs/consumer-baselines.md
G2,G3 -> R1..R6 -> REQ-TRACE -> GAP-NO-CORPUS -> EP-M2,EP-M3 -> corpus_contract coverage tests
C3 -> REQ-STATE -> EP-M2,EP-M3 -> corpus_contract state-rule tests
V1,V8 -> REQ-FIDELITY -> EP-M3 -> corpus_contract input and witness tests
C1,GAP1 -> REQ-BOUNDARY -> GAP-ADR-PROPOSED -> EP-M4,EP-M5 -> ADR 0001 sections
C1,Q4,GAP6 -> REQ-NO-AUTHORITY -> GAP-NO-GATE -> EP-M4 -> make check-boundary
A2,Q1,GAP2 -> GAP-COMPILER-EVIDENCE -> EP-M4 -> ADR 0001 outstanding decisions (input to 1.2.1)
```

## Verification plan

### Abstract model

The model is deliberately small. Let `Req = {R1, …, R7}`,
`Consumer = {netsuke, diapason}`, and
`Dialect = {posix, bash, powershell, structured-invocation}`.

A baseline is a record `(id, consumer, repository, kind, pin, inspected)`.
`kind ∈ {default-branch, open-pull-request, tracker}`. For the first two kinds,
`pin` is a commit of 40 lowercase hexadecimal digits. For `tracker`, `pin` is
the issue number and the time its body was retrieved. A register is a finite
set of baselines with unique `id`.

A citation is `(class, path or reference, lines, document_status)` with
`class ∈ {code, document, tracker}`. `lines` is a pair `(a, b)` with
`1 ≤ a ≤ b`, required for `code` and `document`. `document_status` is the cited
document's status line verbatim, required for `document`.

A case is a record with `id`, `consumer`, `dialect`, a non-empty
`requirements ⊆ Req`, `baseline`, `evidence_state`, `relation`, `citation`,
`input`, `observation = (kind, statement)`, `case_owner`, and
`behaviour_owner`. A waiver is `(consumer, requirement, reason, citation)`.

A manifest is `(register, cases, waivers)`. Validation is a total function from
a manifest and an in-memory listing of input files to either `Ok` or a
non-empty list of typed faults, sorted by case identifier and then fault kind.
Malformed TOML, an unknown field, or an unknown enumeration value is a load
fault, reported before validation and never treated as an empty manifest.

| Baseline kind       | Citation class       | Derived evidence state |
| ------------------- | -------------------- | ---------------------- |
| `default-branch`    | `code`               | `implemented`          |
| `default-branch`    | `document`           | `proposed`             |
| `tracker`           | `tracker`            | `proposed`             |
| `open-pull-request` | `code` or `document` | `draft-stack`          |
| any other pairing   | any                  | fault                  |

_Table 3: The complete evidence-state rule (decision D3)._

| Observation kind                 | May witness |
| -------------------------------- | ----------- |
| `source-bytes-preserved`         | R1, R6      |
| `argument-boundaries-preserved`  | R1          |
| `occurrence-provenance-recorded` | R1          |
| `syntactic-role-reported`        | R1, R2      |
| `unresolved-region-reported`     | R2, R5      |
| `possible-effect-retained`       | R2          |
| `context-field-unknown-retained` | R3          |
| `dependency-identity-reported`   | R3          |
| `no-subject-execution`           | R4          |
| `limit-exhaustion-reported`      | R4, R5      |
| `invalid-input-rejected`         | R5          |
| `protected-content-withheld`     | R5          |
| `edit-refused`                   | R6          |
| `untouched-bytes-preserved`      | R6          |
| `ownership-separated`            | R7          |
| `dependency-closure-excludes`    | R7          |

_Table 4: The provisional closed set of observation kinds (decision D4)._

### Invariants and lemmas

- `INV-1` (coverage): for every `(c, r) ∈ Consumer × Req` there is either a
  case for `c` with `r ∈ requirements`, whose dialect is `posix`, `bash`, or
  `structured-invocation`, and whose relation is not `consumer-owned-surface`;
  or exactly one waiver for `(c, r)`; never both. Establishes `REQ-TRACE`.
- `INV-2` (case completeness): `id`, `observation.statement`, `case_owner`,
  and `behaviour_owner` are non-empty; both owners are registered; `id` is
  unique; every requirement in `requirements` is permitted for the observation
  kind by Table 4. Establishes `REQ-TRACE`.
- `INV-3` (baseline resolution): every case's `baseline` names a register
  entry whose `consumer` equals the case's. Establishes `REQ-BASELINE`.
- `INV-4` (state rule): `evidence_state` equals the state Table 3 derives, and
  a pairing Table 3 does not list is a fault. A `diverges-from-cited-contract`
  case carries a second citation of class `document`. Establishes `REQ-STATE`.
- `INV-5` (input integrity): every case input exists in the listing; every
  file in `tests/corpus/cases/` is referenced by exactly one case; the file's
  byte length equals the declared length; a `shell-source` input declared
  `utf-8` decodes; a `structured-invocation` input decodes to exactly
  `argument_count` arguments, each with an encoding tag, with non-UTF-8
  arguments stored as hexadecimal. Establishes `REQ-FIDELITY`.
- `INV-6` (closed vocabulary): loading rejects any observation kind, relation,
  dialect, state, or class outside its enumeration, and the set of kinds equals
  Table 4. Whether a kind "expresses permission" is a review judgement on Table
  4, not a machine check. Establishes part of `REQ-NO-AUTHORITY`.
- `INV-7` (dependency boundary): `cargo deny check bans` accepts the
  `kumadori` package; rejects a control that depends on a banned package
  directly, and one that reaches it transitively, each with a diagnostic naming
  that package; and accepts a control that uses it only as a development
  dependency. The ban list in `deny.toml` equals the list in the ADR.
  Establishes part of `REQ-NO-AUTHORITY`.
- `INV-8` (witness presence, checked against bytes): the corpus contains an
  input with a multibyte UTF-8 sequence, an invocation with an empty argument,
  an invocation with a non-UTF-8 argument, a composed input of more than one
  fragment, two placeholders of identical spelling, an and-list or or-list
  after a command of unknown status, and a benign canary value. Establishes
  `REQ-FIDELITY`.
- `INV-9` (register well-formedness): baseline identifiers are unique; commit
  pins are 40 lowercase hexadecimal digits; inspection dates parse; every
  citation has `a ≤ b`. Establishes `REQ-BASELINE`.
- `L-1` (fault detection is exact): for a manifest admissible by construction,
  validation returns `Ok`. For each mutation class, validation of the mutated
  manifest returns exactly the fault set the generator predicted for that
  mutation, and every fault names the mutated site. A mutation predicted to
  leave the manifest admissible must return `Ok`.
- `L-2` (document agreement): the cells of the register and traceability
  tables in `docs/consumer-baselines.md` equal the cells rendered from the
  validated manifest.
- `L-3` (order independence): permuting the cases of a manifest does not
  change the validation result.

### Axioms (trusted, not verified here)

- `AXIOM-GIT`: a 40-digit commit identifier names immutable content. Tracker
  bodies are mutable, which is why a tracker pin records a retrieval time.
- `AXIOM-TOML`: the `toml` crate rejects malformed documents and, with
  `deny_unknown_fields`, unknown keys. Exercised by load tests on the real
  crate.
- `AXIOM-DENY`: `cargo deny check bans` with `[graph] exclude-dev = true`
  evaluates the normal dependency closure by package name. Exercised by the
  three controls on the real tool; observed during planning.
- `AXIOM-CONSUMER`: a cited source at its pin says what the case claims, and a
  `code` citation points at wired, executable code. Not machine-verified;
  checked by the host-only citation check and by consumer review.

### Methods per obligation

- Obligation: `INV-1` to `INV-4`, `INV-9`.
  Method: `rstest` tables, one row per fault class, over manifests derived in
  code from a single admissible manifest; plus `L-1`. Rationale: each invariant
  is a finite partition with named boundaries; Table 3 is enumerated
  exhaustively, including every unlisted pairing. Artefact:
  `tests/corpus_contract/validate_tests.rs`. Evidence: red, `validate` is a
  stub returning `Ok(())`, so every fault row fails its assertion; green, each
  row returns exactly its fault. Non-vacuity: the admissible manifest is the
  witness that the preconditions are satisfiable. An ablation table runs
  `validate` with each check disabled through a test-only parameter and asserts
  that exactly that check's faults disappear, so no check is dead.
- Obligation: `INV-5`, `INV-8`.
  Method: `rstest` tables over an in-memory `InputListing`, and one test over
  the committed corpus. Rationale: finite classes of file fault; an in-memory
  listing needs no temporary directory. Domain: missing file, orphan file,
  length mismatch, invalid UTF-8, argument-count mismatch, missing encoding
  tag, undecodable hexadecimal. Artefact:
  `tests/corpus_contract/input_tests.rs`. Non-vacuity: witness presence is
  computed from the bytes, not from a label, so replacing the multibyte input
  with ASCII fails the gate.
- Obligation: `INV-6`.
  Method: an `rstest` table of rejected values (`allow`, `deny`, `approved`,
  `is-safe`, a misspelt valid kind) with a valid kind as a positive row, and a
  test that the enumeration equals Table 4 as committed in
  `docs/consumer-baselines.md`. Artefact:
  `tests/corpus_contract/load_tests.rs`. Non-vacuity: the positive row loads;
  adding a kind in code without the document fails.
- Obligation: `L-1`, `L-3`.
  Method: `proptest`, one property per mutation class, selected by `rstest`
  cases so every class runs deterministically. Rationale: the claim ranges over
  manifests and mutation sites. Domain: 2–6 baselines, 14–24 cases, 0–7
  waivers. Mutation classes: drop a sole-cover case; drop a redundant case
  (stays admissible); blank each required field; retarget to a missing
  baseline; retarget to the other consumer's baseline; retarget to a baseline
  of another kind; flip the state; duplicate an identifier; add a waiver that
  conflicts with a case; use a requirement the kind does not permit; permute
  the cases. Artefact: `tests/corpus_contract/mutation_property.rs`. Evidence:
  `make test TEST_FLAGS='--all-features --test corpus_contract'`. Non-vacuity:
  the oracle is the generator's own prediction, computed from the model without
  calling `validate`. Equality of fault sets, not containment, rejects a
  validator that reports everything. Nothing is filtered. The configuration is
  explicit in code (case count, no environment overrides, failure persistence
  to a committed regression file).
- Obligation: `L-2`.
  Method: a test that parses the marked tables in the document into cells and
  compares them with the rendered cells, using `pretty_assertions`. Rationale:
  comparing cells survives `make fmt` re-aligning the tables. Artefact:
  `tests/corpus_contract/document_tests.rs`. Non-vacuity: changing one cell in
  the document fails with a cell-level diff.
- Obligation: fault and load-error reports are stable and withhold protected
  content. Method: `insta` snapshots of the rendered reports per fault class,
  paired with assertions on the typed values. Rationale: one output format
  across many variants. Artefact: `tests/corpus_contract/snapshots/`.
  Non-vacuity: `Fault` carries no input bytes by construction, so the real leak
  path is a TOML parse error that quotes its source line. A malformed manifest
  with the canary on the faulty line must produce a `LoadError` whose rendering
  omits the canary; rendering the underlying error directly is the negative
  control that does contain it.
- Obligation: `INV-7`.
  Method: `make check-boundary`, verified against the real tool. Artefact:
  `deny.toml`, `tests/boundary-controls/`, `scripts/check-boundary.sh`, and
  `tests/boundary_list.rs` for list equality. Evidence: red, with an empty ban
  list the script fails because a control that must be rejected was accepted;
  green, all four expectations hold. Non-vacuity: the script requires exit
  status 2 and the text `error[banned]` naming the package for the two
  rejecting controls, so a missing tool or a manifest error cannot pass as a
  rejection. The development-only control shows the exclusion of development
  dependencies is in effect.

### Formal verification decision

No Verus proof and no Kani harness is warranted in this step. The executable
logic introduced is validation of a finite, human-authored manifest. It has no
arithmetic, no unbounded sequence property, and no `unsafe` code, and it is not
shipped to consumers. Enumerated tables and mutation properties give
proportionate assurance. A proof would establish properties of test support and
leave every product boundary unverified. The decision is `D9`.

This step does constrain later proofs. The statements below are hypotheses
about obligations that later tasks own, recorded so that the corpus carries the
witnesses those tasks will need. They are not binding on those tasks, are not
proved here, and no `assume`, `admit`, or trusted proof body may be added to
make them appear so.

- V1, owned by task 1.2.2. For an accepted source map over a byte sequence,
  show that the typed segments cover the output exactly once in order, that
  each occurrence identity has exactly one origin span, that mapping a span out
  and back returns it where the relation is defined, and that a map with a gap,
  an overlap, or a boundary inside a multibyte sequence is rejected. Corpus
  consequence: inputs are stored as bytes; `INV-8` requires a multibyte witness
  and two placeholders of identical spelling.
- V5, owned by phase 4. For edits `(a_i, b_i, r_i)` over a source `s` with
  `a_i ≤ b_i ≤ a_{i+1}` and `b_n ≤ |s|`, show that each output byte is either a
  replacement byte or the source byte at an offset given by the cumulative
  length difference of the earlier edits; and that overlapping, unsorted,
  out-of-range, and stale-source edit sets are refused. Corpus consequence: the
  Netsuke R6 cases include adjacent, empty, and length-changing edits and carry
  Netsuke's SP-07, SP-08, and proof-policy prerequisites as conditions recorded
  by the behaviour owner.
- V3, owned by phase 3. Show that each transfer function over-approximates the
  concrete step it models, that join is an upper bound of its operands, and
  that widening never removes a possible effect. Corpus consequence: the
  unknown-status and-list case expects both successors to remain possible.

### Suggested BDD features

The repository has no behaviour-driven development (BDD) runner today. This
plan authorizes `rstest-bdd` as a development dependency, so these scenarios
are adopted. Feature file: `tests/features/conformance_corpus.feature`. They
run within the `corpus_contract` test target under `make test`.

```gherkin
Feature: The shared conformance corpus accounts for every requirement
  Scenario: Every requirement has a consumer case or a cited waiver
    Given the committed corpus manifest
    When the corpus contract is validated
    Then validation succeeds
    And each consumer has a case or a waiver for each of R1 to R7

  Scenario: A case without a behaviour owner is rejected
    Given a manifest in which one case has an empty behaviour owner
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

  Scenario: A PowerShell-only witness does not cover the initial profile
    Given a manifest whose only Netsuke case for R3 has the powershell dialect
    When the corpus contract is validated
    Then validation fails with an uncovered-requirement fault for netsuke R3

  Scenario: An authority-bearing observation is refused
    Given a manifest whose case observes the kind "allow"
    When the manifest is loaded
    Then loading fails and names the unknown observation kind
```

Links: scenario 1 to `INV-1` and `EP-M3`; scenarios 2 to 6 to `INV-2`, `INV-4`,
`INV-1`, `INV-1`, and `INV-6` respectively, all in `EP-M2`.

## Plan of work

### Delivery protocol

All implementation happens on this branch, in the pull request that carries
this plan. When implementation starts, retitle the pull request to drop the
`Plan:` prefix. Commit after each coherent change, with the gates relevant to
that change passing, and push after every commit. Checkpoint commit messages
end with `[skip ci]`; the commit that completes a milestone omits it and is
pushed only after the full gate sequence in `Concrete steps` passes. Because CI
runs on `pull_request` events, the pull request must stay open. If the
maintainer declines the ADR in `EP-M5`, the pull request may still merge with
the ADR `Proposed`, task 1.1.1 ticked, and task 1.1.2 open.

### `EP-M0` Planning probe (completed, not repeated)

Question: does `cargo deny check bans` reject a banned package by name when it
is a local path package, directly and transitively, accept it as a
development-only dependency, and run offline? Result, recorded in
`Artefacts and notes`: yes to all four, with exit status 2 and `error[banned]`.
The tool writes a `Cargo.lock` beside each manifest it checks. The scratch
files were in `/tmp` and are not retained.

One probe remains for the start of `EP-M2`: confirm whether
`panic_in_result_fn` fires on `assert!` inside a test that returns `Result`. If
it does, such tests use `verify_that!(..)?` and `prop_assert!` only.

### `EP-M1` Refresh and record consumer baselines

Assigned: `REQ-BASELINE`, `REQ-STATE`, `GAP-STALE-PINS`, `D1`.

Create `docs/consumer-baselines.md`. Section 1 is the register: one row per
source, giving the consumer, repository, design-time pin, refreshed pin read at
the start of this milestone, inspection date, baseline kind, and licence.
Section 2 records each cited programme item: the status line of RFC 0036 and of
ADR 0043 verbatim, the state of tracker #1104 and its child issues, the state
and head of pull request #372, and each registered defect with its fix pull
request and merge state. It records the conflict between the tracker and the
shared-list code without resolving it. Section 3 records the drift between the
two pin sets for every path the design cites. Section 4 records the compilers:
each consumer's `rust-toolchain.toml` verbatim. Section 5 is the refresh
procedure with the commands in `Concrete steps`.

Read the prototype module that declares `graph` and `legacy`, and the callers of
`ShellSnapshot`, and record whether each is wired.

Add the document to `docs/contents.md` and `docs/repository-layout.md`, and add
this plan to the execution-plan entry in `docs/contents.md`. In
`docs/kumadori-design.md` §1.1, add one sentence pointing to the register as
the current baseline and leave its Table 1 as the historical record. Correct
the sentence about tracker #1104 only to match what the tracker says.

This milestone adds no code, so there is no red test. Its evidence is the
host-only citation check and the Markdown gates.

### `EP-M2` Corpus contract validator

Assigned: `REQ-TRACE`, `REQ-STATE`, `REQ-NO-AUTHORITY`, `GAP-NO-CORPUS`,
`D2`–`D4`, `D7`, `D10`–`D13`.

Add the authorized development dependencies to `Cargo.toml`. Create the
integration test target `tests/corpus_contract/main.rs` with these modules,
each beginning with a `//!` comment and each under 400 lines: `model.rs`
(record types and closed enumerations), `load.rs` (TOML loading through
`cap_std` and `camino`, returning a typed load error that never echoes source
text), `validate.rs` (one small function per invariant, composed by `validate`),
`render.rs` (register, matrix, and report rendering), `support.rs` (the
admissible manifest builder and mutation helpers), and the test modules named in
`Verification plan`. Helpers return `Result`; none uses `unwrap`, `expect`, or
indexing.

Work test-first. Write `validate` as a stub returning `Ok(())`, write
`validate_tests.rs`, and observe each fault row fail. Implement one invariant
at a time. Add the ablation table, the mutation properties, the rendering tests
on the admissible manifest, and the `insta` snapshots. Add
`tests/features/conformance_corpus.feature` and its step definitions in
`behaviour.rs`, driving scenarios 2 to 6.

Add `.gitattributes` with `tests/corpus/cases/** -text`. Add
`tests/corpus/cases/` and `tests/**/snapshots/` to the file exclusions in
`typos.local.toml`, run `make spelling`, and commit the regenerated
`typos.toml`. Delete `tests/stub.rs`. Track `Cargo.lock` if `D7` is confirmed.

Document in `docs/developers-guide.md` the corpus layout, the schema, the state
rule, and the reuse policy: test-support modules are private to their target,
and a second target that needs the loader triggers promotion under the
`AGENTS.md` abstraction policy instead of a copy. Add `tests/corpus/`,
`tests/corpus_contract/`, and `tests/features/` to `docs/repository-layout.md`.

### `EP-M3` Populate the shared corpus

Assigned: `REQ-TRACE`, `REQ-FIDELITY`, `REQ-STATE`.

Create `tests/corpus/baselines.toml` from the register and
`tests/corpus/manifest.toml`, with inputs under `tests/corpus/cases/`. Author
every input afresh. Table 5 is the starting inventory, with the state each
shape had at the planning-time pins. Each row becomes one or more cases; each
citation is re-verified against the refreshed baseline, and a shape whose state
cannot be confirmed is recorded as the weaker state.

| Req | Consumer | Case shape                                                                                            | State at planning time                 |
| --- | -------- | ----------------------------------------------------------------------------------------------------- | -------------------------------------- |
| R1  | Netsuke  | Authored, marker-neutralized, and emitted stages; length-changing neutralization; one map per marker. | proposed (RFC 0036 §4.1)               |
| R1  | Netsuke  | Entry text analysed differs from the `eval`-requoted text that runs.                                  | implemented (command-list renderer)    |
| R1  | Netsuke  | Script bytes preserved through the `printf` transport (#967).                                         | implemented, to confirm at refresh     |
| R1  | Netsuke  | Direct argument-vector template kept apart from shell mode.                                           | proposed (ADR 0043, status `Accepted`) |
| R1  | Diapason | Structured arguments with an empty argument and a non-UTF-8 argument.                                 | proposed (design)                      |
| R1  | Diapason | Redirection operand kept distinct from the command and its quote context.                             | proposed (design)                      |
| R2  | Netsuke  | Dynamic `eval` payload reported as an unresolved region.                                              | implemented (command-list renderer)    |
| R2  | Netsuke  | `#` inside a word is not a comment.                                                                   | implemented (advisory scanner)         |
| R2  | Diapason | And-list and or-list after a command of unknown status keep both successors.                          | proposed (design)                      |
| R2  | Diapason | Uncalled function body is syntax without reachable effect.                                            | draft-stack (prototype graph)          |
| R3  | Netsuke  | Lexical state carried between entries of a shared list.                                               | implemented for PowerShell only        |
| R3  | Diapason | Absent and denied observations are distinct; a file created after capture.                            | diverges: design against snapshot code |
| R3  | Diapason | Context fields the snapshot does not record stay explicitly unknown.                                  | proposed (design)                      |
| R4  | Netsuke  | Nesting cap on `eval` analysis.                                                                       | implemented (command-list renderer)    |
| R4  | Netsuke  | Manifest-time `shell()` and `grep()` run commands.                                                    | consumer-owned surface                 |
| R4  | Diapason | Nested substitution is analysed without creating anything.                                            | proposed (design)                      |
| R4  | Diapason | Oversize input yields explicit exhaustion; the prototype faults the whole probe.                      | proposed; draft-stack diverges         |
| R4  | Diapason | State capture by login shell.                                                                         | consumer-owned surface                 |
| R5  | Netsuke  | Failure output names attribution and entry index only.                                                | implemented (command-list renderer)    |
| R5  | Diapason | Incomplete input is a failure, not an empty result; canary withheld from diagnostics.                 | proposed, citation to confirm          |
| R6  | Netsuke  | Ordered non-overlapping replacement; adjacent, empty, and length-changing edits.                      | proposed (RFC 0036 §5.2)               |
| R6  | Netsuke  | Marker in a heredoc delimiter is refused.                                                             | proposed; fix pull request is draft    |
| R6  | Diapason | Waiver: automatic rewriting is a stated non-goal.                                                     | proposed (RFC 0001)                    |
| R7  | Netsuke  | Advisory lint is not an emission authority; programme ownership in tracker #1104.                     | proposed (RFC 0036 and tracker)        |
| R7  | Diapason | Analysis crate owns the parser; policy crate owns Regorus.                                            | proposed; prototype diverges           |

_Table 5: Starting case inventory with planning-time evidence states._

Table 5 shows that Netsuke's R3 has, at planning time, an implemented witness
only for PowerShell. If the refreshed baseline offers no POSIX or Bash witness,
record a cited waiver or a `proposed` case and report the finding to the
maintainer; do not stretch a PowerShell case to cover it.

Add the witness inputs `INV-8` requires. Add scenario 1 to the behaviour tests.
Write the register and matrix tables into `docs/consumer-baselines.md` between
marker comments and add the `L-2` test.

Request confirmation from the consumer maintainers that their cases, states,
and behaviour owners are right, through the pull request, and link their
replies. Task 1.1.1 is ticked only with that confirmation, unless the
maintainer waives it under `Owner decisions`.

### `EP-M4` Boundary decision package and dependency gate

Assigned: `REQ-BOUNDARY`, `REQ-NO-AUTHORITY`, `GAP-NO-GATE`, `GAP-ADR-PROPOSED`,
`GAP-COMPILER-EVIDENCE`, `D5`, `D6`, `D8`.

Revise `docs/adrs/adr-0001-analysis-policy-boundary.md`, keeping status
`Proposed`. Add a reuse inventory in which each row cites a baseline and its
evidence state. Table 6 is the planning-time classification to verify and
complete. A reuse candidate is a design or contract to reimplement and qualify,
not code to copy.

| Group                | Items                                                                                                                                                                                                       | Reason                                                                             |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Reuse candidates     | Ideas in the prototype syntax graph: deterministic identifiers, byte spans, structural edge kinds, depth and node caps. Structural graph validation (`graph.rs` identifier, parent, edge, and span checks). | Parser-facing and free of authority; draft-stack, and bound to the parser's types. |
| Reuse candidates     | Netsuke RFC 0036 contracts: analysis source and occurrence map, ordered replacement.                                                                                                                        | Contract-level and proposed; transfer is gated by Netsuke's programme.             |
| Exclusions           | Regorus and all policy evaluation; `units.rs` grant validation; precedence and reduction; generation barrier; policy-unit manifest; replacement and catalogue.                                              | Authority and policy owned by Diapason.                                            |
| Exclusions           | `source`, `discovery`, and `worktree` adapters; worker, supervisor, and sealed handoff; `rustix` use.                                                                                                       | Host capture, operating-system access, and transport owned by Diapason.            |
| Exclusions           | Legacy matcher verdict tables.                                                                                                                                                                              | They carry allow, prompt, and forbid outcomes.                                     |
| Exclusions           | Brush's execution engine (`brush-core`, `brush-shell`); Ninja generation; MiniJinja evaluation; Netsuke's `eval` re-quoting and `shlex` word splitting.                                                     | Execution or consumer-owned composition; a word splitter is not a grammar.         |
| Needs evidence first | Strict JSON parsing; lexical-split facts from the legacy matchers as corpus cases; contextual encoders.                                                                                                     | Unread at planning time, or gated by Netsuke's SP-07, SP-08, and proof policy.     |

_Table 6: Planning-time reuse classification for the decision record._

Add a "Serialized boundary" section stating the three-part recommendation in
`D8`, and the evidence that would reopen part (a): a concrete Diapason worker
adapter requirement or an existing persisted-record obligation. Add the ban
list as normative text between marker comments, with a statement of what a
name-based ban cannot express. Add to "Outstanding decisions", under the
existing compiler item, the evidence that Diapason builds on stable Rust 1.93.0
and Kumadori and Netsuke on Polonius nightlies, and that `docs/polonius.md` and
`AGENTS.md` assume Polonius; select nothing.

Update `docs/kumadori-design.md` §3 and the GAP1 and GAP6 rows of §12, and Q4 in
`docs/terms-of-reference.md`, to cite the ADR's recommendation as pending
ratification. Do not mark any gap or question closed.

Add `deny.toml`:

```toml
[graph]
exclude-dev = true

[bans]
multiple-versions = "allow"
deny = [
  { crate = "regorus" },
  { crate = "brush-core" },
  { crate = "brush-shell" },
  { crate = "brush-interactive" },
  { crate = "netsuke" },
  { crate = "diapason-core" },
  { crate = "diapason-policy" },
  { crate = "vtcode-core" },
]
```

The final list is whatever the ADR records; `tests/boundary_list.rs` asserts
the two are equal. Add three control packages under `tests/boundary-controls/`
(`direct`, `transitive`, `dev-only`), each a minimal manifest with an empty
`src/lib.rs`, using a local path package named `regorus`. Ignore
`tests/boundary-controls/**/Cargo.lock` in `.gitignore`.

Add `scripts/check-boundary.sh`, which runs `cargo deny --offline check bans`
on the repository and on each control, and fails unless the repository and
`dev-only` are accepted and `direct` and `transitive` exit with status 2 and
print `error[banned]` naming `regorus`. Add the Makefile target
`check-boundary`, with a missing-tool hint in the style of `lint-yaml`, and add
it to `all`. In `.github/workflows/ci.yml`, add a `cargo binstall` step for
`cargo-deny` at the version used locally and a `make check-boundary` step that
also runs for Dependabot. Document the target, its flags, and how it differs
from `make audit` in `docs/developers-guide.md`, `docs/users-guide.md`, and the
gate list in `AGENTS.md`; add `deny.toml` and the controls to
`docs/repository-layout.md`.

### `EP-M5` Record acceptance and close

Assigned: `REQ-BOUNDARY`, `D6`.

Runs only after the maintainer's explicit acceptance comment. Set the ADR
status to `Accepted` with the date and a one-paragraph summary of what was
decided, and incorporate any changes the maintainer required. Update the word
"proposed" in `docs/contents.md`, `docs/developers-guide.md`, and
`docs/roadmap.md` line 13 where it describes this ADR. Tick roadmap tasks 1.1.1
and 1.1.2. Search for stale claims with
`grep -rn "proposed" docs --include='*.md' | grep -i "adr\|boundary"`, ignoring
`docs/execplans/`. Complete `Outcomes & retrospective`.

If the maintainer declines or defers, leave the ADR `Proposed`, leave task
1.1.2 unticked, record the reason in `Decision log`, and set this plan to
`BLOCKED`.

## Milestones and plateaus

- `EP-M1`: the baseline register exists and is current.
  Requirements and gaps: `REQ-BASELINE`, `REQ-STATE`, `GAP-STALE-PINS`.
  Acceptance evidence: `EV-M1-register`. The citation check prints `ok` for
  every register row; `make markdownlint` and `make nixie` pass. Conformance
  check:
  - Every design footnote source appears in the register.
  - No evidence state was upgraded without a cited merge.
  - No code, dependency, or interface changed.
  - Trace links for `REQ-BASELINE` are current.

  Recovery: documentation only; revert the milestone commit. Remaining gaps: no
  corpus, no gate, ADR unchanged. Compatibility decision: none.
- `EP-M2`: the validator returns exactly the predicted faults.
  Requirements and gaps: `REQ-TRACE`, `REQ-STATE`, `GAP-NO-CORPUS` (partly).
  Acceptance evidence: `EV-M2-validator`. `make all` and `make audit` pass; the
  fault tables, ablation table, mutation properties, and scenarios 2 to 6 pass;
  the red transcript from the stub is recorded. Conformance check:
  - `INV-1` to `INV-6`, `INV-9`, `L-1`, and `L-3` hold on derived manifests.
  - `src/` is unchanged; only authorized development dependencies were added.
  - No normal dependency exists.
  - No persisted or wire format was introduced; the manifest is test data.

  Recovery: revert the milestone commits; `tests/stub.rs` returns with them.
  Remaining gaps: the committed corpus is empty. Compatibility decision: none.
- `EP-M3`: both consumers' cases cover R1–R7 and the document agrees.
  Requirements and gaps: `REQ-TRACE`, `REQ-FIDELITY`, `GAP-NO-CORPUS`.
  Acceptance evidence: `EV-M3-corpus`. `make all` passes; scenario 1 passes;
  the document tables agree; the citation check prints `ok` for every case;
  consumer confirmations are linked, or the waiver is recorded. Conformance
  check:
  - Every consumer and requirement pair has a case in the initial profile or a
    cited waiver.
  - Nothing was copied verbatim from a consumer repository.
  - No case needed discarded provenance or invented state; otherwise the
    architecture tolerance was raised.
  - `INV-8` witnesses are present in the bytes.

  Recovery: data and documentation only; revert and re-run `make test`.
  Remaining gaps: boundary decision and gate. Compatibility decision: none.
- `EP-M4`: the decision package is reviewable and the gate can fail.
  Requirements and gaps: `REQ-BOUNDARY`, `REQ-NO-AUTHORITY`, `GAP-NO-GATE`,
  `GAP-ADR-PROPOSED`, `GAP-COMPILER-EVIDENCE`. Acceptance evidence:
  `EV-M4-gate`. `make check-boundary` passes and its log shows both rejecting
  controls and both accepting runs; `make all`, `make markdownlint`, and
  `make nixie` pass; the ADR is `Proposed` with the new sections. Conformance
  check:
  - The ADR lists reuse candidates, exclusions, and the three-part
    serialized-boundary recommendation, each with a baseline and state.
  - The ban list in `deny.toml` equals the list in the ADR.
  - No gap or open question was marked closed.
  - The ADR status was not changed.

  Recovery: revert the milestone commits; the CI step goes with them. Remaining
  gaps: acceptance. Compatibility decision: none.
- `EP-M5`: acceptance is recorded and the roadmap reflects it.
  Requirements and gaps: `REQ-BOUNDARY`. Acceptance evidence: `EV-M5-accepted`.
  A link to the maintainer's comment; the ADR reads `Accepted` with date and
  summary; both roadmap tasks are ticked; all gates pass. Conformance check:
  - The acceptance is the maintainer's own statement.
  - Required changes from the maintainer are incorporated.
  - Upstream documents and trace links are reconciled.

  Recovery: if acceptance is withdrawn, revert the status commit only.
  Remaining gaps: none within step 1.1. Compatibility decision: none.

## Concrete steps

All commands run from the repository root. Use `set -o pipefail` in any shell
that pipes a gate through `tee`.

Host-only citation check (`EP-M1`, and again before `EP-M3` closes). It needs
network access and GitHub credentials, so it is not a repository gate. For each
register row and case citation, with its values substituted:

```sh
check() { # owner/repo commit path first-line last-line
  /usr/bin/gh api "repos/$1/commits/$2" --jq .sha | grep -qx "$2" &&
    /usr/bin/gh api -H "Accept: application/vnd.github.raw" \
      "repos/$1/contents/$3?ref=$2" | sed -n "$4,$5p" | grep -q . &&
    echo "ok $1 $3#L$4-L$5" || echo "STALE $1 $3#L$4-L$5"
}
```

Expected: one `ok` line per citation. A `STALE` line means the row must be
corrected before the milestone closes. Reading the printed lines against the
case's claim remains a human check.

Refresh commands for the register (`EP-M1`):

```sh
/usr/bin/gh api repos/leynos/netsuke/commits/HEAD --jq .sha
/usr/bin/gh api repos/leynos/vtcode/commits/HEAD --jq .sha
/usr/bin/gh pr view 372 -R leynos/vtcode \
  --json state,isDraft,headRefOid,mergedAt
/usr/bin/gh issue view 1104 -R leynos/netsuke --json state,updatedAt,body
```

Focused commands for `EP-M2` and `EP-M3`. Running through `make test` keeps the
repository's compiler flags and warning policy:

```plaintext
Red:   make test TEST_FLAGS='--all-features --test corpus_contract'
       -> fault-table rows fail: expected a fault, validation returned Ok
Green: the same command -> all tests pass; record the count below
Snap:  cargo insta test --test corpus_contract --check --unreferenced=reject
       -> no pending or unreferenced snapshots (needs cargo-insta on the host;
          if absent, INSTA_UPDATE=no under make test gives the same check)
```

Focused command for `EP-M4`:

```plaintext
Red:   make check-boundary -> fails: control "direct" was accepted
Green: make check-boundary -> kumadori ok; dev-only ok; direct and transitive
       rejected with error[banned] naming regorus
```

Gate sequence at every milestone boundary, run once each, in order. Delegate it
to the `scrutineer` subagent where available and read its logs instead of
re-running a gate:

```sh
set -o pipefail
P=$(get-project); BR=$(git branch --show-current)
make fmt
git status --short            # stage new files by explicit path, then:
make all 2>&1 | tee "/tmp/all-$P-$BR.out"
make audit 2>&1 | tee "/tmp/audit-$P-$BR.out"            # from EP-M2
make markdownlint 2>&1 | tee "/tmp/markdownlint-$P-$BR.out"
make nixie 2>&1 | tee "/tmp/nixie-$P-$BR.out"
```

`make all` includes `check-boundary` from `EP-M4`. Never stage with a blanket
`git add -A`: it would pick up pending snapshots and scratch files. Rust builds
queue for a shared compile slot on this host; a waiting build is not a failure.

Push after each commit over SSH, following the clean-environment procedure in
the host's agent instructions (remove every `GIT_CONFIG_*` variable, then set
`GIT_SSH_COMMAND=/usr/bin/ssh`), and confirm the remote head equals
`git rev-parse HEAD`:

```sh
B=$(git branch --show-current)
/usr/bin/git push git@github.com:leynos/kumadori.git "HEAD:refs/heads/$B"
/usr/bin/git ls-remote git@github.com:leynos/kumadori.git "refs/heads/$B"
```

## Validation and acceptance

Acceptance is behaviour a reviewer can observe:

- Removing the `behaviour_owner` from any case in `tests/corpus/manifest.toml`
  and running `make test` fails with a missing-owner fault naming the case.
- Changing a `draft-stack` case to `implemented` fails with a state-mismatch
  fault.
- Deleting the only initial-profile Netsuke case for a requirement fails with
  an uncovered-requirement fault naming `netsuke` and the requirement.
- Editing one cell of a marked table in `docs/consumer-baselines.md` fails the
  document-agreement test with a cell-level diff.
- Adding `regorus` as a normal dependency fails `make check-boundary`.
- The ADR shows a reuse inventory, a ban list, and a serialized-boundary
  section, and its status changes only in `EP-M5`.

Quality criteria:

- Tests: `make all` passes; each new test failed against the stub before its
  implementation; the placeholder test is gone.
- Verification: `INV-1` to `INV-9` and `L-1` to `L-3` are discharged as
  planned, each with its negative control recorded in `Artefacts and notes`.
- Lint and format: `make check-fmt`, `make lint`, `make markdownlint`, and
  `make nixie` pass with no suppression added.
- Performance: none claimed. The corpus tests must finish inside the
  180-second per-test limit in `.config/nextest.toml`; if they do not, reduce
  the property case count before adding an override.
- Security: no secret, credential, or real path appears in corpus inputs or
  snapshots; the canary is a benign, obviously synthetic value.

Proof and host-only checks are separate from repository gates. There is no
proof check in this step. The host-only checks are the citation check and
consumer confirmation of the cases.

## Owner decisions

The maintainer alone must decide or do the following.

1. Approve this plan. Action: reply with explicit approval or requested
   changes. Result: status becomes `APPROVED` and `EP-M1` may start.
2. Confirm `D7`. Action: state whether `Cargo.lock` is to be tracked. Result:
   `EP-M2` tracks it, or leaves it untracked and records the reproducibility
   limit.
3. Confirm `D6`. Action: state that an explicit pull-request comment naming
   the ADR constitutes its acceptance. Result: `EP-M5` has a defined trigger.
4. Decide the serialized-boundary question (`D8`, Q4, GAP6). Action: accept,
   amend, or reject the three-part recommendation in the pull request. Result:
   the ADR records the decision.
5. Name the consumer reviewers who confirm the Netsuke and Diapason cases, or
   waive that confirmation in writing. Result: task 1.1.1 can be ticked.
6. Note the compiler evidence. No decision is requested in this step; it is
   an input to task 1.2.1.
7. Rule on any request to copy consumer material verbatim. Result: a licence
   decision recorded before any copy.
8. Decide whether this plan's pull request is merged before implementation or
   carries the implementation. The plan assumes the latter.

## Out of scope

- Selecting, adding, or qualifying a parser, its features, or a compiler
  range (task 1.2.1).
- Source stages, coordinate mapping, or any library code (task 1.2.2).
- Building either consumer against Kumadori, and confirming the dependency
  boundary against those builds (task 1.2.3).
- Syntax evidence, semantic analysis, transformation kernels, evidence
  envelopes, redaction, budgets, or cancellation (phases 2 to 4).
- Any change in Netsuke or `leynos/vtcode`, and any adoption claim.
- A public or persisted serialized format.
- Kani or Verus tooling, pins, or targets.
- Removing `greet()`.

## Idempotence and recovery

Every step is re-runnable. The refresh and citation commands are read-only.
`make fmt` is idempotent. Snapshot updates use `cargo insta review`, never a
blanket accept. Each milestone is one or more commits that can be reverted as a
unit without affecting an earlier plateau. Negative controls are committed
fixtures or test parameters, so no temporary defect is ever applied to the
working tree. `scripts/check-boundary.sh` leaves only ignored lockfiles behind.
If a gate fails midway, fix the cause and re-run that gate, then the remainder
in order.

## Artefacts and notes

`EP-M0` planning probe, 2026-12-24, `cargo-deny` 0.22.1, scratch packages in
`/tmp`, configuration `[graph] exclude-dev = true` with `regorus` banned:

```plaintext
direct      error[banned]: crate 'regorus = 0.1.0' is explicitly banned
            bans FAILED   exit=2
transitive  error[banned]: crate 'regorus = 0.1.0' is explicitly banned
            bans FAILED   exit=2
dev-only    bans ok       exit=0
kumadori    bans ok       exit=0   (run with --offline)
```

Implementation transcripts (red, green, ablation, controls) are to be added
here by milestone.

## Interfaces and dependencies

No library interface is added. The following are private to the
`corpus_contract` integration test target.

```rust
// tests/corpus_contract/model.rs
pub(crate) enum Requirement { R1, R2, R3, R4, R5, R6, R7 }
pub(crate) enum Consumer { Netsuke, Diapason }
pub(crate) enum Dialect { Posix, Bash, PowerShell, StructuredInvocation }
pub(crate) enum BaselineKind { DefaultBranch, OpenPullRequest, Tracker }
pub(crate) enum CitationClass { Code, Document, Tracker }
pub(crate) enum EvidenceState { Implemented, Proposed, DraftStack }
pub(crate) enum Relation { Mirrors, DivergesFromCitedContract, ConsumerOwnedSurface }
pub(crate) struct Manifest { /* register, cases, waivers */ }

// tests/corpus_contract/load.rs
pub(crate) fn load_manifest(dir: &cap_std::fs_utf8::Dir) -> Result<Manifest, LoadError>;

// tests/corpus_contract/validate.rs
pub(crate) fn validate(manifest: &Manifest, inputs: &InputListing, checks: Checks)
    -> Result<(), Vec<Fault>>;

// tests/corpus_contract/render.rs
pub(crate) fn render_register(manifest: &Manifest) -> Vec<Vec<String>>;
pub(crate) fn render_matrix(manifest: &Manifest) -> Vec<Vec<String>>;
pub(crate) fn render_faults(faults: &[Fault]) -> String;
```

`Checks` selects which invariants run and exists for the ablation table; the
committed corpus always runs all of them. `LoadError` and `Fault` are
`thiserror` enumerations with one variant per fault class. `Fault` carries the
case identifier and never input bytes; `LoadError` carries a location and a
category and never source text.

Authorized development dependencies, all with caret requirements. The versions
shown are those Netsuke uses at its pinned commit and are starting points: the
implementer adds each with `cargo add --dev <crate>`, which writes an explicit
caret requirement for the current compatible release, and records the resolved
versions in `Decision log`.

| Crate                                | Starting requirement | Why it is needed here                                     |
| ------------------------------------ | -------------------- | --------------------------------------------------------- |
| `rstest`                             | `0.26.1`             | Fixtures and fault tables.                                |
| `rstest-bdd`, `rstest-bdd-macros`    | `0.6.0`              | The behaviour scenarios above.                            |
| `googletest`                         | `0.14.3`             | Matcher assertions on fault lists.                        |
| `pretty_assertions`                  | `1.4.1`              | Cell-level diff for the document-agreement test.          |
| `proptest`                           | `1.11.0`             | The mutation and permutation properties.                  |
| `insta`                              | as resolved          | Report snapshots.                                         |
| `serde` (with `derive`), `toml`      | as resolved          | Strict manifest loading; no handwritten parser.           |
| `thiserror`                          | as resolved          | Typed load and validation faults.                         |
| `cap-std` (with `fs_utf8`), `camino` | as resolved          | Capability-oriented file access, as `AGENTS.md` requires. |

_Table 7: Authorized development dependencies and their justification._

No normal dependency is authorized. `cargo-deny` is a build tool, not a crate
dependency.

Reuse policy: `tests/corpus/` is the single home of consumer cases. Later tasks
add cases there and do not keep parallel fixture sets. The validator is owned
by the `corpus_contract` target; another target that needs it triggers
promotion under the abstraction policy, recorded in `docs/developers-guide.md`.

## Revision note

- 2026-12-24: Initial draft from reconnaissance of the scaffold, both consumer
  baselines, and the draft prototype.
- 2026-12-24: Revised after a three-lens expert review. Verification: the
  mutation lemma now requires exact predicted fault sets per mutation class;
  the dependency gate asserts the ban diagnostic and gains transitive and
  development-only controls, confirmed by a planning probe; register
  well-formedness, order independence, and byte-checked witnesses were added;
  the redaction control targets parse errors. Consumer boundary: the
  serialized-boundary recommendation became three parts so that a host can
  validate worker payloads; cases gained a dialect, a factual relation in place
  of a judgement, explicit citation classes, and two owners; the case inventory
  and reuse classification were re-labelled against the pinned sources.
  Delivery: a delivery protocol, an acceptance mechanism GitHub can record,
  spelling and line-ending protection for the corpus, corrected budgets and
  counting commands, and a single-pass gate sequence. Milestone order is
  unchanged; the scope of `EP-M2` and `EP-M4` grew within the stated budgets.
