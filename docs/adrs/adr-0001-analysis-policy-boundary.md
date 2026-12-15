# Architectural decision record (ADR) 0001: Separate analysis from policy

## Status

Proposed.

## Date

2026-12-14.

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
This record proposes one architectural boundary; it accepts neither a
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

## Decision outcome / proposed direction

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

## Outstanding decisions

- The qualified parser release, feature set, compiler baseline, and initial
  dialect profiles.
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
