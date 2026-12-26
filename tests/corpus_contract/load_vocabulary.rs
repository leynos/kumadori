//! Closed-vocabulary classification for load errors.
//!
//! `serde` reports an unknown enumeration value by naming the rejected text
//! and listing the expected variants. Echoing the rejected text back would
//! copy arbitrary manifest text, which may hold a protected value, into a
//! diagnostic. This module recovers only which closed vocabulary rejected the
//! value by matching the first variant spelling `serde` lists; the rejected
//! text is never stored or rendered.

/// A closed enumeration the manifest vocabulary admits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vocabulary {
    /// The set of observation kinds a case may declare.
    ObservationKind,
    /// The relation between an observation and its cited source.
    Relation,
    /// The shell dialect a case observes.
    Dialect,
    /// The evidence state a case declares.
    EvidenceState,
    /// The class of a citation.
    CitationClass,
    /// The kind of a registered baseline.
    BaselineKind,
    /// The shape of a case input.
    InputKind,
    /// The side that owns a registered owner identifier.
    OwnerSide,
    /// A design requirement R1 to R7.
    Requirement,
    /// A consumer a case can belong to.
    Consumer,
}

impl Vocabulary {
    /// Short spelling used in rendered load errors.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::ObservationKind => "observation kind",
            Self::Relation => "relation",
            Self::Dialect => "dialect",
            Self::EvidenceState => "evidence state",
            Self::CitationClass => "citation class",
            Self::BaselineKind => "baseline kind",
            Self::InputKind => "input kind",
            Self::OwnerSide => "owner side",
            Self::Requirement => "requirement",
            Self::Consumer => "consumer",
        }
    }
}

impl std::fmt::Display for Vocabulary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The first variant spelling `serde` lists for each vocabulary, which
/// identifies the closed set a rejected value came from. The real deserializer
/// tests parse an unlisted value for every field and check the classification.
const FIRST_SPELLINGS: &[(&str, Vocabulary)] = &[
    ("source-bytes-preserved", Vocabulary::ObservationKind),
    ("mirrors", Vocabulary::Relation),
    ("posix", Vocabulary::Dialect),
    ("implemented", Vocabulary::EvidenceState),
    ("code", Vocabulary::CitationClass),
    ("default-branch", Vocabulary::BaselineKind),
    ("shell-source", Vocabulary::InputKind),
    ("kumadori", Vocabulary::OwnerSide),
    ("R1", Vocabulary::Requirement),
    ("netsuke", Vocabulary::Consumer),
];

/// Classify an unknown-variant message as the vocabulary it came from, or
/// `None` when no known vocabulary lists the expected spellings.
pub(crate) fn classify(message: &str) -> Option<Vocabulary> {
    if !message.starts_with("unknown variant `") {
        return None;
    }
    let first = first_expected_name(message)?;
    FIRST_SPELLINGS
        .iter()
        .find_map(|(spelling, vocabulary)| (*spelling == first).then_some(*vocabulary))
}

/// The first backticked name listed after `expected` in a `serde` message.
/// The delimiter is taken from the end so a rejected value containing
/// `expected ` cannot supply the list's first name instead.
fn first_expected_name(message: &str) -> Option<&str> {
    let (_, expected) = message.rsplit_once(", expected ")?;
    let (_, after_open) = expected.split_once('`')?;
    let (name, _) = after_open.split_once('`')?;
    Some(name)
}
