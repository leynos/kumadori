# Kumadori terms of reference

Status: Draft v0.1 for review. Date: 2026-12-14.

Audience: Kumadori maintainers and the engineers integrating Netsuke and
Diapason. Companion documents: [technical design](kumadori-design.md), the
[roadmap](roadmap.md), the [shared vocabulary](context.md), and the
[proposed boundary decision](adrs/adr-0001-analysis-policy-boundary.md).

The commissioning brief requests this document set, names Netsuke and Diapason
as the first consumers, and asks for lessons from the shell-policy work in
`leynos/vtcode`. It authorizes a documentation PR. The goals and boundaries
below remain proposals until review; neither this draft nor an existing
implementation supplies its own approval. The repository maintainer owns scope
decisions; each consumer's maintainers own adoption and execution policy in
that consumer.

`[KNOWN]` denotes evidence within the stated revision and scope, `[ASSUMED]`
denotes an inference that needs validation, and `[OPEN]` denotes an unresolved
question. Evidence status and approval status are separate.

## 1. Background and motivation

[KNOWN] Netsuke and Diapason both need to reason about shell programmes, but
they act on that reasoning differently. Netsuke lowers build recipes and must
preserve the meaning of generated commands. Diapason proposes inspecting
agent-requested commands before its host decides whether and how they may
execute. Their documents identify parsing, source provenance, conservative
analysis, and explicit uncertainty as shared needs.[^1][^2]

[KNOWN] Netsuke's Request for Comments (RFC) 0036 describes a parser and
verified-transformation programme. Its document still says `Proposed`, while
tracker #1104 records acceptance of the follow-up programme and separates that
from implementation completion. Kumadori must work with that programme's
contracts and ownership. It must not introduce a competing migration or release
authority.[^1][^3]

[KNOWN] Diapason's design resides in `leynos/vtcode`. The inspected default
branch contains its proposed architecture and existing policy paths. The open
draft implementation stack contains useful syntax-graph, validation, snapshot,
and supervision work; it does not yet establish a complete semantic shell
analyser.[^2][^4]

[ASSUMED] Sharing the analysis contracts and qualified kernels will reduce
duplicated reasoning and inconsistent treatment of shell constructs. That
benefit requires evidence from both integrations; creating another crate does
not demonstrate it.

## 2. Domain and vocabulary

Kumadori concerns semantic analysis of shell source and the evidence needed to
consume that analysis. The existing package declares a Rust library for Bash
syntax-tree analysis. At the inspected baseline, its only exported function is
a greeting stub.[^5]

The [shared vocabulary](context.md) is the authoritative glossary for this
document set. It fixes the terms for shell programme, syntax graph, semantic
graph, effect, provenance, analysis context, coverage, opacity, admission, and
observation, together with the newer source stage, evidence, and profile terms,
and the relationships between them. This document does not repeat that list;
where a term's meaning matters to a goal below, the glossary governs it.

## 3. Existing alternatives and the gap

The immediate alternative is to continue maintaining consumer-specific
scanners, parsers, provenance handling, and evidence representations. The
initial value lies in reusable, inspectable contracts and fewer independent
semantic implementations. Commercial uptake is not a completion measure for
this work.

| Existing asset                                       | Useful contribution                                                                  | Gap relevant to Kumadori                                                          |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| Netsuke's current traversals and shell lint scanner  | Existing recipe behaviour, regressions, and diagnostic use cases.                    | Several interpretations of shell structure need reconciliation under RFC 0036.    |
| Diapason's current parser and draft policy prototype | Consumer boundaries, syntax evidence, strict validation, and integration experience. | The prototype explicitly leaves expansion and effect semantics unresolved.        |
| Brush                                                | A Rust shell parser and an implementation of shell semantics that can inform reuse.  | Parser qualification and an effect-free analysis boundary still require evidence. |
| `mvdan/sh`                                           | An independently implemented shell parser suitable for comparison.                   | A second parser does not prove agreement with every supported interpreter.        |

_Table 2: Prior art and the problem it leaves open._[^1][^2][^4][^6][^7]

The technical design owns library selection. These assets establish that
Kumadori should first qualify and reuse existing work, rather than start by
writing a new shell grammar.

## 4. Users and stakeholders

