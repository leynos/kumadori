# Establish Kumadori's design foundations

## Status and scope

Status: Complete for document preparation and local validation. Date:
2026-12-15, after several review rounds on the branch. The containing pull
request records publication status.

The commissioning request authorizes a documentation branch and pull request
for terms of reference, a technical design, a Goals, Ideas, Steps, and Tasks
(GIST) roadmap, and a df12 README. It names Netsuke and Diapason as initial
consumers and the shell-policy implementation in `leynos/vtcode` as evidence.
This plan covers that documentation change. It does not implement the proposed
library, migrate either consumer, or accept the proposed architecture.

## Conformance basis

| Input                    | Inspected revision                         | Authority and use                                                                      |
| ------------------------ | ------------------------------------------ | -------------------------------------------------------------------------------------- |
| Kumadori                 | `ce3f47ea3913fc97dc8be3169d95657551db1e20` | Repository instructions, tooling, licence, and scaffold baseline.                      |
| Documentation skills     | `2aa55237cdb7c81b1056a15dffff36260d9a28bd` | Terms of reference, design, roadmap, README, copy, and PR conventions.                 |
| Netsuke                  | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | Current recipe paths, RFC 0036, structured-command contracts, and migration ownership. |
| Diapason / VT Code       | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | Current application and proposed shell-policy architecture.                            |
| VT Code policy prototype | `32a7ee70e764c5b6ef6338644ea320af995ff565` | Open draft stack at PR #372; implementation lessons, not merged capability.            |

_Table 1: Documentation conformance basis._

The source register in [the design](../kumadori-design.md) supplies immutable
links and evidence limits. The installed skill catalogue contains no
`execplans` skill or execution template. This bounded record follows
[AGENTS.md](../../AGENTS.md) and the inspected documentation skills' handoff
requirements; it does not claim conformance to an uninspected template.

## Intake and outline

Kumadori contains a generated Rust library with a greeting stub. Its initial
documentation explains the template tooling. No product terms of reference,
design, roadmap, or decision record exists at the inspected base.

The outline separates four responsibilities:

1. Terms of reference: consumer jobs, shared problem, scope, outcomes,
   constraints, evidence, and open questions.
2. Technical design: source and graph contracts, conservative interpretation,
   observation boundaries, transformation kernels, consumer adapters,
   verification obligations, and adoption gaps.
3. Roadmap: hypotheses and review-sized tasks with dependencies and observable
   success criteria; no completed implementation claims or calendar promises.
4. README: purpose, honest scaffold status, runnable documentation quick start,
   planned capability, and links to the governing documents.

Supporting edits add a proposed analysis/policy boundary ADR and update the
documentation index and layout. No source code, dependencies, workflows, or
consumer repositories need to change.

## Decision log

- Preserve Netsuke RFC 0036 programme ownership in tracker #1104. Describe
  Kumadori as a possible shared implementation supplier to that programme.
- Treat Diapason's merged design and the open prototype stack as separate
  evidence states. Source adjacency does not establish control flow.
- Propose a pure analysis boundary. Keep policy evaluation, approvals,
  executable acquisition, worker supervision, and execution in consumers.
- Present the commissioned document set for review in one draft PR. Mark
  unresolved design choices explicitly; do not represent the draft as accepted
  architecture or invent a completed implementation approval.
- Keep the source vocabulary in the terms of reference for the first draft.
  The review round below promoted it to a separate context document once the
  glossary became large enough to govern the other documents.

## Work sequence

- [x] Inspect repository guidance and current documentation skills.
- [x] Inspect both consumers and the VT Code shell-policy prototype.
- [x] Draft and reconcile the four requested documents and proposed ADR.
- [x] Update navigation and inspect the complete documentation diff.
- [x] Run the available documentation checks and attempt required Make gates.
- [x] Prepare the branch and draft pull request description for publication.
- [x] Import the pinned style guide, add the context document, and re-run the
      gates on review.

## Verification plan

The material risks are false capability claims, incorrect consumer boundaries,
stale source references, broken navigation, and a roadmap that cannot discharge
its design obligations. Review these directly. No runtime behaviour changes, so
new product tests would not verify this change.

Acceptance requires all four requested documents, consistent requirement and
verification IDs, resolvable relative links and anchors, ordered footnotes,
captioned tables, unchecked implementation tasks, and a README that does not
invent a shell-analysis API. Check roadmap dependencies for missing IDs and
cycles. Re-read the two consumer integration contracts against their pinned
sources. Record validation limitations separately from passes.

Run `make fmt`, `make check-fmt`, `make markdownlint`, `make nixie`,
`make lint`, `make test`, `make test-ui`, and `make test-workflow-contracts` as
required by repository guidance. If the environment lacks the pinned toolchain
or a gate's dependencies, retain the failure, run applicable standalone
Markdown checks, and report the missing gate in the PR. Do not alter the
toolchain or suppress checks to claim a pass. Run `git diff --check` and
inspect the entire branch diff before publishing.

## Validation results

Validation used the final document set and the inspected base revision.

