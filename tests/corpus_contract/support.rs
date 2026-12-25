//! Record constructors for building admissible manifests and mutations.
//!
//! These helpers build the record types in `records.rs` without a TOML parse,
//! so a test can derive one admissible manifest into any faulty shape without
//! writing a document. Every helper returns an owned record; none panics.

use crate::{
    model::{
        BaselineKind,
        CitationClass,
        Consumer,
        Dialect,
        EvidenceState,
        InputKind,
        ObservationKind,
        Relation,
        Requirement,
    },
    records::{
        Baseline,
        CaseRecord,
        Citation,
        InputListing,
        InputSpec,
        Observation,
        Owner,
        Waiver,
    },
};

/// A commit pin of forty lowercase hexadecimal digits used by fixtures.
pub(crate) const PIN_NETSUKE: &str = "707f8514710884918cbcc45b35799c61ea7da370";

/// A second commit pin for a draft-stack fixture.
pub(crate) const PIN_PROTOTYPE: &str = "32a7ee70e764c5b6ef6338644ea320af995ff565";

/// A third commit pin for a Diapason default-branch fixture.
pub(crate) const PIN_DIAPASON: &str = "a37de93a0ce319632f2090d45f39459f1c16cbd7";

/// Inspection date used by fixtures.
pub(crate) const INSPECTED: &str = "2026-12-24";

/// A code citation pointing at `path` lines `first..=last`.
pub(crate) fn code_citation(path: &str, first: i64, last: i64) -> Citation {
    Citation {
        class: CitationClass::Code,
        path: Some(path.to_owned()),
        reference: None,
        lines: Some([first, last]),
        document_status: None,
    }
}

/// A document citation pointing at `path` lines `first..=last` with a status.
pub(crate) fn document_citation(path: &str, first: i64, last: i64, status: &str) -> Citation {
    Citation {
        class: CitationClass::Document,
        path: Some(path.to_owned()),
        reference: None,
        lines: Some([first, last]),
        document_status: Some(status.to_owned()),
    }
}

/// A tracker citation naming an issue reference.
pub(crate) fn tracker_citation(reference: &str) -> Citation {
    Citation {
        class: CitationClass::Tracker,
        path: None,
        reference: Some(reference.to_owned()),
        lines: None,
        document_status: None,
    }
}

/// The repository spelling for a consumer.
pub(crate) fn repository_for(consumer: Consumer) -> &'static str {
    match consumer {
        Consumer::Netsuke => "leynos/netsuke",
        Consumer::Diapason => "leynos/vtcode",
    }
}

/// A baseline record for a commit kind.
pub(crate) fn commit_baseline(
    id: &str,
    consumer: Consumer,
    kind: BaselineKind,
    pin: &str,
) -> Baseline {
    Baseline {
        id: id.to_owned(),
        consumer,
        repository: repository_for(consumer).to_owned(),
        kind,
        pin: Some(pin.to_owned()),
        issue: None,
        retrieved: None,
        inspected: INSPECTED.to_owned(),
    }
}

/// A baseline record for a tracker.
pub(crate) fn tracker_baseline(id: &str, consumer: Consumer, _repository: &str) -> Baseline {
    Baseline {
        id: id.to_owned(),
        consumer,
        repository: repository_for(consumer).to_owned(),
        kind: BaselineKind::Tracker,
        pin: None,
        issue: Some(1104),
        retrieved: Some("2026-12-24T19:25:53Z".to_owned()),
        inspected: INSPECTED.to_owned(),
    }
}

/// A registered owner.
pub(crate) fn owner(id: &str, side: crate::model::OwnerSide) -> Owner {
    Owner {
        id: id.to_owned(),
        side,
        tracker: None,
    }
}

/// A shell-source input spec for `text`, and its listing entry.
pub(crate) fn shell_input(listing: &mut InputListing, file: &str, text: &str) -> InputSpec {
    let bytes = text.as_bytes().to_vec();
    let length = bytes.len();
    listing.insert(file.to_owned(), bytes);
    InputSpec {
        kind: InputKind::ShellSource,
        file: file.to_owned(),
        length,
        encoding: Some("utf-8".to_owned()),
        argument_count: None,
    }
}