| Stakeholder                       | Job and concern                                                                                             | Required evidence                                                                                       | Decision right                                                          |
| --------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Netsuke integrators               | Generate faithful recipes and actionable diagnostics without importing an interactive authorization system. | Source, placeholder, argument, composition, and transport preservation on the relevant recipe corpus.   | Netsuke's admission rules and migration acceptance.                     |
| Diapason integrators              | Explain possible command effects and uncertainty before the host authorizes an operation.                   | Context-bound evidence, complete uncertainty accounting, redacted output, and explicit failure results. | Diapason's policy, approval, confinement, and dispatch behaviour.       |
| Kumadori maintainers              | Evolve one auditable library that both consumers can use.                                                   | Reuse inventory, public contract tests, qualified dependency features, and bounded cost measurements.   | Library architecture and release scope, subject to maintainer review.   |
| Build authors and agent operators | Understand a rejection or uncertainty without needing parser internals.                                     | Diagnostics that identify the relevant source and explain the missing fact.                             | Their application's decisions; they do not configure Kumadori directly. |

_Table 3: Stakeholder concerns and authority._

General shell users seeking a replacement interactive shell, and applications
seeking a complete authorization platform, are outside the initial audience.

## 5. Jobs to be done

When a build recipe combines authored shell syntax with generated path values,
a Netsuke integrator needs to establish which substitutions preserve the
intended arguments and surrounding source, so build generation can either emit
a justified result or explain why it cannot.

When an agent proposes a command in a particular execution context, a Diapason
integrator needs to identify possible actions and the limits of that knowledge,
so the host can apply its own policy and explain review obligations.

When a shell construct exposes a limitation, a library maintainer needs one
reproducible contract and regression case, so the fix can benefit both
consumers without silently changing either consumer's authority.

Two scenarios test these jobs:

- A Netsuke recipe spans several source fragments. The final composed
  programme contains a placeholder in a context whose meaning differs from an
  ordinary argument. The expected outcome is an accountable disposition for
  that placeholder and a source location, not an apparently successful partial
  rewrite.
- A Diapason request references a value absent from the captured shell state.
  The expected outcome retains possible actions and identifies the missing
  fact. The host decides whether that uncertainty requires review or refusal;
  the library must not convert missing information into permission.

## 6. Proposed scope

### 6.1. Goals

| ID  | Proposed outcome                                                                                                                                           | Evidence basis                                                             |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| G1  | Both initial consumers use the same source and analysis contracts for their qualified common subset.                                                       | Commissioning brief and the shared responsibilities in both designs.       |
| G2  | Netsuke can account for every relevant source region and placeholder when diagnosing or transforming a recipe.                                             | RFC 0036's provenance, admission, encoding, and replacement requirements.  |
| G3  | Consumers can distinguish established facts, possible behaviour, unsupported constructs, and invalid analysis results before making decisions.             | Diapason's evidence model and the prototype's conservative graph contract. |
| G4  | Analysis has bounded resource use, launches no processes, writes no host state, uses no network, and consumes only caller-authorized bounded observations. | Both consumers' need to inspect source before acting on it.                |
| G5  | Adoption demonstrates useful reuse with documented costs and semantic limits, rather than only a new package boundary.                                     | The sharing hypothesis and consumer acceptance responsibilities.           |

_Table 4: Goals for design and review._[^1][^2][^4]

### 6.2. Non-goals

- A replacement shell or a general executor. Consumers retain their existing
  runtime and process-management responsibilities.
- Authorization policy, interactive approvals, Regorus evaluation, sandbox
  selection, or dispatch authority. Diapason owns those application concerns.
- Build scheduling, automatic discovery of a complete build dependency graph,
  MiniJinja evaluation, Ninja generation, or transport serialization. Netsuke
  owns those concerns.
- Complete prediction of arbitrary shell programmes or arbitrary external
  executables. Unsupported behaviour must remain visible.
- Treating every dialect as Bash. PowerShell and `cmd` routes need their own
  qualification before any shared admission claim applies to them.
- Maintaining obsolete source interfaces merely because the initial consumers
  are named. Pre-1.0, unreleased, private, and test-only interfaces can change
  together with their callers.

## 7. Success criteria

These are proposed acceptance boundaries, not measured achievements. The
technical design maps each one to verification obligations; the roadmap
sequences the work.