| Check                                    | Result and scope                                                                                                                                           |
| ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mdtablefix` 0.6.1                       | Passed the repository's Markdown check options across the tracked and new documents.                                                                       |
| `make markdownlint`                      | Passed: 18 files, no issues; the target's Oxford spelling gate also passed.                                                                                |
| `make nixie` with the `merman` renderer  | Passed. The official `mmdc` attempt could not launch the unavailable Chromium executable; the documented headless renderer validated the existing diagram. |
| `make test-workflow-contracts`           | Passed with the Makefile's pinned shared checker.                                                                                                          |
| Relative links, anchors, and footnotes   | Passed for 10 changed documents and 126 relative links/anchors.                                                                                            |
| Roadmap structure                        | Passed: 37 unique, unchecked task IDs; dependencies resolve without cycles; tasks have design citations and success criteria.                              |
| README commands                          | `make help` and the source-reading example ran successfully in the checkout.                                                                               |
| `git diff --check`                       | Passed.                                                                                                                                                    |
| `make fmt`, `make check-fmt`             | Blocked by missing `rustup`; standalone Markdown formatting passed.                                                                                        |
| `make lint`, `make test`, `make test-ui` | Blocked by missing `rustup`, `clang`, and `mold`; no Rust pass is claimed.                                                                                 |

_Table 2: Actual documentation validation and environment limitations._

Markdown and spelling ran in an isolated staged copy because the spelling gate
regenerates its configuration. A later commit on this branch, `cea2942`, adds
that generated `typos.toml` as tracked output, as the user's guide requires. No
source code, dependency, or workflow changed.

Consumer-focused reviews tightened the marker-neutralized source contract,
heredoc restrictions, Netsuke's SP-07/SP-08 production gate, early evidence
validation, negative observations, branch-state joins, and cache reuse limits.
The reviews supplied corrections; they did not approve the proposed product
architecture or claim its implementation complete.

### Review round: style guide and context document

A later review on the same branch imported the df12 documentation style guide at
`agent-helper-scripts` revision `826ba3803b1d750d5c26d410ed254996fb9d9f16` and
added a context document. The changes were:

- Replace `docs/documentation-style-guide.md` with the pinned upstream
  revision, which supersedes the earlier local copy.
- Add [context and vocabulary](../context.md) as the authoritative glossary,
  and link it from the terms of reference, design, developer's guide,
  documentation index, and repository layout.
- Rename the boundary ADR to the guide's convention,
  `docs/adrs/adr-0001-analysis-policy-boundary.md`, and update every inbound
  link.
- Bring project-authored headings into sentence case, caption the remaining
  table, replace en dashes in prose, and remove second-person address from the
  Polonius policy.

Review-round findings and their commits:

- Semantic cache identity binds the analyser implementation revision, and V6
  lists it among the invalidating changes (`67c7bfc`).
- The repository layout names the ADR path as `docs/adrs/adr-*.md` (`67c7bfc`).
- The user's guide scopes bulk staging to a fresh render and stages new
  Markdown, YAML, and shell files by path in an existing checkout (`9288052`).
- The section 7.1 envelope field names match the section 7.3 cache terms
  (`a38b423`).
- "RFC" and "API" expand on first use (`dbf0feb`).
- `typos.toml` is committed as tracked generated output (`cea2942`).

Re-run of the gates on this round:

| Check                                    | Result and scope                                              |
| ---------------------------------------- | ------------------------------------------------------------- |
| `make check-fmt`                         | Passed: 19 files, `cargo fmt --check` and `mdtablefix` clean. |
| `make markdownlint` (including spelling) | Passed: 19 files, no issues.                                  |
| `make typecheck`                         | Passed with the pinned nightly toolchain.                     |
| `make lint`                              | Passed: rustdoc, Clippy, and Whitaker report no findings.     |
| `make test`, `make test-ui`              | Passed: the suite and the UI lane report no failures.         |
| Relative links, anchors, and footnotes   | Passed: no broken relative link or in-document anchor.        |

_Table 3: Validation after the review rounds, on the branch head._

The earlier environment limitations no longer apply: `rustup`, `clang`, and
`mold` are present in this environment, so the Rust gates ran rather than being
reported as blocked.

A further review at `9288052` raised one inline finding and one developer
documentation warning, addressed in `67a0909`:

- The user's guide now stages new Markdown, YAML, and shell files by path,
  because `make spelling`, `make lint-yaml`, and `make lint-shell` enumerate
  their inputs with `git ls-files`; `make markdownlint` also runs
  `make spelling`, though its `markdownlint-cli2` half globs the tree.
- This record no longer claims the generated file stays out of the branch, and
  it lists the review-round findings with their commits.
- The developer's guide records that `typos.toml` is tracked generated output,
  that the spelling gate reads tracked files through `git ls-files`, and that a
  new Markdown file must be staged before the gate checks it.

Re-running `make check-fmt`, `make markdownlint` (with spelling), `make nixie`,
and `make test-workflow-contracts` passes on the corrected head.

## Handoff

The review package contains:

- [Terms of reference](../terms-of-reference.md).
- [Context and vocabulary](../context.md).
- [Technical design](../kumadori-design.md).
- [Roadmap](../roadmap.md).
- [ADR](../adrs/adr-0001-analysis-policy-boundary.md).

Merge accepts only the scope explicitly recorded by the maintainer.
Implementation plans must refresh consumer revisions, select a bounded roadmap
task, and discharge that task's named obligations before claiming completion.
