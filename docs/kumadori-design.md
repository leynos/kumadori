# Kumadori technical design

Status: Draft v0.1 for review. Date: 2026-12-14.

Audience: library implementers, reviewers, and Netsuke and Diapason
integrators. Scope: a shared Rust library for source-preserving shell analysis,
bounded semantic evidence, and qualified transformation kernels.

The [terms of reference](terms-of-reference.md) owns the problem and proposed
scope, and the [shared vocabulary](context.md) fixes the meaning of the terms
this design uses. [ADR 001](adrs/adr-0001-analysis-policy-boundary.md) proposes
the analysis/policy boundary. The [roadmap](roadmap.md) sequences qualification
and consumer slices. None of these draft documents claims an implemented
analyser or authorizes a consumer's migration.

## Contents

- [1. Conformance basis and current state](#1-conformance-basis-and-current-state)
- [2. Requirements and traceability](#2-requirements-and-traceability)
- [3. Architecture, reuse, and ownership](#3-architecture-reuse-and-ownership)
- [4. Source, input, coordinates, and composition](#4-source-input-coordinates-and-composition)
- [5. Graph structure and abstract domains](#5-graph-structure-and-abstract-domains)
- [6. Pure analysis, explicit state, and command models](#6-pure-analysis-explicit-state-and-command-models)
- [7. Evidence, validation, privacy, and identity](#7-evidence-validation-privacy-and-identity)
- [8. Source-preserving transformations](#8-source-preserving-transformations)
- [9. Consumer integration and migration](#9-consumer-integration-and-migration)
- [10. Budgets, cancellation, and performance](#10-budgets-cancellation-and-performance)
- [11. Verification obligations and limits](#11-verification-obligations-and-limits)
- [12. Gaps, readiness, and deferred scope](#12-gaps-readiness-and-deferred-scope)

## 1. Conformance basis and current state

### 1.1. Evidence and authority

The conformance basis is the accompanying `2026-12-14 / v0.1` draft of the
terms of reference: G1–G5, S1–S5, C1–C5, A1–A3, and Q1–Q5. These are proposed
contracts within this PR, not an invented accepted commit. Repository
instructions govern implementation practice; consumer documents govern their
own domains. Sources were inspected on 2026-12-14.

| Source                        | Revision                                   | Observed state and implication                                                                                                                               |
| ----------------------------- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Kumadori                      | `ce3f47ea3913fc97dc8be3169d95657551db1e20` | Rust 2024 scaffold, ISC licence, no dependencies, and a greeting function. No analysis implementation exists in this tree.                                   |
| Netsuke                       | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | Production recipe lowering uses existing traversals. Request for Comments (RFC) 0036 and tracker #1104 define the parser/transformation follow-up programme. |
| Diapason in `leynos/vtcode`   | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | Existing shell-policy code and merged documents describing a proposed replacement architecture.                                                              |
| VT Code policy stack, PR #372 | `32a7ee70e764c5b6ef6338644ea320af995ff565` | Open draft implementation with nested syntax evidence, validation, snapshots, and supervision. Semantic interpretation remains incomplete.                   |
| df12 documentation skills     | `2aa55237cdb7c81b1056a15dffff36260d9a28bd` | Terms-of-reference, design, GIST roadmap, README, and evidence/handoff conventions used for this set.                                                        |
| df12 documentation style      | `826ba3803b1d750d5c26d410ed254996fb9d9f16` | The [imported style guide](documentation-style-guide.md) governs headings, Markdown, ADR layout, and roadmap task format.                                    |

_Table 1: Pinned source and documentation baselines._[^1][^2][^3][^4][^5]

Table 1 is the historical record of the design-time pins. The
[consumer baselines register](consumer-baselines.md) records the refreshed
baselines read at the start of step 1.1 and the corrected state of each cited
programme item; consult it as the current baseline.

Netsuke's RFC still carries `Proposed` status; tracker #1104 states that RFC
0036 merged to `main` as `bf7f9e8c` and raises the follow-up programme, which
it does not treat as completed implementation. Diapason's merged documents
likewise do not make its open prototype stack a production dependency. Refresh
these distinctions before extracting code or closing a consumer work
item.[^2][^3][^4]

### 1.2. Consumer differences

| Concern               | Netsuke                                                                                       | Diapason                                                                                        |
| --------------------- | --------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Decision point        | Manifest evaluation, recipe lowering, and build generation.                                   | Analysis before the host's policy, approval, and dispatch decisions.                            |
| Principal evidence    | Placeholder roles, faithful source edits, composed programme structure, and diagnostic spans. | Possible effects, value provenance, context identity, dependency observations, and uncertainty. |
| Available state       | Build-time facts; future runtime state can remain unknown.                                    | A captured execution context, with explicit per-field completeness.                             |
| Failure consequence   | A diagnostic or refusal to perform an unjustified transformation on the affected route.       | Evidence for host review or refusal; library failures cannot confer authority.                  |
| Additional boundaries | MiniJinja, declared build dependencies, Ninja, shell encoding, and process transport.         | Policy generations, Regorus, approvals, worker supervision, and platform confinement.           |

_Table 2: Different consumers of a shared analysis contract._[^2][^3]

Kumadori must be useful without manufacturing runtime certainty for a build
tool or importing an authorization runtime into that tool.

### 1.3. Lessons from the policy implementation

The prototype provides implementation evidence for the boundary, not finished
semantics to rename and publish.

| Observed lesson                                                                                                | Design response                                                                                                  |
| -------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Existing policy paths join argv into text and use differing command classifiers.                               | Preserve source and structured arguments independently; no authoritative shell reconstruction from an argv join. |
| Graph v2 traverses nested syntax, but its adjacency is structural and its nodes remain opaque.                 | Separate syntax coverage, control-flow claims, reachability, and effect completeness.                            |
| The worker handoff excludes command text and validates complete opaque-ID coverage.                            | Validate the whole evidence envelope and provide a redacted projection. Keep sealed-file transport host-owned.   |
| Reducer proofs establish precedence and intersection algebra.                                                  | Attach proof claims to the exact property; they do not establish shell-analysis soundness.                       |
| Worktree observations are transient, and generation checks live in host code.                                  | Return observation dependencies and context identities without claiming a later execution is bound to them.      |
| Coverage contention affected deadline tests; a restricted environment exposed a process-monitoring assumption. | Separate deterministic work budgets from host deadlines, isolation, cancellation, and child cleanup.             |
| Dependency features changed compiler requirements in the probe.                                                | Qualify the parser feature closure against both consumers before choosing a compiler support promise.            |

_Table 3: Implementation lessons carried into the design._[^4][^6][^7][^8]

PR #296 reports the contention fix and its evidence limits. Issue #322 and
draft PR #348 record the process-monitoring change. These observations motivate
host integration checks; they do not require Kumadori to own a supervisor or
Linux-specific process API.[^8]

## 2. Requirements and traceability

The vocabulary in
[terms of reference §2](terms-of-reference.md#2-domain-and-vocabulary) is
authoritative for this draft. Requirements below refine those goals; V1–V8 in
§11 define their discharge criteria.

| ID  | Upstream items            | Design requirement                                                                                             | Response and verification                           |
| --- | ------------------------- | -------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| R1  | G2, S2, C2                | Preserve exact source, argument boundaries, source-map provenance, and every placeholder disposition.          | Source contract §4 and edit contract §8; V1 and V5. |
| R2  | G1, G3, S3                | Distinguish syntax from semantic claims and account for unresolved reachable behaviour.                        | Graph and abstract domains §§5–6; V2 and V3.        |
| R3  | G3, A3, C1                | Make state, observations, derivation, and dependency scope explicit.                                           | Context §6 and evidence identity §7; V3 and V6.     |
| R4  | G4, S4                    | Analyse without executing the subject or consulting ambient state; bound work and output.                      | Pure kernel §6 and budgets §10; V4.                 |
| R5  | G3, C2, Q4                | Separate valid incomplete evidence from malformed, unsupported, or failed analysis; protect sensitive content. | Result and projection contracts §7; V2 and V7.      |
| R6  | G2, S2                    | Admit only justified source edits and preserve bytes outside their intervals.                                  | Transformation kernels §8; V1 and V5.               |
| R7  | G1, G5, S1, S5, C1, C3–C5 | Demonstrate two distinct integrations with qualified dependencies and explicit ownership.                      | Reuse §3, adoption §9, and gaps §12; V8.            |

_Table 4: Requirements, design responses, and verification links._

S4's numeric thresholds remain Q2. Q1's parser/compiler choice, Q3's semantic
subset, and Q4's external serialization commitment remain open; a trace link
does not resolve them. A1 and A2 drive the two-consumer and parser
qualification gates in §12.

## 3. Architecture, reuse, and ownership

### 3.1. Small library boundary

Start with one library crate and internal modules organized by responsibility.
Do not create a workspace of public crates or a plugin framework before a
consumer needs that boundary. Expose owned, validated evidence and borrowed
views of immutable source; keep third-party abstract syntax tree (AST) types
inside the parser adapter. The names in this design describe contract roles,
not a released Rust application programming interface (API).

| Component              | Responsibility                                                                    | Input and output                                                                  | Reuse or qualification basis                                                                       |
| ---------------------- | --------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Source model           | Source identities, coordinate conversion, composition, and provenance validation. | Immutable documents and mappings to validated source views.                       | Netsuke RFC 0036's marker and replacement contracts.                                               |
| Parser adapter         | Parse a declared dialect/profile and expose source-backed syntax.                 | Source view to syntax graph or explicit failure.                                  | Qualify `brush-parser` first; keep parser-specific types private.                                  |
| Analysis kernel        | Interpret a bounded subset over explicit abstract state.                          | Syntax and context to graph facts, effects, dependencies, and unresolved regions. | Reuse audited pure logic and lessons from Diapason; do not execute Brush.                          |
| Transformation kernels | Validate edit intervals and apply qualified contextual encodings.                 | Source, context evidence, and proposed edits to a checked result or refusal.      | Extract or reconcile with Netsuke's production contracts when its programme approves the transfer. |
| Evidence boundary      | Validate the complete result and expose bounded diagnostic projections.           | Internal result or worker payload to validated evidence.                          | Diapason's strict graph/result checks, without its policy types.                                   |
| Consumer adapter       | Translate application inputs and required claims.                                 | Application request to library input; evidence back to application decisions.     | Separate Netsuke and Diapason code, owned in the consuming repositories.                           |

_Table 5: Proposed components and their contracts._

The source model and graph form a single per-request immutable analysis unit.
Analysis updates an internal worklist and abstract states, then publishes a
validated result. It installs no global recorder, subscriber, cache, runtime,
or process-wide state. An application can call it in process or inside a
restricted worker without changing the meaning of the evidence. The maintainer
accepted on 2026-12-24 a three-part serialized-boundary answer, recorded in the
still-Proposed [boundary ADR](adrs/adr-0001-analysis-policy-boundary.md): no
public or persisted serialized format is committed; the core's contract
includes a whole-result validation entry that accepts untrusted,
already-decoded parts; and the codec, sealing, and transport across a worker
boundary remain the host's. Q4 and GAP6 remain open on the format itself.

### 3.2. Responsibility boundary

Kumadori reports facts, possible effects, and limits. Its result contains no
grant, denial, approval token, sandbox profile, policy-generation authority, or
`is_safe` flag. Consumer policy may be stricter than the library's supported
subset. A complete result means complete for its declared claim and model, not
permission to execute.

Netsuke owns template evaluation, marker issuance, neutralization, role
admission, path bindings, recipe composition, interpreter resolution, Ninja
escaping, and Windows transport. It may reuse Kumadori's pure context and edit
kernels without transferring those decisions.

Diapason owns capture and revalidation of execution state, Regorus evaluation,
delegation, approvals, generation barriers, worker supervision, and
confinement. The library exposes the identities the host needs, but cannot make
those identities remain true until dispatch. Native tools and Model Context
Protocol (MCP) operations stay in Diapason's wider authorization envelope.

These responsibilities follow the proposed
[boundary ADR](adrs/adr-0001-analysis-policy-boundary.md). They also keep
parser reuse from becoming accidental runtime or policy reuse.

### 3.3. Parser and alternative choices

`brush-parser` is the first candidate because both consumer proposals already
identify Brush and its parser is available independently of execution. The
inspected policy probe uses `brush-parser` 0.5.0. That is evidence for a
candidate, not the selected Kumadori version or a claim of conformance.[^4][^9]

Qualification records source fidelity, supported syntax, feature flags,
dependency licences, toolchain compatibility, and bounded-input behaviour.
Require complete input consumption and explicit reporting of recovery or early
termination. Error or missing nodes cannot support strict admission; invalid or
unavailable coordinates block the affected source claim. Both the production
and reference parsers must meet the relevant qualification contract. Use a
locked verification fixture for reproducibility while following the
repository's Cargo version-requirement policy. The repository's nightly pin
does not automatically become the supported compiler for consumers.

`mvdan/sh` provides independent comparison evidence; it is not the Rust runtime
dependency or a replacement interpreter. Existing scanners supply regression
cases and diagnostic behaviour, but they cannot become a permissive fallback
after grammar parsing fails. A new handwritten grammar and a public Brush AST
both increase the shared maintenance contract without resolving the consumers'
provenance and evidence needs.[^2][^9]

## 4. Source, input, coordinates, and composition

### 4.1. Distinct input kinds and identities

A shell request contains exact source, a source identity, dialect and parser
options, a requested analysis profile, explicit context, and limits. Source
identity distinguishes a document revision from a path used for display. The
initial text profile accepts valid UTF-8; unsupported source encodings produce
an explicit result instead of lossy conversion.

An already structured process invocation retains its executable reference and
ordered arguments, including empty arguments. A consumer can project that
invocation into the shared evidence model without passing it through a shell
parser. Kumadori does not parse Netsuke's direct-argv template grammar or infer
the final argv of arbitrary shell text.

Host-supplied process values need an encoding tag and lossless representation:
UTF-8 text where valid, native Unix bytes, or native Windows code units as
appropriate. They must not acquire source spans that pretend they came from
shell text. Executable identity, command spelling, and `argv[0]` are distinct.

### 4.2. Source views and provenance

Netsuke can have three different source views: authored source, marker-
neutralized analysis source, and emitted source. Preserve all three identities
and the relation between them. Neutralization and parser decoding must not
erase which placeholder produced a region.[^2]

For Netsuke insertion analysis, both production and reference parsers classify
marker-neutralized analysis source. Neither authored marker text nor
binding-substituted emitted source may determine an insertion role or source
extent. Emitted-source reparsing supplies supplementary evidence only; it must
not create, remove, merge, or reclassify marker occurrences.

A source map is an ordered set of typed segments: unchanged source, a
consumer-supplied replacement, or a generated region with an explicit origin.
Validate bounds, ordering, mapping coverage, and the injective occurrence
mapping required by the consumer's marker contract. Each occurrence has one
identity even if two placeholders share the same spelling. An edited region has
a mapping relation; it need not preserve a one-to-one character offset.

All internal source spans are half-open UTF-8 byte intervals with a source ID.
Convert a parser's character coordinates through a checked table before
slicing. Keep any future PowerShell UTF-16 coordinates as a different type;
never reinterpret their numeric offsets as bytes. Invalid boundaries and
unaccounted source regions reject the affected strict claim.

Consumers receive source roles with enough precision to distinguish whole
arguments, word fragments, command positions, assignment values, redirection
operands, patterns, arithmetic, heredoc delimiters, and heredoc bodies. Quoted,
literal, and executable regions retain their separate roles. An AST token's
decoded text cannot serve as the placeholder-discovery mechanism.

### 4.3. Analyse the actual source unit

The consumer identifies the unit the interpreter will parse. Separate files or
list entries do not necessarily form separate programmes. Netsuke's shared
PowerShell lists carry lexical state across entries, and its POSIX list
renderer adds command-order and background-job structure.[^10]

The source map therefore includes composition order, separators, and generated
wrappers. A strict claim over a fragment is valid only for the declared
fragment context; it cannot silently become a claim over the composed script.
Reanalyse the completed unit when composition can change syntax or roles. For
Netsuke, compose and analyse the marker-neutralized unit with its provenance
intact before substituting binding values. This requirement also applies to
generated wrappers and separators.

For example, `printf '%s\n' "$label" > report.txt` contains a redirection whose
attempted file opening is distinct from command execution. The source model
preserves that operand and its quote context even if the analyser cannot resolve
`label` or determine what `printf` denotes in the host state. This example
describes a contract; it is not an instruction to execute input during analysis.

## 5. Graph structure and abstract domains

### 5.1. Syntax and semantic relationships

Keep a source-backed syntax graph available independently of semantic analysis.
Its containment, lexical sequence, pipeline, conjunction, and disjunction
relationships describe written structure. Function bodies are syntax even when
no call reaches them. The prototype's graph v2 demonstrates this useful
boundary and explicitly does not claim a control-flow graph.[^6]

Semantic analysis adds typed control and call relationships with the premises
that justify them. Distinguish sequence from conditional successor, pipeline
data flow from execution ordering, a function definition from an invocation,
and a subshell's state from the parent shell's state. A semantic edge must not
reuse a structural edge kind while changing its meaning.

The graph can represent simple commands, pipelines, lists, conditionals, loops,
groups, subshells, function definitions and calls, word expansions,
redirections, descriptor operations, and state changes. Representation does not
imply semantic coverage: every unsupported construct retains an explicit opaque
region or node. Node IDs are deterministic within the same source, profile, and
implementation revision, not stable across arbitrary edits.

### 5.2. Independent knowledge dimensions

| Dimension        | Proposed domain                                     | Interpretation                                                                                      |
| ---------------- | --------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| Value            | Concrete, bounded alternatives, symbolic, unknown.  | Alternative argument lists preserve order and cardinality; an unknown value is not an empty string. |
| Reachability     | Must, may, unreachable, relative to named premises. | Unknown targets or statuses remain possible. Unreachable requires a justified semantic derivation.  |
| Effect coverage  | Complete, partial, opaque, scoped to a claim.       | Known effects can coexist with an opaque remainder.                                                 |
| Integrity origin | A set of origin references and derivation steps.    | Quoting does not remove the source of a value.                                                      |
| Confidentiality  | Protected classes or opaque secret references.      | Evidence can identify a protected dependency without revealing its value.                           |

_Table 6: Abstract domains that must not collapse into one safety category._

The evidence model represents process creation, command invocation, path reads
and writes, descriptor operations, shell-state changes, and source
dependencies. A command model may describe additional potential effects. An
unmodelled external programme contributes an opaque effect; a familiar
executable name alone never makes its behaviour complete.

### 5.3. Joins, uncertainty, and coverage

Abstract joins retain the union of possible effects and provenance. Widening
can lose precision but cannot assert that a previously possible effect is
absent. The corresponding invariant concerns denoted possibilities, not the
number of graph nodes: one opaque remainder can conservatively represent many
effects.

An unknown exit status explores every feasible successor of `if`, `&&`, and
`||`. Join the resulting shell states as well as their effects before analysing
subsequent operations; keeping both graph edges while retaining only one
branch's cwd or variables is insufficient. Pipeline status, `pipefail`,
negation, `set -e`, traps, and asynchronous jobs require modelled semantics or
an explicit incomplete continuation. This rule does not require the first
profile to implement all those constructs.

When analysis stops early, retain accumulated facts and a frontier that
accounts for every unfinished region. Lower budgets or less precise input must
not produce stronger completeness claims. Missing state, recursion, unsupported
syntax, unresolved execution, and work exhaustion carry different reason codes
because consumers need different remedies.

An empty, completely parsed programme may establish no body effects for that
profile. It does not establish that interpreter startup has no effects.
Likewise, unreachable source can retain syntax coverage while contributing no
reachable semantic effect under its recorded premises. These distinctions
prevent both deceptive empty results and meaningless universal opacity.

## 6. Pure analysis, explicit state, and command models

### 6.1. No execution to discover meaning

The analysis kernel is a deterministic transformation of immutable source,
explicit context, model data, and logical limits. It does not spawn commands,
execute command or process substitutions to obtain their output, source
scripts, open redirections, mutate the working directory, or read the analyser
process's environment. Qualified abstract interpretation of nested effects and
pure parameter expansion remains part of analysis.

Calling a shell engine with external process creation disabled does not meet
this contract. Diapason's RFC identifies redirections and builtins as effects
that such a hook does not encompass. Reuse parsing and individually audited
pure semantics; do not treat a restricted interpreter as the analyser.[^3]

Semantic evaluation uses an explicit worklist and abstract state. Model the
supported expansion order and quote context; unresolved expansion produces
symbolic or unknown values plus its potential effects. Loops and recursion use
documented bounds and widening. Do not run a command to learn its exit status
or read a file merely because an expression mentions it.

### 6.2. Context and observations

Each context field distinguishes known present, known absent/unset, and unknown
with a reason. It also carries provenance, completeness, and a binding to the
host's snapshot. Relevant fields include shell dialect and invocation mode,
cwd, locale, variables and attributes, options, aliases, functions, traps,
command-resolution state, startup/source dependencies, and descriptor
capabilities. The host need only supply what the requested claim needs; absent
information constrains that claim.

Diapason's current `ShellSnapshot` stores shell and environment information
with configuration-file fingerprints. It does not capture all of those semantic
fields. Treat it as an integration input with gaps, not proof of equivalence to
a future execution context.[^11]

Observation requests are explicit data. A host adapter may answer a bounded
request with a pre-authorized immutable snapshot, a known-absent observation,
or an unknown result with a reason such as denied access. The pure kernel
consumes the reply and records its identity, scope, and provenance. It cannot
obtain new authority through the request, run a helper, or follow an
unrestricted callback into ambient filesystem access.

Denied access does not establish absence. Negative observations participate in
dependency tracking: appearance of a previously absent file, alias, variable,
or executable-search candidate can invalidate the relevant result. The host
must supply an identity or revalidation method for the observation's scope; an
old absence claim alone cannot certify continued absence.

Lexical path normalization, observed filesystem identity, and executable
identity remain separate. A path spelling does not certify an inode or a future
lookup. The host owns authorized acquisition, symlink and mount policy,
revalidation, and confinement; Kumadori reports exactly which observation the
analysis used.[^7]

### 6.3. Bounded command models

A command model declares its identity conditions, supported arguments and
options, environment/configuration dependencies, abstract effects, and
unsupported cases. A builtin model also states the shell profile whose
semantics it assumes. Models are versioned evidence producers, never grants.

Begin with the smallest useful model set agreed under Q3. Do not silently
extend a model to unknown plugins, hooks, configuration, or child processes. If
a premise is missing, retain proven partial effects and an opaque remainder.
Report model dependencies alongside source and state dependencies.

The first implementation should use repository-owned models and narrow
interfaces. A dynamic extension ABI, model marketplace, or universal external
command catalogue requires separate demand and qualification.

## 7. Evidence, validation, privacy, and identity

### 7.1. Result contract

| Result                      | Meaning                                                                                                                                                           | Consumer obligation                                                                                  |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Complete for profile        | The result covers every requested claim within the named subset and explicit premises.                                                                            | Check profile, context, dependencies, and required claims; apply consumer policy.                    |
| Valid partial evidence      | Structure validates, but named regions or facts remain unresolved.                                                                                                | Preserve uncertainty and use only claims whose prerequisites hold.                                   |
| Rejected or failed analysis | Invalid input, unsupported requested profile, malformed output, cancelled work without a validated checkpoint, or internal failure prevents the requested result. | Treat as no admissible evidence for that request; diagnostic details do not convert it into success. |

_Table 7: Separate success, incompleteness, and failure contracts._

Completeness is per profile and facet. A syntax result can be complete while
effect analysis remains opaque. A request declares the claims it needs; the
consumer cannot accidentally read a top-level success flag as proof of
unrequested semantics.

The envelope contains source and context identities, dialect/options, parser,
model, and analyser implementation revisions, graph identity, coverage,
dependencies, diagnostics, uncertainty reasons, and consumed logical budgets.
Keep required fields explicit. An empty findings collection differs from
omitted coverage.

### 7.2. Whole-result validation

Validate supported format/profile versions, counts and limits, source spans,
unique IDs, edge endpoints, parent references, value encodings, dependency
references, and coverage of every required region. Syntax containment must be
acyclic; a semantic control-flow graph may contain valid loop edges. Validate
the graph's declared invariants rather than banning all cycles indiscriminately.

Validate the complete result before publishing its public wrapper. A worker
payload is untrusted input even if another process in the same application
produced it. Malformed references, missing coverage, or truncated output
produce a failure, never a complete empty graph. Deserialization alone cannot
construct validated evidence.

A process boundary is optional for Kumadori. Diapason may retain its sealed
Linux memory-file handoff; Netsuke need not acquire that dependency. The public
serialized format remains Q4. Internal format versions and validators can
change atomically with experimental callers without compatibility shims.

### 7.3. Privacy and cache identity

Keep full source and protected values in the owning request context. Routine
diagnostics expose bounded categories, source references, and redacted
summaries. A richer diagnostic projection requires the host to request and
authorize it. Error text, debug formatting, snapshots, traces, and metrics must
not accidentally serialize protected payloads.

Syntax cache identity includes source identity, dialect, parser options, parser
revision, and the analyser implementation revision. Semantic identity
additionally includes context, consulted observations, analysis profile, and
model revisions. The implementation revision is explicit rather than implied by
the analysis profile: a new analyser build can change a semantic result while
the profile, parser, and models stay fixed, so an upgrade must not reuse
earlier semantic evidence. If a dependency set is incomplete, disable semantic
reuse or require a host-provided identity for a larger immutable snapshot;
never silently reuse by command text alone.

For the initial contract, reusable evidence keys also include the normalized
requested claim set and all logical limits. Reuse across different limits or
claim sets requires a later explicit validation rule; it is not implicit.
Record historical work used to produce the evidence separately from the current
request's lookup and validation cost. Cache hits must still satisfy the current
output limits and dependency checks.

For sensitive inputs, let the host supply opaque binding identifiers or keyed
digests within its trust domain. A plain digest of a low-entropy secret can
disclose information. Cache identity is not execution authority: the host must
still decide freshness and bind the result to the actual dispatch.

## 8. Source-preserving transformations

### 8.1. Consumer admission and shared kernels

Netsuke's RFC 0036 identifies four related contracts: source provenance,
context admission, contextual encoding, and source replacement. Kumadori can
supply reusable context facts, checked edit application, and qualified encoding
kernels. Netsuke retains which recipe roles admit which values and how those
values arise.[^2]

An edit request refers to an exact source revision and a validated occurrence
or span, its role, and a replacement satisfying the selected context contract.
The library checks source identity, UTF-8 boundaries, interval bounds,
ordering, non-overlap, and required occurrence coverage before applying edits.
Reject ambiguous overlap or stale input; do not pick a winner silently.

Construct emitted source by copying untouched byte intervals and inserting the
approved replacement bytes. Do not pretty-print an AST to perform a localized
substitution. Return an output identity and source-map relation so diagnostics
and subsequent composition remain accountable.

### 8.2. Transformation obligations

Every relevant placeholder ends in exactly one disposition: admitted
replacement, preserved literal region, or rejection. Missing provenance,
unsupported roles, and incomplete context evidence prevent the affected strict
transformation. Diagnostic analysis may still explain the problem.

The Netsuke adapter inherits RFC 0036's rejection of marker-derived heredoc
delimiters. Recipes must author the delimiter literally, and transformations
must not insert bindings into protected heredoc bodies. Migration of existing
accepted forms remains a consumer-owned compatibility change; this requirement
does not describe every current production path.

The edit kernel establishes only interval and byte-preservation properties. An
encoding claim additionally needs the consumer's grammar context and an
argument-preservation contract. Neither property alone proves the meaning of
the complete generated recipe. Netsuke must establish the composition through
shell encoding, Ninja escaping, Windows serialization, interpreter binding, and
any response-file boundary it uses.

Reparse emitted source where the declared transformation contract requires it,
but do not equate syntactic validity with argument or behavioural equivalence.
PowerShell requires an independently qualified adapter and version-matched
parse-only oracle under the existing programme. Until that evidence exists, the
library reports the unsupported scope and Netsuke keeps that route under its
existing authority.

PowerShell qualification must distinguish Windows PowerShell 5.1 from each
supported `pwsh` version. A non-empty parser error collection fails validation
even if parsing returns an AST. A fixed parse-only helper receives source as
data. Cmdlet/function and native executable argument contracts need separate
evidence; parser output establishes neither executable resolution nor native
argument preservation.[^2]

## 9. Consumer integration and migration

### 9.1. Netsuke adapter

Integrate first at a useful recipe-context diagnostic boundary: map the
rendered source and placeholder provenance, request syntax and role facts, and
return source-linked diagnostics. This slice can demonstrate value before
semantic external-command models or live execution policy exist.

Keep Netsuke's `BuildGraph` separate from the shell graph. Possible shell file
effects can inform diagnostics; they are not automatically declared Ninja
dependencies or proof of complete build inputs. Advisory linting can use
partial evidence, but it cannot become a second executable-recipe admission
authority.[^12]

Adoption must inventory scalar commands, scripts, shared and isolated command
lists, generated wrappers, public construction routes, and transports. The
manifest-time `shell()` and `grep()` helpers are a separate execution surface:
their current host shell is `sh` on Unix and `cmd` on Windows. Qualifying build
recipe analysis does not qualify those helpers.[^13]

Netsuke's structured-command contract keeps direct argv templates separate from
shell mode. The contract is accepted documentation while production integration
remains planned at the inspected revision. Kumadori must not replace that
grammar, reparse evaluated argv as shell text, or imply that a shell parse
determines the eventual argument vector.[^14]

Use RFC 0036 tracker #1104 and its SP-01–SP-09 work items to agree transfers of
authority. Compare a frozen corpus before changing a route, classify each
discrepancy, and retire the corresponding duplicate implementation only after
the consumer's relevant gate passes. Do not create a permanent second
production implementation solely to preserve an experimental interface.

Production transfer retains the applicable SP-07 and SP-08 obligations and the
programme's proof-policy ADR prerequisite. Candidate integrations can precede
those gates; promotion to production authority cannot. The transfer ledger must
identify the production implementation, its callers, its
representation/refinement link, the tested or proved domain, and outstanding
transport obligations. Moving a kernel to Kumadori does not turn an owned
caller or transport composition gap into an external assumption.[^2]

### 9.2. Diapason adapter

Map the proposed request and explicit shell context into an analysis request.
Return graph facts, provenance, unresolved regions, and dependency identities
to Diapason's policy envelope. The adapter translates evidence; it cannot mint
authority. Preserve Diapason's distinction between policy reduction and
dispatch, including its approval and confinement obligations.

Begin with a bounded useful effect subset and an honest opaque remainder.
Syntax-only evidence can support diagnostics, but live authorization
integration requires the host to validate the requested semantic claims,
snapshot fidelity, dependency freshness, and handling of failure. The open
prototype is a source of reusable contracts and tests, not a drop-in semantic
analyser.

The host may isolate analysis in a worker. It owns operating-system limits,
monotonic deadlines, cancellation, termination, reaping, sealed handoff, and
fault conversion. Test those obligations in Diapason's actual restricted
runtime as well as ordinary continuous integration (CI).

### 9.3. Coherent adoption and compatibility

Comparison mode analyses the same captured request; it does not execute an
extra copy of the command. Classify disagreements as a library defect, known
old behaviour, newly exposed uncertainty, or a deliberate consumer change.
Retain expected differences with source and decision links.

Change pre-1.0, unreleased, private, and test-only APIs together with their
callers. Do not add obsolete aliases, wrappers, or parallel source interfaces.
Rollback can revert a coherent consumer change. Inspect actual deployed records
or wire peers separately before changing their formats; this design has not
established a public persisted Kumadori format.

Each consumer has an independent gate for the capability it adopts. A useful
Netsuke diagnostic path need not wait for Diapason's live authorization work; a
Diapason effect path need not wait for PowerShell transformations. Public
claims must identify which gates passed and which remain open.

## 10. Budgets, cancellation, and performance

Require finite per-request limits for source bytes, syntax/graph nodes,
nesting, abstract alternatives, worklist transitions, loop/recursion effort,
observation requests and bytes, diagnostic count, and serialized output.
Counters use checked arithmetic and include work that ends unsuccessfully.
Refuse requests without a valid limit configuration; choose defaults only after
Q2's measurements.

Check cooperative cancellation at defined worklist boundaries. Returning
partial evidence requires a validated coverage frontier; otherwise return
cancelled failure. A parser call that cannot yield still needs an upfront input
bound, and hosts requiring a hard deadline must use a supervised worker. A
cooperative check is not a process-level timeout or memory limit.

The Diapason proposal includes example time and memory budgets. They are
feasibility settings, not measured Kumadori guarantees. Measure cold parsing,
source-map construction, semantic analysis, validation, and serialization
separately on both corpora. Record parser/model versions, hardware, compiler,
instrumentation, cache state, and host contention.[^3][^8]

Use deterministic logical-limit tests for semantic exhaustion. Keep real
deadline/cleanup checks in host integration suites with recorded scheduling
conditions. A coverage-instrumented timeout is a supervision result, not a new
shell semantic fact. Do not relax a consumer's approved deadline merely to make
a contended test pass.

## 11. Verification obligations and limits

All obligations below are planned. This documentation PR discharges none of the
product's proof, semantic, or performance obligations.

| ID  | Property and method                                                                                                                                                                                                                | Discharge condition and non-vacuity                                                                                                                                                                                                                                                                                                                                                                                                     | Residual boundary                                                                                                                                               |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| V1  | Checked coordinates and source provenance preserve the identity of each source region and placeholder. Use generated Unicode/marker cases and bounded checks of production mapping kernels.                                        | Accepted mappings round-trip where defined; malformed boundaries, duplicate occurrence mappings, and missing coverage reject. Include multibyte witnesses and a seeded offset defect.                                                                                                                                                                                                                                                   | Parser coordinates and consumer marker issuance remain explicit contracts to qualify.                                                                           |
| V2  | Graph construction and validation account for every required region without confusing syntax with semantics. Use structured generators and malformed-envelope fixtures.                                                            | Cases include uncalled functions, branches, loops, nested substitutions, and opaque regions; omitted nodes and fabricated references fail for the intended reason.                                                                                                                                                                                                                                                                      | Complete syntax coverage does not prove effect completeness.                                                                                                    |
| V3  | Abstract joins, transfer functions, and widening conservatively represent supported behaviours and preserve provenance. Use finite independent models, generated states, and selected production-linked proofs.                    | Each claimed transfer has premises, concrete witnesses, and a negative control; less precise inputs cannot yield unjustified stronger claims.                                                                                                                                                                                                                                                                                           | Proofs apply to the named model and supported subset, not arbitrary Bash or unknown executables.                                                                |
| V4  | Analysis causes no subject execution or ambient observation and respects logical limits. Inspect dependency capabilities and exercise the public boundary with recording observation providers.                                    | Denied observations remain unknown; threshold cases terminate with complete coverage or explicit exhaustion. Host integration detects any unexpected process, write, or network action.                                                                                                                                                                                                                                                 | Cooperative cancellation cannot bound an uninterruptible third-party call; hard isolation belongs to the host.                                                  |
| V5  | Ordered non-overlapping edits preserve untouched bytes; qualified encodings preserve the promised argument boundary. Use production-linked bounded checking and preservation/composition proofs required by the adopting consumer. | Empty edits, adjacent edits, Unicode, and literal regions have positive witnesses; stale and overlapping edits reject. Netsuke production transfer requires applicable SP-07/SP-08 evidence and the proof-policy decision, with production, caller, refinement, and transport links.                                                                                                                                                    | Byte preservation alone does not prove full shell, Ninja, or Windows transport semantics; repository-owned composition gaps cannot become external assumptions. |
| V6  | Every consulted state or observation participates in evidence identity and invalidation. Use dependency mutation cases.                                                                                                            | Changing source, cwd, resolution facts, consulted content, profile, parser or model revision, analyser implementation revision, requested claims, or limits prevents inappropriate reuse; an upgrade that changes only the implementation revision must not reuse earlier semantic evidence. Appearance after known absence invalidates the relevant result; an unrelated unconsulted field does not invalidate a precisely scoped key. | Incomplete dependency discovery requires a wider immutable snapshot or disabled reuse; freshness at dispatch remains host-owned.                                |
| V7  | Result validation rejects malformed or incomplete envelopes, and routine projections exclude protected payloads. Use public deserialize/validate boundaries and benign secret canaries.                                            | Unknown versions, invalid encodings, truncated coverage, and oversize output fail; canaries do not appear in errors, debug output, snapshots, or default diagnostics.                                                                                                                                                                                                                                                                   | Redaction tests do not prove operating-system isolation or protect a host that explicitly releases full source.                                                 |
| V8  | Both real consumers retain their distinct contracts while reusing the library. Use frozen-corpus comparisons and dedicated end-to-end/combinatorial suites.                                                                        | Each adapter passes its own claim matrix; discrepancies and retired duplicates have decisions; no command executes twice for comparison.                                                                                                                                                                                                                                                                                                | Corpus success does not establish universal semantics or deployment; record the exact consumer revision and route.                                              |

_Table 8: Verification obligations, meaningful witnesses, and limits._

Select methods proportionately. Kani can explore bounded production kernels;
Verus can establish selected unbounded lemmas where a faithful model and
representation relation justify that work. Do not duplicate production logic in
a proof-only model and claim the model proves the implementation. Record
bounds, external axioms, unproved lemmas, and the build path that connects the
checked logic to consumer use. Never assume the disputed property or insert a
trusted proof body to declare completion.

Independent parse-only comparison with `mvdan/sh` and supported interpreter
versions can qualify an adapter. Classify differences instead of using a
majority vote as semantic truth. Controlled semantic fixtures may use benign
programmes in a disposable test environment; ordinary analysis never executes
the input it examines. Existing VT Code reducer proofs do not discharge V3 or
V5.[^2][^4]

The combination surface includes dialect, source origin, quote/word role,
command/script/list composition, known/unknown state, semantic profile, budget
outcome, and transport. Use a covering array for broad interactions, plus
exhaustive selected combinations where provenance, quoting, and composition
interact. Record unsupported combinations explicitly. The consumer's end-to-end
tests must cross its actual public construction and transport boundary, not
stop at a private encoder helper.

## 12. Gaps, readiness, and deferred scope

| Gap  | Upstream items | Missing capability and proposed disposition                                                                                                                                                                                                                    | Exact condition for progression                                                                                                         |
| ---- | -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| GAP1 | A1, G1, S1     | No shared implementation or accepted extraction boundary. Proposed work under ADR 001 and both adapters; the ADR is still `Proposed` and records the maintainer's serialized-boundary answer of 2026-12-24.                                                    | Maintainer acceptance of the boundary and two independent consumer paths demonstrating useful reuse.                                    |
| GAP2 | A2, Q1, C4     | Parser/version/features/compiler compatibility unqualified. Bounded discovery first.                                                                                                                                                                           | Recorded qualification matrix and reproducible consumer builds; no inferred compiler guarantee from the prototype.                      |
| GAP3 | R1, G2, S2     | Source-map, role, and edit kernels need production-linked evidence. Proposed coordination with Netsuke RFC 0036.                                                                                                                                               | Relevant SP contracts, applicable SP-07/SP-08 gates and proof-policy prerequisite, and V1/V5 pass for the transferred production route. |
| GAP4 | A3, Q3, G3     | Syntax evidence does not establish semantic effects or sufficient host state. Proposed bounded semantic slice.                                                                                                                                                 | A declared model/profile and V2/V3/V6 evidence; host records remaining context gaps.                                                    |
| GAP5 | Q2, G4, S4     | Numeric budgets and performance thresholds lack measurements. Proposed qualification.                                                                                                                                                                          | Both consumer corpora measured under recorded conditions; maintainers agree applicable thresholds.                                      |
| GAP6 | Q4, R5, C5     | External serialization/persistence obligations not established. The maintainer's serialized-boundary answer, in the still-Proposed ADR 001, commits no public or persisted format; keep the first representation internal unless a consumer demonstrates need. | A reviewed concrete wire or persisted-data contract before publishing it.                                                               |
| GAP7 | Q5, G5         | Broader dialects and models exceed the qualified initial subset. Proposed deferral.                                                                                                                                                                            | A concrete consumer requirement and independent qualification; no implied initial support.                                              |

_Table 9: Actionable gaps and their progression conditions._

The repository maintainer resolves library choices with affected consumer
maintainers; this draft assigns no individual approval or completion claim. The
[roadmap](roadmap.md)
supplies review-sized work against these gaps. No Kumadori task replaces the
existing Netsuke migration tracker or certifies that an open Diapason PR has
merged.

PowerShell parsing, `cmd` semantics, broad interprocedural analysis, dynamic
model plugins, persistent evidence stores, and autonomous dependency discovery
need separate demand and qualification. Keep their extension points explicit
without building speculative infrastructure. PowerShell remains an active
Netsuke concern outside Kumadori's initial qualified implementation.

The next implementation plan can select a bounded qualification task after
review. It must record the accepted conformance basis, selected R/GAP/V IDs,
resource limits, exact commands, acceptance evidence, and stopping conditions.
An installed `execplans` skill/template was unavailable during this
documentation task; the
[documentation execution record](execplans/establish-design-foundations.md)
records that limitation. It is not a product implementation plan.

Refresh affected evidence after parser upgrades, consumer rebases, model or
snapshot changes, and releases that change compatibility obligations. If
implementation contradicts the accepted design, record the deviation and its
upstream/downstream impact before changing the claim. Acceptance of a document,
implementation, verification, release, deployment, and measured outcome remain
separate facts.

## References

[^1]: Kumadori
      [manifest](https://github.com/leynos/kumadori/blob/ce3f47ea3913fc97dc8be3169d95657551db1e20/Cargo.toml)
    and [crate root](https://github.com/leynos/kumadori/blob/ce3f47ea3913fc97dc8be3169d95657551db1e20/src/lib.rs).
[^2]: Netsuke
      [RFC 0036](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/docs/rfcs/rfc-0036-shell-parsing-and-verified-transformations.md)
    and [programme tracker #1104](https://github.com/leynos/netsuke/issues/1104).
[^3]: Diapason
      [shell-policy design](https://github.com/leynos/vtcode/blob/4a6c3d0a733ad801d7c624a6af9151d5dd93188c/docs/design/diapason-shell-policy-design.md)
    and [shell-policy RFC](https://github.com/leynos/vtcode/blob/4a6c3d0a733ad801d7c624a6af9151d5dd93188c/docs/rfcs/rfc-0001-diapason-shell-policy.md).
[^4]: Prototype
      [guide](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/README.md)
    and [manifest](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/Cargo.toml)
    at the inspected head of [open draft PR #372](https://github.com/leynos/vtcode/pull/372).
[^5]: [df12 documentation skills at `2aa5523`](https://github.com/leynos/df12-documentation-skills/tree/2aa55237cdb7c81b1056a15dffff36260d9a28bd/skills).
[^6]: Prototype
      [syntax graph](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/src/graph.rs),
    [legacy comparison](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/src/legacy.rs),
    and [result validation](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/src/units.rs).
[^7]: Prototype
      [worktree observation](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/src/worktree.rs)
    and [generation barrier](https://github.com/leynos/vtcode/blob/32a7ee70e764c5b6ef6338644ea320af995ff565/crates/codegen/diapason-policy/src/generation.rs).
[^8]: [Deadline scheduling PR #296](https://github.com/leynos/vtcode/pull/296),
    [restricted-worker issue #322](https://github.com/leynos/vtcode/issues/322),
    and [process-monitoring draft PR #348](https://github.com/leynos/vtcode/pull/348).
[^9]: [Brush upstream](https://github.com/reubeno/brush)
    and [`mvdan/sh` upstream](https://github.com/mvdan/sh).
[^10]: Netsuke
       [command resolution](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/src/ir/from_manifest/support/command_resolution.rs)
    and [command-list rendering](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/src/ninja_gen/command_list/mod.rs).
[^11]: Diapason
       [current shell snapshot](https://github.com/leynos/vtcode/blob/4a6c3d0a733ad801d7c624a6af9151d5dd93188c/crates/codegen/diapason-core/src/tools/shell_snapshot.rs).
[^12]: Netsuke
       [build graph](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/src/ir/graph/mod.rs)
    and [advisory shell scanner](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/src/lint/rules/shellscan/mod.rs).
[^13]: Netsuke
       [manifest-time command filters](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/src/stdlib/command/filters.rs)
    and [execution adapter](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/src/stdlib/command/execution.rs).
[^14]: Netsuke
       [structured-command ADR 0043](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/docs/adrs/adr-0043-consolidated-structured-command-execution-contract.md)
    and [roadmap](https://github.com/leynos/netsuke/blob/5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38/docs/roadmap.md).