| ID  | Baseline                                                      | Proposed target and measurement                                                                                                                                                                         | Accountable acceptance                       |
| --- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| S1  | Kumadori has no shell-analysis implementation.                | Two consumer adapters demonstrate their own useful path using the same qualified contract, with no dependency on the other application.                                                                 | Library and respective consumer maintainers. |
| S2  | Netsuke has existing recipe regressions and an RFC programme. | Every placeholder in the agreed corpus has an explicit disposition; admitted edits preserve untouched source and the intended argument boundary.                                                        | Netsuke maintainers through RFC 0036 gates.  |
| S3  | The policy prototype supplies opaque syntax evidence.         | Every represented source region and action has accountable coverage within the agreed profile, with an explicit opaque remainder for unmodelled behaviour; missing state and exhaustion remain visible. | Diapason maintainers.                        |
| S4  | No Kumadori latency or memory measurements exist.             | Recorded source, node, depth, work, and output bounds, plus measured cost on both pinned corpora; thresholds require agreement under Q2.                                                                | Library and consumer maintainers.            |
| S5  | Duplicate logic exists in consumer-specific paths.            | The adoption record names reused and retired implementations, remaining duplicates, discrepancies, and operating cost.                                                                                  | Library and consumer maintainers.            |

_Table 5: Observable success measures and their evidence gaps._

Later outcome assessment should ask whether diagnostics help users resolve
problems, whether the shared contracts reduce maintenance work, and what the
experiments teach about shell analysis. A merged PR alone establishes none of
those outcomes.

## 8. Constraints, assumptions, and dependencies

### 8.1. Constraints

- **C1 – Consumer authority:** the commissioning brief names Netsuke and
  Diapason as initial consumers. Their different decisions must remain
  expressible; sharing analysis cannot impose one application's policy on the
  other.
- **C2 – Evidence fidelity:** a result must state its supported language,
  analysis scope, assumptions, and limitations. Parser acceptance does not
  establish execution safety or complete effects.[^1][^2]
- **C3 – Existing programmes:** Netsuke's RFC 0036 tracker owns its migration;
  the Diapason stack remains draft evidence at the inspected revision. This
  work neither delays a consumer release nor declares another repository's task
  complete.[^3][^4]
- **C4 – Repository baseline:** Kumadori is a Rust 2024 library under the ISC
  licence. Its development toolchain is pinned in `rust-toolchain.toml`. That
  pin does not establish a minimum supported consumer compiler.[^5]
- **C5 – Compatibility classification:** no new source-API preservation
  machinery applies to pre-1.0, unreleased, private, or test-only surfaces.
  Assess any deployed data or established external wire format separately.

### 8.2. Assumptions

| ID  | Assumption                                                                                   | Failure consequence and verification                                                                                    | Expiry trigger                                                   |
| --- | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| A1  | The consumers share enough analysis semantics to justify one library.                        | If their corpora need incompatible core meanings, narrow the shared boundary; compare both adapters before publication. | A new consumer profile or conflicting semantic requirement.      |
| A2  | An existing parser can supply the required source fidelity within the agreed budgets.        | If qualification fails, change the adapter or narrow coverage; do not conceal the gap behind tokenization.              | Parser version, feature, dialect, or coordinate-contract change. |
| A3  | Hosts can supply sufficiently explicit execution context for the effects they want to claim. | Missing facts remain unknown; reduce the claim or require stronger host capture.                                        | Snapshot, executable-resolution, or observation-contract change. |

_Table 6: Assumptions that the implementation must test._

### 8.3. Dependencies

| Provider and consumer                             | Required capability                                                                             | Exact condition and gated work                                                                                                                              |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Parser candidate to Kumadori                      | Qualified syntax and source positions for a declared dialect/profile.                           | Passing the recorded corpus and toolchain matrix gates reliance on that adapter, not drafting the design.                                                   |
| Netsuke RFC 0036 programme to the Netsuke adapter | Ratified placeholder, role, encoding, and composition contracts.                                | Agreement on the transferred authority and its evidence gates production replacement of that route.                                                         |
| Diapason host to the evidence adapter             | Context identity, observation provenance, and explicit handling of partial or invalid evidence. | A host integration that consumes these fields gates live adoption; the draft prototype alone is insufficient.                                               |
| Both consumers to release qualification           | Representative corpora and acceptance measurements.                                             | Independent success on each claimed integration gates claims about that integration. One consumer's gate need not block the other's earlier diagnostic use. |