/// A structured-invocation input spec for `text` with `argument_count`, and
/// its listing entry.
pub(crate) fn invocation_input(
    listing: &mut InputListing,
    file: &str,
    text: &str,
    argument_count: usize,
) -> InputSpec {
    let bytes = text.as_bytes().to_vec();
    let length = bytes.len();
    listing.insert(file.to_owned(), bytes);
    InputSpec {
        kind: InputKind::StructuredInvocation,
        file: file.to_owned(),
        length,
        encoding: Some("utf-8".to_owned()),
        argument_count: Some(argument_count),
    }
}

/// One argument-vector file with `count` UTF-8 arguments, each `arg<i>`.
pub(crate) fn invocation_text(count: usize) -> String {
    let mut text = String::new();
    for index in 0..count {
        text.push_str("[[argument]]\nencoding = \"utf-8\"\nvalue = \"arg");
        text.push_str(&index.to_string());
        text.push_str("\"\n\n");
    }
    text
}

/// A mutable bag of case fields, so a test names only what it changes.
pub(crate) struct CaseParts {
    /// Case identifier.
    pub(crate) id: String,
    /// Consumer.
    pub(crate) consumer: Consumer,
    /// Dialect.
    pub(crate) dialect: Dialect,
    /// Requirements.
    pub(crate) requirements: Vec<Requirement>,
    /// Baseline identifier.
    pub(crate) baseline: String,
    /// Declared state.
    pub(crate) evidence_state: EvidenceState,
    /// Relation.
    pub(crate) relation: Relation,
    /// Case owner.
    pub(crate) case_owner: String,
    /// Behaviour owner.
    pub(crate) behaviour_owner: String,
    /// Optional gap statement.
    pub(crate) gap: Option<String>,
    /// Primary citation.
    pub(crate) citation: Citation,
    /// Optional second citation.
    pub(crate) contract_citation: Option<Citation>,
    /// Input spec.
    pub(crate) input: InputSpec,
    /// Observation kind.
    pub(crate) observation_kind: ObservationKind,
    /// Observation statement.
    pub(crate) statement: String,
}

impl Default for CaseParts {
    fn default() -> Self {
        Self {
            id: "case".to_owned(),
            consumer: Consumer::Netsuke,
            dialect: Dialect::Posix,
            requirements: vec![Requirement::R1],
            baseline: "netsuke-main".to_owned(),
            evidence_state: EvidenceState::Implemented,
            relation: Relation::Mirrors,
            case_owner: "kumadori-maintainers".to_owned(),
            behaviour_owner: "netsuke-maintainers".to_owned(),
            gap: None,
            citation: code_citation("src/lib.rs", 1, 2),
            contract_citation: None,
            input: InputSpec {
                kind: InputKind::ShellSource,
                file: "cases/case.sh".to_owned(),
                length: 0,
                encoding: Some("utf-8".to_owned()),
                argument_count: None,
            },
            observation_kind: ObservationKind::SourceBytesPreserved,
            statement: "The observation is stated for the fixture.".to_owned(),
        }
    }
}

impl CaseParts {
    /// Finish into a case record.
    pub(crate) fn build(self) -> CaseRecord {
        CaseRecord {
            id: self.id,
            consumer: self.consumer,
            dialect: self.dialect,
            requirements: self.requirements,
            baseline: self.baseline,
            evidence_state: self.evidence_state,
            relation: self.relation,
            case_owner: self.case_owner,
            behaviour_owner: self.behaviour_owner,
            gap: self.gap,
            citation: self.citation,
            contract_citation: self.contract_citation,
            input: self.input,
            observation: Observation {
                kind: self.observation_kind,
                statement: self.statement,
            },
        }
    }
}

/// A case record for `consumer` covering `requirement`, tailored to satisfy
/// the rules against the standard baselines and owners.
pub(crate) fn standard_case(
    listing: &mut InputListing,
    id: &str,
    consumer: Consumer,
    requirement: Requirement,
) -> CaseRecord {
    let builder = standard_parts(consumer, requirement);
    let parts = CaseParts {
        id: id.to_owned(),
        ..builder
    };
    finish_case(parts, listing)
}

