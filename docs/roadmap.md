# Kumadori roadmap

This proposed roadmap translates the [technical design](kumadori-design.md) and
[terms of reference](terms-of-reference.md)
into an evidence-led delivery sequence. Goals, Ideas, Steps, and Tasks (GIST)
provide the structure: each phase tests an idea, each step answers a delivery
question, and each task defines a reviewable increment. The roadmap promises no
dates or release versions. All tasks remain open; documentation acceptance does
not establish implementation completion.

The
[analysis and policy boundary ADR](adrs/adr-0001-analysis-policy-boundary.md)
records the proposed ownership boundary. Requirements R1–R7 and verification
obligations V1–V8 retain the identifiers defined in design §§2 and 11. Every
development task includes its relevant unit, behavioural, property, and proof
work; dedicated end-to-end tasks cover interactions that cross those units.

Phase numbers order the learning, not every consumer release. Netsuke
diagnostics, Netsuke transformations, and Diapason evidence have separate
adoption gates. Netsuke's existing
[shell harmonization tracker #1104](https://github.com/leynos/netsuke/issues/1104)
retains ownership of its cross-repository integration work. Kumadori supplies
contracts, candidate adapters, and evidence without replacing that programme or
Diapason's policy roadmap.

| Goal                                           | Delivery evidence                                                                    |
| ---------------------------------------------- | ------------------------------------------------------------------------------------ |
| G1: Shared reuse                               | Phases 1, 2, and 3 establish one core consumed through two independent adapters.     |
| G2: Source fidelity and transformations        | Phases 2 and 4 preserve source provenance and qualify ordered edits.                 |
| G3: Uncertainty separate from policy           | Phases 1 and 3 keep analysis coverage distinct from authorization.                   |
| G4: Bounded analysis without execution effects | Phases 1–3 establish explicit inputs, limits, and uncertainty outcomes.              |
| G5: Adoption evidence                          | Phases 2–5 record consumer-specific compatibility, performance, and migration gates. |

_Table 1: Terms-of-reference goals and their principal roadmap evidence._

## 1. Qualify shared contracts against both consumers

Idea: if the same source and evidence contracts accommodate Netsuke's recipe
contexts and Diapason's execution context, a small shared library can replace
duplicated analysis without acquiring either application's policy. The idea
fails if an adapter must discard material provenance, invent complete state, or
import the other consumer's runtime to express its request.

The exit gate requires a reviewed boundary, a qualified parser configuration,
and representative inputs from both consumers. The existing Diapason prototype
provides implementation evidence; its opaque syntax graph does not establish
semantic analysis coverage.

### 1.1. Establish the consumer contracts and reuse boundary

This step identifies what the common API must preserve and which existing
components should supply it. Its result constrains parser qualification and
prevents extraction from silently moving authorization into Kumadori. See
[design](kumadori-design.md) §§1–3 and 9.

- [ ] 1.1.1. Record pinned consumer baselines and a shared conformance corpus.
  - See [design](kumadori-design.md) §§1, 2, 9, and 11 (V1 and V8).
  - Success: every R1–R7 requirement maps to a consumer case, source revision,
    expected observation, and owner; implemented, proposed, and draft-stack
    behaviour remain distinguishable.
- [ ] 1.1.2. Ratify the analysis ownership and dependency boundary.
  - Requires 1.1.1. See [design](kumadori-design.md) §§3 and 12, and
    [ADR 001](adrs/adr-0001-analysis-policy-boundary.md).
  - Success: the accepted decision records reuse candidates, exclusions, and
    whether a serialized boundary is needed; the core requires neither
    Regorus, Diapason runtime services, nor Ninja, and returns no authority.

### 1.2. Qualify syntax, source coordinates, and packaging

This step determines whether the parser and compiler choices preserve both
consumers' contracts. Its findings select the supported dialect profile and the
smallest practical library boundary. See [design](kumadori-design.md) §§3, 4,
10, and 12.

- [ ] 1.2.1. Publish the parser and toolchain qualification matrix.
  - Requires 1.1.1. See [design](kumadori-design.md) §§4, 10, and 11 (V1).
  - Success: the resolved Brush version, features, licence, dialect options,
    coordinate behaviour, and compiler requirements have reproducible corpus
    results; complete consumption and recovery reporting are explicit, and
    unsupported combinations remain explicit adoption blockers.
- [ ] 1.2.2. Implement distinct source stages and checked coordinate mappings.
  - Requires 1.2.1. See [design](kumadori-design.md) §§4 and 11 (V1).
  - Recheck the selected parser version against the
    [source qualification](coordinate-qualification.md) witnesses. Measure
    real endpoint density and integrated analysis costs before choosing an
    index for either consumer.
  - Success: authored, analysis, and emitted documents cannot be confused;
    Unicode and changed-length mappings preserve validated byte boundaries,
    document identity, ordered regions, and original-source provenance.
    Structured invocations preserve empty arguments and lossless native values
    without a shell round trip or invented source spans.
- [ ] 1.2.3. Establish the minimal library build and consumer contract harness.
  - Requires 1.1.2 and 1.2.1. See [design](kumadori-design.md) §§3, 10,
    and 11 (V4 and V8).
  - Success: both consumer harnesses compile against their declared compiler
    and feature profiles; dependency checks confirm the agreed boundary, and
    parser changes rerun the same qualification corpus.

## 2. Explain Netsuke recipe contexts before replacing admission

Idea: if Kumadori can explain insertion contexts in the complete recipe that
the shell will parse, Netsuke can obtain useful diagnostics before migrating
interpolation authority. The idea fails if marker roles depend on substituted
values, composed fragments lose their origins, or an incomplete parse appears
as authoritative success.

This slice delivers inspectable source facts through a Netsuke adapter. Netsuke
retains template evaluation, insertion policy, interpreter selection, build
graph identity, and execution. PowerShell inputs receive an explicit
unsupported or separately qualified result; POSIX/Bash evidence does not
qualify PowerShell.

### 2.1. Produce bounded source-context facts for completed recipes

This step answers whether source-preserving parsing can identify recipe
contexts without duplicating a consumer's template grammar. The result supplies
diagnostics and later transformation preconditions. See
[design](kumadori-design.md) §§4–7.

- [ ] 2.1.1. Adapt the qualified parser into bounded syntax evidence.
  - Requires 1.2.2 and 1.2.3. See [design](kumadori-design.md) §§4, 5, 7, 10,
    and 11 (V1, V2, V4, and V7).
  - Success: nodes retain spans and compound structure; malformed,
    unsupported, cancelled, and resource-exhausted inputs produce distinct
    outcomes without a permissive scanner fallback or execution effects.
    Strict claims require full consumption without error/missing nodes;
    whole-result validation and bounded redacted projections reject missing
    coverage and exclude benign secret canaries before diagnostic adoption.
- [ ] 2.1.2. Report caller-supplied source regions and their syntactic roles.
  - Requires 2.1.1. See [design](kumadori-design.md) §§4, 5, and 11 (V1).
  - Success: every marker region maps to its analysis-source role and original
    extent; argument, fragment, command, assignment, redirection, pattern,
    arithmetic, and delimiter contexts remain distinguishable. Both parser
    paths use marker-neutralized source; emitted reparsing cannot alter the
    occurrence set, roles, or extents.
- [ ] 2.1.3. Preserve provenance across fragments and generated wrappers.
  - Requires 2.1.2. See [design](kumadori-design.md) §§4 and 11 (V1).
  - Success: whole-source parsing distinguishes shared and isolated command
    lists; wrapper and fragment spans map back to their origins, and missing
    or binding-dependent mappings prevent authoritative classification.

### 2.2. Make the diagnostic slice useful in Netsuke

This step tests the source contract at a real consumer boundary. Its results
identify the first interpolation route eligible for later migration under
Netsuke's existing programme. See [design](kumadori-design.md) §§9–11.

- [ ] 2.2.1. Deliver a Netsuke recipe-context adapter and diagnostic example.
  - Requires 2.1.3. See [design](kumadori-design.md) §§7, 9, and 11 (V8).
  - Success: the adapter reports stable source locations and completeness for
    scalar recipes, scripts, and composed lists; it leaves current admission,
    rendering, and execution decisions with Netsuke.
- [ ] 2.2.2. Qualify the recipe-context integration matrix.
  - Requires 2.2.1. See [design](kumadori-design.md) §§9–11 (V1 and V8).
  - Success: end-to-end cases cross dialect profile, recipe form, composition
    mode, Unicode, comments, and here-documents; every difference from the
    pinned baseline has an explanation and an owning integration issue.
- [ ] 2.2.3. Publish the diagnostic profile and measured resource envelope.
  - Requires 2.2.2. See [design](kumadori-design.md) §§7, 10, and 12.
  - Success: the guide records supported contexts, incomplete outcomes,
    cold/warm latency, peak memory, logical budgets, and measurement conditions
    against the agreed consumer limits; results justify adoption or narrowing.

## 3. Explain bounded shell effects for Diapason

Idea: if pure interpretation preserves possible effects and explains its lost
precision, Diapason can consume richer evidence without treating parser success
as permission. The idea fails when a supported fixture exhibits an omitted
effect, unknown state reduces the possible-effect set, or analysis requires
executing candidate code to discover its meaning.

This phase depends on the shared syntax contracts, not on completion of
Netsuke's rollout. Diapason continues to own policy evaluation, review,
generation state, worker isolation, and final dispatch enforcement.

### 3.1. Interpret a declared subset without hiding uncertainty

This step determines which shell constructs can produce useful semantic
evidence within explicit bounds. Its results define the initial supported
profile; unsupported constructs remain visible and opaque. See
[design](kumadori-design.md) §§5, 6, and 10.

- [ ] 3.1.1. Accept explicit shell state and bounded snapshot observations.
  - Requires 2.1.1. See [design](kumadori-design.md) §§6, 7, and 11
    (V3, V4, and V6).
  - Success: analysis uses supplied dialect, environment, working directory,
    and state provenance; known present, known absent, and unknown remain
    distinct, and every consulted observation, including negative observations,
    appears in the dependency manifest.
- [ ] 3.1.2. Implement scalar values and supported expansion semantics.
  - Requires 3.1.1. See [design](kumadori-design.md) §§5, 6, and 11 (V3).
  - Success: concrete values, bounded alternatives, symbolic values, and
    unknown values preserve origins and labels; widening records its reason
    and cannot erase possible effects or confidentiality obligations.
- [ ] 3.1.3. Record command, redirection, descriptor, and environment effects.
  - Requires 3.1.2. See [design](kumadori-design.md) §§5, 6, and 11
    (V2–V4).
  - Success: supported calls preserve argv structure and available executable
    evidence; redirection-only requests retain their effects, and unknown
    external behaviour remains opaque without command-name purity claims.
- [ ] 3.1.4. Preserve feasible conditional and pipeline effects.
  - Requires 3.1.3. See [design](kumadori-design.md) §§5, 6, and 11 (V3).
  - Success: sequence, conditional, pipeline, negation, and subshell fixtures
    distinguish syntax adjacency from semantic edges; unknown status retains
    both feasible branches and joins their shell states as well as effects.
    Unmodelled shell-option, trap, and asynchronous behaviour remains explicit.
- [ ] 3.1.5. Bound loop interpretation and preserve unresolved continuations.
  - Requires 3.1.4. See [design](kumadori-design.md) §§6, 10, and 11 (V3).
  - Success: exhausted iteration or state bounds retain accumulated effects
    and a reachable opaque continuation; smaller budgets cannot produce a
    stronger completeness claim.
- [ ] 3.1.6. Represent function calls and unsupported dynamic behaviour.
  - Requires 3.1.5. See [design](kumadori-design.md) §§5, 6, and 11 (V3).
  - Success: supported calls retain definition and invocation provenance;
    unknown definitions, recursion exhaustion, dynamic re-entry, traps, and
    asynchronous work remain explicit without asserting that definitions run.

### 3.2. Deliver validated evidence and explanations to Diapason

This step tests whether a policy consumer can distinguish reliable facts from
uncertainty while retaining confidential data boundaries. Its outcome governs
evidence adoption; it does not authorize a new execution route. See
[design](kumadori-design.md) §§7 and 9.

- [ ] 3.2.1. Extend syntax-result validation to semantic evidence.
  - Requires 3.1.6. See [design](kumadori-design.md) §§7 and 11 (V7).
  - Success: the validator from 2.1.1 also checks semantic references, value
    encodings, dependencies, and coverage; any required transport validates its
    schema, and explanations preserve reasons without exposing secret canaries.
- [ ] 3.2.2. Expose dependency identities for analysis cache validation.
  - Requires 3.2.1. See [design](kumadori-design.md) §§7 and 11 (V6).
  - Success: changing source, state, parser/model profile, or any consulted
    observation invalidates the relevant result; the cache contract carries
    no policy approval, live reservation, or dispatch authority. Requested
    claims and logical limits participate in reuse, and appearance after a
    known absence invalidates affected evidence.
- [ ] 3.2.3. Deliver a Diapason adapter for the qualified evidence profile.
  - Requires 3.2.1 and 3.2.2. See [design](kumadori-design.md) §§3, 9,
    and 11 (V8).
  - Success: the existing host receives typed effects, coverage, dependencies,
    and reasons; opaque effects survive projection, and unavailable evidence
    cannot become an implicit grant or a completed empty graph.

### 3.3. Qualify the complete evidence path

This step answers whether the supported profile holds at the integration
boundary, including resource pressure and redaction. It determines which
capabilities can graduate and which must remain diagnostic-only. See
[design](kumadori-design.md) §§10 and 11.

- [ ] 3.3.1. Deliver the Diapason evidence integration and reference corpus.
  - Requires 3.2.3. See [design](kumadori-design.md) §§9–11 (V2–V4 and V8).
  - Success: generated bounded fixtures and controlled reference observations
    reveal no known omitted effect in the declared subset; state uncertainty,
    exhaustion, cancellation, and unsupported constructs remain visible.
- [ ] 3.3.2. Qualify privacy and resource limits across the host boundary.
  - Requires 3.3.1. See [design](kumadori-design.md) §§7, 10, and 11 (V7).
  - Success: end-to-end canaries stay out of explanations and routine events;
    host checks cover deadline failure and cleanup separately from logical
    budgets, with instrumentation and contention recorded in measurements.

## 4. Preserve Netsuke source through ordered transformations

Idea: if narrowly specified edits preserve untouched bytes and carry explicit
obligations across source stages, Netsuke can replace duplicated transformation
mechanisms without granting an AST printer control of recipe formatting. The
idea fails when edits overlap, marker provenance changes with bound values, or
passing a parser check conceals a change in argument cardinality.

This phase requires the Netsuke diagnostic contract, not Diapason's effect
models. Netsuke chooses admissible insertion roles and encoding policy;
Kumadori supplies qualified pure encoding kernels, edit validation, provenance,
and composition mechanisms.

### 4.1. Establish production edit invariants

This step tests whether the transformation kernel can state and preserve its
contract independently of shell execution. Its results support one narrow
Netsuke migration before broader recipe forms. See [design](kumadori-design.md)
§§4, 8, and 11.

- [ ] 4.1.1. Implement ordered source edits bound to a document revision.
  - Requires 2.2.2. See [design](kumadori-design.md) §§8 and 11 (V5).
  - Success: stale revisions, overlaps, invalid boundaries, and output-size
    overflow reject before producing output; accepted edits preserve every
    untouched byte and their specified order under generated operation sets.
- [ ] 4.1.2. Carry insertion dispositions and transformation obligations.
  - Requires 4.1.1. See [design](kumadori-design.md) §§4, 8, and 11 (V5).
  - Success: each marker has exactly one host-selected disposition; whole-word
    cardinality and fragment composition remain distinct, and missing
    provenance or unsupported admission contexts prevent transformation.
    The candidate Netsuke route rejects marker-derived heredoc delimiters and
    preserves protected bodies; baseline compatibility changes stay explicit.
- [ ] 4.1.3. Compose edits with checked mappings and preservation evidence.
  - Requires 4.1.2. See [design](kumadori-design.md) §§8 and 11 (V5).
  - Success: composition preserves cumulative offsets, retained regions, and
    obligations; production-kernel properties and selected proofs state their
    bounds, independent specification, refinement, and remaining assumptions.
- [ ] 4.1.4. Qualify one context-specific encoding kernel for shared reuse.
  - Requires 4.1.3. See [design](kumadori-design.md) §§3, 8, and 11 (V5).
  - Success: the extracted kernel preserves its declared value domain and
    argument boundary under the applicable Netsuke contract; consumer code
    retains encoding selection, path binding, admission, and transport.

### 4.2. Qualify a narrow Netsuke transformation route

This step answers whether the reusable kernel preserves observable recipe
behaviour across the consumer's encoding and transport boundaries. The result
informs adoption issues in Netsuke's existing harmonization programme. See
[design](kumadori-design.md) §§8 and 9.

- [ ] 4.2.1. Deliver a candidate adapter for one admitted POSIX/Bash route.
  - Requires 4.1.4. See [design](kumadori-design.md) §§8, 9, and 11 (V8).
  - Success: the adapter retains Netsuke's marker identities, admission policy,
    encoding selection, interpreter binding, and build action identity;
    comparison mode classifies every difference before any authority changes.
- [ ] 4.2.2. Qualify transformation and transport combinations for that route.
  - Requires 4.2.1. See [design](kumadori-design.md) §§8, 9, and 11 (V5 and V8).
  - Success: applicable scalar/script, shared/isolated list, Unicode, and
    direct/response-file cases preserve source and argument contracts through
    the actual consumer boundary; unqualified routes remain excluded.

## 5. Adopt qualified capabilities through independent consumer gates

Idea: if both consumers can adopt the same library through explicit capability
profiles, shared maintenance can reduce duplication without coupling their
policy or release schedules. The idea fails if one adapter requires hidden host
state, a consumer cutover lacks matching evidence, or the common API forces
unrelated behaviour changes.

This phase records adoption and distribution evidence. Netsuke may adopt
diagnostics before transformations; Diapason may adopt evidence while its
existing authorization remains authoritative. A library release advertises only
the capabilities that passed their own gates, and neither consumer must finish
its wider migration before the other can proceed.

### 5.1. Hand off each consumer migration with its evidence

This step identifies the precise integration route and remaining consumer-owned
work. Its outcome permits narrowly scoped cutovers and retirement of duplicated
logic under each repository's existing tracker. See
[design](kumadori-design.md) §§9 and 12.

- [ ] 5.1.1. Publish the Netsuke diagnostic adoption package.
  - Requires 2.2.3. See [design](kumadori-design.md) §§9 and 12.
  - Success: a pinned adapter example, compatibility report, and issue mapping
    identify the diagnostic route, fallback behaviour, and owning work under
    Netsuke #1104; no transformation or execution coverage is implied.
- [ ] 5.1.2. Publish the Netsuke transformation adoption package.
  - Requires 4.2.2. See [design](kumadori-design.md) §§8, 9, and 12.
  - Success: the named route has production-kernel evidence, retained regression
    origins, and an approved consumer cutover/rollback plan; the harmonization
    register identifies precisely which duplicate mechanisms can retire.
    Production transfer requires applicable SP-07/SP-08 and proof-policy
    evidence, including production, caller, refinement, and transport links.
- [ ] 5.1.3. Publish the Diapason evidence adoption package.
  - Requires 3.3.2. See [design](kumadori-design.md) §§9 and 12.
  - Success: the pinned profile and adapter identify remaining state capture,
    policy, review, isolation, and dispatch responsibilities; comparison
    evidence changes no authorization until Diapason's own route gates pass.

### 5.2. Release only capabilities supported by consumer evidence

This step determines the distributable contract and its support limits. Its
result supplies library consumers with reproducible examples and a clear
upgrade boundary. See [design](kumadori-design.md) §§2, 10, and 12.

- [ ] 5.2.1. Qualify each release capability against its consumer evidence.
  - Requires the applicable adoption package: 5.1.1, 5.1.2, or 5.1.3.
    See [design](kumadori-design.md) §§2, 10, and 11 (V8).
  - Success: both contract harnesses build against the declared package and
    compiler matrix, and each included capability passes its own corpus;
    packaging adds no policy engine or consumer-specific runtime dependency.
- [ ] 5.2.2. Publish the supported profile, migration guide, and evidence index.
  - Requires 5.2.1. See [design](kumadori-design.md) §§1, 10, and 12.
  - Success: documentation names supported inputs, opaque behaviour, budget
    defaults, compatibility rules, and measured limits; every claim links to
    its evidence and excludes guarantees for arbitrary Bash or external tools.

## 6. Evaluate extensions after the initial profiles qualify

Idea: if the initial profiles have stable source and uncertainty contracts,
additional dialects and semantic models can compete on demonstrated consumer
value. An extension fails its gate when it weakens those contracts or adds a
dependency that neither initial consumer can justify.

These extensions do not block the initial profiles. Each needs a separate
capability decision and evidence before joining a published support claim.

### 6.1. Qualify additional dialects without a permissive fallback

This step asks which additional dialect has enough consumer demand and parser
evidence to justify support. Its outcome may retain explicit unsupported
behaviour. See [design](kumadori-design.md) §§4 and 12.

- [ ] 6.1.1. Qualify PowerShell against version-matched parser evidence.
  - Requires 5.2.2. See [design](kumadori-design.md) §§4, 11 (V1), and 12.
  - Success: UTF-16/source-byte conversion, parse-error handling, composition,
    and available evidence have a declared version matrix; missing evidence
    cannot pass, and a fixed parse-only helper receives source as data.
    Windows PowerShell 5.1 and supported `pwsh` versions have separate rows;
    parser errors fail even with an AST, and native argument preservation
    requires evidence distinct from cmdlet/function behaviour.
- [ ] 6.1.2. Record an adoption decision for any further shell dialect.
  - Requires 5.2.2. See [design](kumadori-design.md) §§4 and 12.
  - Success: the decision includes a consumer, bounded parser, provenance
    corpus, uncertainty profile, and maintenance cost, or records deferral.

### 6.2. Add semantic models only within explicit assumptions

This step asks whether richer analysis reduces useful uncertainty without
claiming behaviour that cannot be justified. Its outcome selects individually
qualified models and retains opaque behaviour elsewhere. See
[design](kumadori-design.md) §§6 and 12.

- [ ] 6.2.1. Qualify one demand-led external-command summary.
  - Requires 5.2.2. See [design](kumadori-design.md) §§6, 11 (V3), and 12.
  - Success: the summary states executable identity, configuration, environment,
    and dependency assumptions; observations outside that envelope remain
    opaque, and no command-name allowlist enters the common API.
- [ ] 6.2.2. Qualify one additional dynamic-state construct.
  - Requires 5.2.2. See [design](kumadori-design.md) §§6, 10, and 12.
  - Success: the selected construct has a bounded semantic model and consumer
    evidence; unresolved startup, sourcing, trap, or asynchronous effects stay
    explicit, with no execution of submitted code during analysis.