_Table 7: Dependencies and the work they actually gate._

## 9. Open questions and handoff

| ID  | Question                                                                                                              | Resolution evidence                                                                                                                                                                                                                                                                                                                                                                                        | What it gates                                               |
| --- | --------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| Q1  | Which parser version, features, dialect profiles, and compiler range can both consumers use?                          | A pinned qualification matrix, licence review, and consumer builds.                                                                                                                                                                                                                                                                                                                                        | Parser selection and a published consumer compiler promise. |
| Q2  | What resource ceilings and latency targets suit each consumer?                                                        | Cold and warm corpus measurements with hardware, instrumentation, and contention recorded; maintainer agreement on thresholds.                                                                                                                                                                                                                                                                             | Performance claims and release defaults.                    |
| Q3  | Which context facts and command models justify the first semantic effect claims?                                      | A bounded model inventory with premises, negative cases, dependency capture, and consumer review.                                                                                                                                                                                                                                                                                                          | Complete semantic claims for that subset.                   |
| Q4  | Does evidence need a public serialized format or only an internal worker representation initially?                    | Maintainer answer of 2026-12-24, recorded in the still-Proposed [boundary ADR](adrs/adr-0001-analysis-policy-boundary.md): no public or persisted format is committed; the core validates untrusted already-decoded whole results; codec, sealing, and transport remain the host's. Still open on the format itself, reopened by a concrete consumer transport requirement or persisted-record obligation. | A versioned external format commitment.                     |
| Q5  | When should dialects beyond the initial qualified POSIX/Bash profiles, or broader shell semantics, enter the library? | A consumer requirement and independent semantic qualification for that extension.                                                                                                                                                                                                                                                                                                                          | Expansion beyond the initial supported subset.              |

_Table 8: Open questions; the repository and affected consumer maintainers
resolve them through review._

The draft is ready for architectural review and bounded qualification work.
Q1–Q4 prevent a claim that an implementation or release contract is already
settled. The [design](kumadori-design.md) maps G1–G5, C1–C5, S1–S5, and A1–A3
to requirements and gaps. The [roadmap](roadmap.md) records the proposed
sequence. A later execution plan must pin the accepted revision and refresh
evidence after a relevant rebase, upstream merge, or contract change.

If evidence falsifies an assumption, record the affected ID and proposed scope
change here, then reconcile the design, roadmap, and execution plan. Preserve
the historical claim and its revision rather than rewriting it as a past
success.

## References

Sources were inspected on 2026-12-14. Commit links identify the evidence used;
issue and PR states can change after that date.

[^1]: [Netsuke RFC 0036 at `5ab9ea9`](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/docs/rfcs/rfc-0036-shell-parsing-and-verified-transformations.md).
[^2]: [Diapason shell-policy design at `4a6c3d0`](https://github.com/leynos/vtcode/blob/4a6c3d0a733ad801d7c624a6af9151d5dd93188c/docs/design/diapason-shell-policy-design.md)
    and its [RFC](https://github.com/leynos/vtcode/blob/4a6c3d0a733ad801d7c624a6af9151d5dd93188c/docs/rfcs/rfc-0001-diapason-shell-policy.md).
[^3]: [Netsuke RFC 0036 programme, issue #1104](https://github.com/leynos/netsuke/issues/1104).
[^4]: [VT Code draft PR #372](https://github.com/leynos/vtcode/pull/372)
    and [prototype limits at `32a7ee7`](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/README.md).
[^5]: Kumadori's
      [manifest](https://github.com/leynos/kumadori/blob/ce3f47ea3913fc97dc8be3169d95657551db1e20/Cargo.toml),
    [crate root](https://github.com/leynos/kumadori/blob/ce3f47ea3913fc97dc8be3169d95657551db1e20/src/lib.rs),
    and [toolchain](https://github.com/leynos/kumadori/blob/ce3f47ea3913fc97dc8be3169d95657551db1e20/rust-toolchain.toml).
[^6]: [Brush's upstream parser and engine overview](https://github.com/reubeno/brush).
[^7]: [`mvdan/sh` upstream parser and interpreter overview](https://github.com/mvdan/sh).
