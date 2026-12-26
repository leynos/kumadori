# Architectural decision record (ADR) 0001: Separate analysis from policy

## Status

Accepted 2026-12-26. The library owns reusable source-preserving shell analysis
and qualified pure editing; Netsuke and Diapason keep their admission,
authorization, execution, and transport decisions. The core requires neither
Regorus, the excluded consumer packages, nor Ninja, and returns no authority.
The reuse inventory, the three-part serialized-boundary answer of 2026-12-24,
and the enforced ban list below record the boundary.

## Date

2026-12-26.

## Context and problem statement

Kumadori needs a shared shell-analysis boundary that serves both a build
compiler and an agent runtime. Netsuke needs syntax and source provenance to
admit recipe insertions and verify the transformations it owns. Its proposed
Request for Comments (RFC) 0036 treats parser qualification, encoding, source
replacement, interpreter binding, and transport as distinct contracts.[^1]
Diapason needs bounded evidence about possible effects before its policy and
runtime decide whether and how an operation may execute.[^2]

The consumers therefore share a need for trustworthy evidence, but they own
different decisions. Netsuke owns recipe admission and emission. Diapason owns
authorization, approval, and dispatch. Moving either decision into Kumadori
would couple the library to one application and create a competing authority
inside the other.

The Diapason prototype reinforces this boundary. Its syntax graph records
command nesting and source adjacency while leaving every node opaque. Adjacency
does not establish control flow, and the probe has no dispatch authority.[^3]
Extraction must preserve these limits rather than describe a working syntax
prototype as a complete semantic analyser.

The [terms of reference](../terms-of-reference.md) define the product boundary.
The [technical design](../kumadori-design.md) specifies the proposed contracts,
and the [roadmap](../roadmap.md) sequences their qualification and adoption.
This record establishes one architectural boundary; it decides neither a
dependency version nor a production compatibility claim.

## Decision drivers

- Both consumers need source locations, explicit coverage, dependencies, and
  uncertainty without importing the other application's runtime.
- Analysis must not execute a proposed program to discover its meaning.
- Missing evidence must remain distinguishable from a successful empty result.
- Consumer adapters must retain one owner for each admission or authority
  decision.
- Parser reuse must transfer grammar maintenance without hiding dialect,
  coordinate, or resource limitations.

## Options considered

| Option                                         | Shared responsibility                                                | Consequence                                                                                        |
| ---------------------------------------------- | -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Separate consumer implementations              | No common analysis contract                                          | Each consumer maintains its own parser adapters and coverage rules.                                |
| Extract the complete Diapason policy stack     | Analysis, policy evaluation, approval, and execution                 | Netsuke acquires unrelated authority machinery, and ownership becomes ambiguous.                   |
| Shared evidence library with consumer adapters | Parsing, source provenance, bounded analysis, and validated evidence | Both consumers reuse semantics while retaining their own decisions.                                |
| Observe an instrumented shell execution        | Concrete execution observations                                      | Execution and analysis become entangled; observed behaviour cannot establish all possible effects. |

_Table 1: Ownership consequences of the candidate extraction boundaries._

## Decision outcome

Build a reusable evidence library with application-owned adapters. Kumadori
owns the source representation, parser adapter, context classification, checked
pure source-span editing, graph contract, supported abstract semantics,
dependency reporting, and validation of its results. Its analysis receives
explicit inputs and bounded observations. It cannot launch the analysed
program, write host files, access the network, or obtain ambient state
implicitly.

Consumers supply execution context and authorized snapshots. They own snapshot
collection, worker isolation, hard resource limits, scheduling, persistence,
and the interpretation of incomplete results. Internal analysis budgets remain
part of the library contract; a consumer that requires enforceable process or
memory limits must provide the corresponding supervisor.

Netsuke retains the placeholder-neutralization adapter and its injective
provenance responsibility, insertion-admission policy, encoding selection, path
binding, complete-source composition, interpreter resolution, and Ninja and
Windows transport. Kumadori supplies the syntax, provenance, and checked pure
editing mechanisms those decisions consume. Qualified contextual encoders may
join the shared kernels only with explicit context and value-domain evidence;
their output cannot serve as a universal safe string. Diapason retains policy
evaluation, authority, approvals, confinement, reservations, and dispatch.
Kumadori returns no permission, executable capability, or one-use authorization
token.

An unsupported construct may produce a valid incomplete report with explicit
reasons. A malformed graph or failed analysis produces a typed failure. Neither
case may silently become complete evidence. Netsuke can reject an insertion
whose required provenance is unavailable; Diapason can retain an opaque effect
for its own review policy. The library must expose that distinction without
choosing either application's outcome.

Qualify `brush-parser` as the first POSIX and Bash candidate behind an internal
adapter. Qualification must establish the selected dialects, complete input
consumption, source-coordinate conversion, provenance through normalization,
resource behaviour, and compiler compatibility on both consumer corpora.
Published parser tests and the Diapason prototype justify this experiment; they
do not establish Kumadori conformance.[^1][^3] Keep parser-specific types out
of the public application programming interface (API).

