//! Record structs for the conformance corpus manifest and its in-memory inputs.
//!
//! These are the manifest's data records: baselines, owners, cases, waivers,
//! and the input listing. They are private to the `corpus_contract` target and
//! carry no behaviour beyond deserialization, which enforces `deny_unknown_fields`
//! so an unexpected key fails at load time.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::model::{
    BaselineKind,
    CitationClass,
    Consumer,
    Dialect,
    EvidenceState,
    InputKind,
    ObservationKind,
    OwnerSide,
    Relation,
    Requirement,
};

/// A registered owner of a case or behaviour.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Owner {
    /// Stable identifier used by `case_owner` and `behaviour_owner`.
    pub(crate) id: String,
    /// Which side the identifier belongs to.
    pub(crate) side: OwnerSide,
    /// Optional tracker reference where one exists.
    #[serde(default)]
    pub(crate) tracker: Option<String>,
}

/// A baseline: a pinned source a case citation points at.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Baseline {
    /// Stable identifier used by `case.baseline`.
    pub(crate) id: String,
    /// Consumer the baseline belongs to.
    pub(crate) consumer: Consumer,
    /// Repository spelling, `owner/name`.
    pub(crate) repository: String,
    /// Observation kind, which decides the evidence-state rule.
    pub(crate) kind: BaselineKind,
    /// Forty lowercase hexadecimal digits for commit kinds.
    #[serde(default)]
    pub(crate) pin: Option<String>,
    /// Issue number for a tracker baseline.
    #[serde(default)]
    pub(crate) issue: Option<i64>,
    /// RFC 3339 time a tracker body was retrieved.
    #[serde(default)]
    pub(crate) retrieved: Option<String>,
    /// Inspection date, `YYYY-MM-DD`.
    pub(crate) inspected: String,
}

/// A citation to consumer material, with no source text.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Citation {
    /// What kind of source is cited.
    pub(crate) class: CitationClass,
    /// Repository-relative path, required for `code` and `document`.
    #[serde(default)]
    pub(crate) path: Option<String>,
    /// Tracker reference, required for `tracker`.
    #[serde(default)]
    pub(crate) reference: Option<String>,
    /// Inclusive first and last line, required for `code` and `document`.
    #[serde(default)]
    pub(crate) lines: Option<[i64; 2]>,
    /// The cited document's own status line, verbatim.
    #[serde(default)]
    pub(crate) document_status: Option<String>,
}

/// A case's input declaration.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InputSpec {
    /// Which input shape the file holds.
    pub(crate) kind: InputKind,
    /// Path relative to the corpus directory, under `cases/`.
    pub(crate) file: String,
    /// Exact byte length of the file.
    pub(crate) length: usize,
    /// Encoding declaration; only `utf-8` is admitted for shell source.
    #[serde(default)]
    pub(crate) encoding: Option<String>,
    /// Number of arguments; required for structured invocations.
    #[serde(default)]
    pub(crate) argument_count: Option<usize>,
}

/// A case's expected observation.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Observation {
    /// Kind from the closed set in Table 4.
    pub(crate) kind: ObservationKind,
    /// One-sentence statement of what Kumadori would report.
    pub(crate) statement: String,
}

/// One consumer case in the corpus.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CaseRecord {
    /// Stable identifier, unique in the manifest.
    pub(crate) id: String,
    /// Consumer the case belongs to.
    pub(crate) consumer: Consumer,
    /// Dialect the case observes.
    pub(crate) dialect: Dialect,
    /// Requirements the observation may witness.
    pub(crate) requirements: Vec<Requirement>,
    /// Baseline identifier the citation resolves in.
    pub(crate) baseline: String,
    /// Declared evidence state, which must equal Table 3's derivation.
    pub(crate) evidence_state: EvidenceState,
    /// Factual relation to the consumer's cited source.
    pub(crate) relation: Relation,
    /// Registered owner of the case itself.
    pub(crate) case_owner: String,
    /// Registered owner of the consumer behaviour.
    pub(crate) behaviour_owner: String,
    /// What the consumer lacks, required only for a gap case.
    #[serde(default)]
    pub(crate) gap: Option<String>,
    /// Primary citation.
    pub(crate) citation: Citation,
    /// Second citation of the consumer's own document, for a divergence.
    #[serde(default)]
    pub(crate) contract_citation: Option<Citation>,
    /// Input file declaration.
    pub(crate) input: InputSpec,
    /// Expected observation.
    pub(crate) observation: Observation,
}

/// A cited waiver for a requirement a consumer has no case for.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Waiver {
    /// Consumer the waiver belongs to.
    pub(crate) consumer: Consumer,
    /// Requirement it waives.
    pub(crate) requirement: Requirement,
    /// Why no case exists.
    pub(crate) reason: String,
    /// Citation supporting the waiver.
    pub(crate) citation: Citation,
}

/// A loaded corpus manifest.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    /// Registered baselines.
    #[serde(default, rename = "baseline")]
    pub(crate) baselines: Vec<Baseline>,
    /// Registered owners.
    #[serde(default, rename = "owner")]
    pub(crate) owners: Vec<Owner>,
    /// Consumer cases.
    #[serde(default, rename = "case")]
    pub(crate) cases: Vec<CaseRecord>,
    /// Cited waivers.
    #[serde(default, rename = "waiver")]
    pub(crate) waivers: Vec<Waiver>,
}

/// An in-memory listing of input files, keyed by the path a case declares.
pub(crate) type InputListing = BTreeMap<String, Vec<u8>>;
