# Kumadori context and vocabulary

Status: Draft v0.1 for review. Date: 2026-12-14.

Audience: Kumadori maintainers, the engineers integrating Netsuke and Diapason,
and reviewers of the
[terms of reference](terms-of-reference.md), [technical design](kumadori-design.md),
and [roadmap](roadmap.md).

This document fixes the shared vocabulary and the domain boundaries that the
rest of the documentation set depends on. It carries no schedule, contract, or
approval of its own. Where another document defines a stricter rule for the
same term, that document governs the rule and this glossary governs the
meaning. Where a term is used differently by a consumer, the
[consumer differences](kumadori-design.md#12-consumer-differences) table
records the difference rather than flattening it.

## 1. Domain of practice

Kumadori sits between a shell's written form and the decisions an application
makes about it. The domain is the static analysis of shell source: reading a
programme as a shell would parse it, recording what the source structure
supports, and stating the limits of that knowledge. It is not the study of
build systems or of authorization policy, although two such systems are its
first consumers.

The field already has settled conventions that Kumadori inherits rather than
invents:

- Shell source is text that one named interpreter parses. Parsing is
  interpreter-specific, so an analysis claim names the interpreter and its
  dialect.
- A successful parse establishes syntax only. It does not establish what the
  programme will do when it runs.
- Understanding a shell programme fully requires knowing its runtime state,
  its external commands, and its environment. Any analysis short of executing
  it must therefore report what it cannot know.
- External command behaviour belongs to the operating system, not to the
  shell, and not to Kumadori.

These conventions are the reason the design separates syntax, semantics, and
execution rather than treating parser acceptance as understanding.

## 2. Why the vocabulary needs a fixed home

The terms of reference, the design, and the roadmap name the same concepts many
times. Consumers also use overlapping words for different things: a "policy" in
Diapason is not a Netsuke admission rule, and "provenance" means source origin
for Netsuke and observation origin for Diapason. Without one glossary, each
document drifts into its own shading of these words and reviewers re-litigate
meanings instead of substance.

The glossary below is therefore a contract of meaning, not a product feature.
It exists so that a requirement identifier, a verification obligation, or a
roadmap success criterion refers to the same thing wherever it appears. It does
not decide what Kumadori will build.

## 3. Ubiquitous language

These terms are authoritative for the document set. Each entry gives the
meaning used here and the boundary that meaning implies.

- **Shell programme:** The complete source unit the selected interpreter will
  parse, including any consumer-generated composition. It is the unit of
  analysis, not a fragment a consumer happens to hold.
- **Syntax graph:** Source structure and containment. Its edges show nesting
  and adjacency only; they make no execution or effect claim.
- **Semantic graph:** Calls, control relationships, values, and possible effects
  under a stated semantic profile and explicit assumptions. It is bounded by
  that profile.
- **Effect:** A possible observable action, such as reading or writing a path,
  creating a process, or changing shell state. An effect is a possibility
  within a profile, not a guarantee about a later run.
- **Provenance:** The origin and derivation of source, values, and observations.
  Integrity and confidentiality are separate dimensions of it.
- **Analysis context:** Caller-supplied facts about the intended shell, state,
  and observations, together with what remains unknown.
- **Coverage:** The constructs, claims, and regions the analyser accounts for
  under a named profile.
- **Opacity:** An explicit limit on understanding. An opaque operation can
  still be reachable and have known partial effects.
- **Admission:** A consumer decision that a particular transformation or
  execution route satisfies that consumer's requirements.
- **Observation:** A fact captured by a host, with identity and scope. It does
  not guarantee the state of a later execution.
- **Source stage:** One named form of the source text as it moves through
  analysis, such as the authored recipe, the marker-neutralized analysis
  source, or the emitted result. Stages are distinct identities, not variations
  of one string.
- **Evidence:** The validated report an analysis returns: what was established,
  what remained possible, what could not be modelled, and why. Evidence never
  carries permission.
- **Profile:** A named, versioned selection of supported dialect, constructs,
  and semantic models. A claim holds only within its profile.

_Table 1: Ubiquitous language and the boundary each term carries._

## 4. Relationships between the terms

The terms relate in one direction, and the direction is what keeps the design
honest:

1. A **shell programme** reaches analysis in one **source stage** at a time.
2. Parsing that stage yields a **syntax graph**.
3. Bounded interpretation of the syntax graph under a **profile**, using an
   **analysis context**, yields a **semantic graph** and a set of **effects**.
4. The analyser packages its findings, its **coverage**, its **opacity**, and
   its **provenance** as **evidence**.
5. A consumer applies its own **admission** to that evidence. The evidence
   informs the decision; it never makes it.

A **coverage** statement without an **opacity** statement is incomplete, and
**evidence** that omits either is not evidence in this sense. That pairing is
the vocabulary's central discipline.

## 5. Terms that risk confusion

These words are common in adjacent domains and are easy to misread here:

- **Policy** is reserved for a consumer's authorization or admission rules. It
  never names a Kumadori contract.
- **Provenance** does not mean "trustworthiness". It means origin and
  derivation; a consumer still decides whether a provenance is acceptable.
- **Complete** means accounted for within a profile, never "no effects exist".
- **Unknown** is a first-class result, distinct from absent and from empty.
  Analysis reports it; it does not resolve it silently.
- **Opaque** is not the same as **unsupported**. Opaque work can be reachable
  and partially described; unsupported work has no modelled meaning at all.

Each of these words would otherwise corrupt a requirement through its everyday
reading, so a reviewer who finds one used against this glossary should treat
the usage as a defect.

## 6. Maintenance

Revise this document when a term gains a stricter meaning, when a consumer
adopts a term with a documented difference, or when the design introduces a new
contract role that the glossary lacks. Preserve existing meanings where a
requirement or verification obligation cites them; a changed meaning must
update every citing document in the same change. Do not restate the design
here: this document fixes words, and the [design](kumadori-design.md) fixes
contracts.