Do not emulate abstract analysis by running Brush with process launch disabled.
The Diapason design records that redirection preparation, builtins, and
functions require a wider effect boundary than that hook provides.[^2]
Additional parser backends or deeper semantic reuse require their own evidence.

## Reuse inventory

A reuse candidate is a design or contract to reimplement and qualify, not code
to copy. Each row names the baseline from the register in
[consumer baselines](../consumer-baselines.md) that the classification was
checked against and the evidence state that baseline's kind and citation class
derive: a `default-branch` code citation is `implemented`, a `default-branch`
document citation or a `tracker` citation is `proposed`, and an
`open-pull-request` code citation is `draft-stack`.

| Group                | Item                                                                                                                                                                                                                | Baseline             | Evidence state | Reason and disposition                                                                                                                                                                                                                 |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------- | -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Reuse candidates     | Prototype syntax graph ideas: deterministic identifiers, byte spans, structural edge kinds, depth and node caps; structural graph validation (`graph.rs` identifier, parent, edge, and span checks, lines 164–198). | `diapason-prototype` | `draft-stack`  | Parser-facing and free of authority. Reimplement and qualify; the prototype graph binds to `brush-parser` types, so the ideas transfer, not the code.                                                                                  |
| Reuse candidates     | Netsuke RFC 0036 contracts: analysis source and occurrence map (lines 163–203), ordered replacement (lines 350–372).                                                                                                | `netsuke-main`       | `proposed`     | Contract-level. Reimplement and qualify; transfer is gated by Netsuke's SP-07, SP-08, and proof-policy prerequisites (`netsuke-tracker-1104`, `proposed`).                                                                             |
| Exclusions           | Regorus and all policy evaluation; `units.rs` grant validation; precedence and reduction; generation barrier; policy-unit manifest; replacement and catalogue.                                                      | `diapason-prototype` | `draft-stack`  | Authority and policy are owned by Diapason (design lines 119–126, `diapason-main`, `proposed`). The library returns no grant, denial, or token.                                                                                        |
| Exclusions           | `source`, `discovery`, and `worktree` adapters; worker, supervisor, and sealed handoff; `rustix` use.                                                                                                               | `diapason-prototype` | `draft-stack`  | Host capture, operating-system access, and transport are owned by Diapason. Excluded from the library.                                                                                                                                 |
| Exclusions           | Legacy matcher verdict tables (`legacy.rs` lines 66–72).                                                                                                                                                            | `diapason-prototype` | `draft-stack`  | They carry allow, prompt, and forbid outcomes. Excluded.                                                                                                                                                                               |
| Exclusions           | Brush's execution engine (`brush-core`, `brush-shell`).                                                                                                                                                             | `diapason-main`      | `proposed`     | Diapason's design (lines 242–248) reuses `brush-core` logic only after separating pure value semantics from host effects; execution is consumer-owned. Excluded.                                                                       |
| Exclusions           | Ninja generation; MiniJinja evaluation; Netsuke's `eval` re-quoting and `shlex` word splitting.                                                                                                                     | `netsuke-main`       | `implemented`  | Consumer-owned composition; a word splitter is not a grammar. Excluded from the library.                                                                                                                                               |
| Needs evidence first | Strict JSON parsing (duplicate-key rejection, `strict_json.rs` lines 1–9).                                                                                                                                          | `diapason-prototype` | `draft-stack`  | Unread at planning time and part of the policy unit format Diapason owns; not a library input. Revisit only with a concrete shared-input contract.                                                                                     |
| Needs evidence first | Lexical-split facts from the legacy matchers as corpus cases.                                                                                                                                                       | `diapason-prototype` | `draft-stack`  | The verdict tables are excluded; the lexical facts may seed corpus cases only on Diapason's review.                                                                                                                                    |
| Needs evidence first | Contextual encoders.                                                                                                                                                                                                | `netsuke-main`       | `implemented`  | Qualified contextual encoders may join the shared kernels only with explicit context and value-domain evidence, gated by Netsuke's SP-07, SP-08, and proof-policy prerequisites; their output cannot serve as a universal safe string. |

_Table 2: Reuse inventory, each row with the baseline and evidence state it was
checked against._

## Serialized boundary

On 2026-12-24 the maintainer accepted a three-part answer to the
serialized-boundary question (Q4):

1. No public or persisted serialized format is committed; Q4 and GAP6 stay open
   on the format itself.
2. The core's contract must include a whole-result validation entry that
   accepts untrusted, already-decoded parts, so a host that runs analysis in a
   worker can re-establish validated evidence on its own side.
3. The codec, sealing, and transport across that worker boundary remain the
   host's.

Part 1 would be reopened only by a concrete Diapason worker-adapter requirement
or an existing persisted-record obligation. Diapason's design runs analysis in
restricted workers and treats a worker payload as untrusted (design lines
250–258 and 447–449, `diapason-main`, `proposed`), which is why part 2 exists;
its worker supervision and sealed handoff remain excluded here. The answer
above was the maintainer's decision on 2026-12-24 and is part of the boundary
accepted on 2026-12-26.