/// The standard parts for a consumer and requirement, without the identifier
/// or input file.
pub(crate) fn standard_parts(consumer: Consumer, requirement: Requirement) -> CaseParts {
    let shape = crate::support_shape::standard_shape(consumer, requirement);
    let (case_owner, behaviour_owner) = match consumer {
        Consumer::Netsuke => (
            "kumadori-maintainers".to_owned(),
            "netsuke-maintainers".to_owned(),
        ),
        Consumer::Diapason => (
            "kumadori-maintainers".to_owned(),
            "diapason-maintainers".to_owned(),
        ),
    };
    let gap = (shape.relation == Relation::GapAddressedByKumadori).then(|| {
        "Netsuke carries no lexical state between POSIX list entries; Kumadori supplies it."
            .to_owned()
    });
    let mut parts = CaseParts {
        consumer,
        dialect: shape.dialect,
        requirements: vec![requirement],
        baseline: shape.baseline.to_owned(),
        evidence_state: shape.state,
        relation: shape.relation,
        case_owner,
        behaviour_owner,
        gap,
        citation: shape.citation,
        observation_kind: shape.observation,
        ..CaseParts::default()
    };
    if parts.dialect == Dialect::StructuredInvocation {
        parts.input = InputSpec {
            kind: InputKind::StructuredInvocation,
            argument_count: Some(1),
            ..parts.input
        };
    }
    parts
}

/// Attach a fresh input file for `parts` and build the case.
pub(crate) fn finish_case(parts: CaseParts, listing: &mut InputListing) -> CaseRecord {
    let file = format!("cases/{}.{}", parts.id, input_extension(parts.input.kind));
    let input = match parts.input.kind {
        InputKind::ShellSource => shell_input(listing, &file, "# fixture\n"),
        InputKind::StructuredInvocation => {
            let count = parts.input.argument_count.unwrap_or(1);
            let text = invocation_text(count);
            invocation_input(listing, &file, &text, count)
        }
    };
    CaseRecord {
        input,
        ..parts.build()
    }
}

/// File extension for an input kind.
fn input_extension(kind: InputKind) -> &'static str {
    match kind {
        InputKind::ShellSource => "sh",
        InputKind::StructuredInvocation => "toml",
    }
}

/// A waiver record for `consumer` and `requirement`.
pub(crate) fn waiver(consumer: Consumer, requirement: Requirement) -> Waiver {
    Waiver {
        consumer,
        requirement,
        reason: "Automatic rewriting is a stated non-goal.".to_owned(),
        citation: document_citation(
            "docs/rfcs/rfc-0001-diapason-shell-policy.md",
            40,
            60,
            "Proposed",
        ),
    }
}

/// The standard owners every admissible manifest registers.
pub(crate) fn standard_owners() -> Vec<Owner> {
    vec![
        owner("kumadori-maintainers", crate::model::OwnerSide::Kumadori),
        owner("netsuke-maintainers", crate::model::OwnerSide::Consumer),
        owner("diapason-maintainers", crate::model::OwnerSide::Consumer),
    ]
}

/// The standard baselines an admissible manifest registers: one default
/// branch per consumer, an open pull request, a document baseline, and a
/// tracker baseline.
pub(crate) fn standard_baselines() -> Vec<Baseline> {
    vec![
        commit_baseline(
            "netsuke-main",
            Consumer::Netsuke,
            BaselineKind::DefaultBranch,
            PIN_NETSUKE,
        ),
        commit_baseline(
            "netsuke-rfc-0036",
            Consumer::Netsuke,
            BaselineKind::DefaultBranch,
            PIN_NETSUKE,
        ),
        commit_baseline(
            "diapason-main",
            Consumer::Diapason,
            BaselineKind::DefaultBranch,
            PIN_DIAPASON,
        ),
        commit_baseline(
            "diapason-prototype",
            Consumer::Diapason,
            BaselineKind::OpenPullRequest,
            PIN_PROTOTYPE,
        ),
        tracker_baseline("netsuke-tracker-1104", Consumer::Netsuke, "leynos/netsuke"),
    ]
}