## Dependency exclusions

The library's normal dependency closure must not name any package in the list
below. `deny.toml` records the same list, and `make check-boundary` enforces it
with `cargo deny --offline check bans` against the repository and the controls
in `tests/boundary-controls/`. Development dependencies are excluded from the
ban check, and every feature is enabled for it, so an optional dependency
behind a non-default feature is checked too.

<!-- boundary-deny-list: start -->

- `regorus`
- `brush-core`
- `brush-shell`
- `brush-interactive`
- `netsuke`
- `diapason-core`
- `diapason-policy`
- `vtcode-core`

<!-- boundary-deny-list: end -->

A name-based ban expresses only that no package with a listed name appears in
the normal dependency closure. It cannot express whether a dependency under
another name or a fork performs equivalent authority-bearing work, whether a
permitted crate's authority-bearing feature is the one used, whether the
library launches a process, writes a host file, or reaches the network, or
whether library code itself acquires an authority decision; those rest on
capability tests and review. The list is a seed: roadmap task 1.2.3 confirms
the boundary against real consumer builds.

## Consequences

The shared contract can support a small useful syntax slice before richer
semantics exist. Each result must state its actual coverage; source adjacency,
control flow, reachability, and effect completeness remain distinct concepts.
Consumers can adopt slices independently while retaining their existing
production boundary until the relevant evidence supports replacement.

The extraction adds adapter work and leaves some consumer logic deliberately
separate. It avoids making Regorus, approval storage, a build graph, or a shell
runtime mandatory dependencies of the analysis library. Existing consumer
behaviour still needs regression evidence when adapters replace old code.

During pre-1.0 development, revise the unpublished or experimental API directly
when qualification exposes a better contract. Update the two consumer adapters
and document the change. Do not add compatibility aliases or shims for obsolete
pre-1.0 API shapes. This rule does not waive either consumer's existing user
behaviour or migration obligations.

## Acceptance evidence

- Both consumer adapters exercise the same library contract without depending
  on the other application or a shared authorization engine.
- A supported input yields validated source and coverage evidence; missing
  provenance, unsupported syntax, exhausted bounds, and malformed results have
  distinguishable outcomes.
- Instrumented capability tests show that analysis performs no process launch,
  host write, or network operation.
- Source-coordinate and normalization fixtures establish the mappings used by
  each adapter, including multibyte text and absent parser locations.
- Consumer comparison tests retain existing regression evidence and account
  for differences before switching the relevant production boundary.

The roadmap owns the implementation tasks and their gates. These criteria
describe evidence required to accept the boundary, not results already obtained.

## Known risks and limitations

A common graph can conceal incompatible assumptions if coverage and source
stages remain implicit. Consumer fixtures must expose those assumptions before
the API stabilizes. In particular, Netsuke's marker-neutralized analysis source
and Diapason's executable request are different input stages.[^1][^2]

Parser agreement and finite test corpora do not prove arbitrary shell
semantics. External command behaviour, operating-system dispatch, and mutable
filesystem state remain consumer and environment contracts. The library must
record uncertainty without claiming to contain those effects.

## Deferred decisions

Acceptance fixes the analysis and policy boundary. These questions belong to
later roadmap tasks; they are recorded here so the ADR does not claim answers
it defers.

- The qualified parser release, feature set, compiler baseline, and initial
  dialect profiles. Diapason builds on stable Rust 1.93.0 at its pin, and the
  maintainer has directed it to move to a nightly compiler, because an
  application needs no minimum supported Rust version (MSRV) unless it exposes
  a library surface. That move is a prerequisite of the Diapason harness in
  roadmap task 1.2.3. Kumadori's own `rust-version`, as a library, remains for
  roadmap task 1.2.1. Main later declared `rust-version = "1.89"` and a
  fresh-consumer check in `0a74410` (PR #25, after this branch's base); plan
  decision D49 records how the fresh-resolution check builds on that stable
  compiler. No compiler range is selected here.
- The smallest public evidence surface required by both adapters, including
  the treatment of missing source locations and incomplete state.
- The measured resource budgets and process-isolation contract appropriate to
  each consumer.

[^1]: [Netsuke RFC 0036 at `5ab9ea9c`](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/docs/rfcs/rfc-0036-shell-parsing-and-verified-transformations.md).
    Proposed contracts, particularly sections 3, 4, and 7; inspected 2026-12-14.

[^2]: [Diapason shell-policy design at `4a6c3d0a`](https://github.com/leynos/vtcode/blob/4a6c3d0a733ad801d7c624a6af9151d5dd93188c/docs/design/diapason-shell-policy-design.md).
    Draft target architecture, particularly sections 3, 4, 5, and 8; inspected
    2026-12-14. Historical `vtcode-*` names describe the proposed ownership.

[^3]: [Diapason feasibility-probe guide at `32a7ee70`](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/README.md).
    Open draft pull request 372, inspected 2026-12-14. The prototype's limits
    do not describe a production shell analyser.
