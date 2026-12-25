//! Preconditions that certain committed corpus inputs must satisfy.
//!
//! A case's observation is only witnessed if its input actually contains the
//! condition the statement describes. These checks read the committed bytes
//! and fail when a precondition is absent, so an input that drifts back to a
//! weaker example cannot pass on its metadata alone. Each check has a negative
//! control that lacks the condition and is rejected.

use crate::support_scenarios::committed_built;

/// The depth limit Netsuke's static `eval` analysis enforces: the seventeenth
/// nested `eval` reaches depth 16 and is reported unanalysable.
const EVAL_LIMIT: usize = 16;

/// A precondition one committed case's input must satisfy.
struct Precondition {
    /// The case whose input the check inspects.
    case_id: &'static str,
    /// What the input must contain for the observation to be witnessed.
    what: &'static str,
    /// The check over the input's UTF-8 text.
    holds: fn(&str) -> bool,
    /// Content that lacks the condition, proving the check is not vacuous.
    without: &'static str,
}

/// The preconditions the flagged observations require.
const PRECONDITIONS: &[Precondition] = &[
    Precondition {
        case_id: "netsuke-r4-eval-nesting",
        what: "more nested eval commands than the depth limit",
        holds: has_eval_nesting_at_limit,
        without: "eval 'eval \"printf %s hi\"'\n",
    },
    Precondition {
        case_id: "netsuke-r5-failure-attribution",
        what: "an entry that exits non-zero",
        holds: has_failing_entry,
        without: "printf '%s\\n' 'entry content'\n",
    },
    Precondition {
        case_id: "netsuke-r2-heredoc-delimiter",
        what: "Unicode whitespace inside an unquoted heredoc delimiter word and its terminator",
        holds: has_unicode_delimiter_whitespace,
        without: "cat <<'EOF'\nbody line\nEOF\n",
    },
    Precondition {
        case_id: "netsuke-r2-pending-heredoc",
        what: "a newline inside a quoted region",
        holds: has_newline_in_quoted_region,
        without: "printf '%s\\n' ok # comment\ncat <<'EOF'\nbody\nEOF\n",
    },
    Precondition {
        case_id: "netsuke-r2-pending-heredoc",
        what: "a newline inside a nested command-substitution region",
        holds: has_newline_in_nested_region,
        without: "printf '%s\\n' ok # comment\ncat <<'EOF'\nbody\nEOF\n",
    },
];

/// Whether `source` invokes `eval` more times than the analysis depth limit.
fn has_eval_nesting_at_limit(source: &str) -> bool {
    let evals = source
        .split_whitespace()
        .filter(|word| *word == "eval")
        .count();
    evals > EVAL_LIMIT
}

/// Whether `source` contains an `exit` with a non-zero status.
fn has_failing_entry(source: &str) -> bool {
    let words: Vec<&str> = source.split_whitespace().collect();
    words.iter().enumerate().any(|(index, word)| {
        *word == "exit"
            && words
                .get(index + 1)
                .is_some_and(|next| is_non_zero_status(next))
    })
}

/// Whether `word` is a decimal status other than zero, possibly trailing `;`.
fn is_non_zero_status(word: &str) -> bool {
    let digits = word.trim_end_matches(';');
    !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit()) && digits != "0"
}

/// Whether `ch` is whitespace that POSIX does not treat as a word separator.
fn is_unicode_whitespace(ch: char) -> bool { !ch.is_ascii() && ch.is_whitespace() }

/// Whether `source` declares a heredoc whose delimiter word holds Unicode
/// whitespace and later terminates that body with the same word.
fn has_unicode_delimiter_whitespace(source: &str) -> bool {
    source.lines().any(|line| {
        delimiter_after_operator(line)
            .is_some_and(|delimiter| has_terminator_after(source, line, delimiter))
    })
}

/// The delimiter word after `<<` on `line` when that word holds Unicode
/// whitespace. An ASCII space ends the word, as the shell's tokenizer does.
fn delimiter_after_operator(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once("<<")?;
    let end = rest
        .find(|ch: char| ch.is_ascii() && ch.is_whitespace())
        .unwrap_or(rest.len());
    let delimiter = rest.get(..end)?;
    delimiter
        .chars()
        .any(is_unicode_whitespace)
        .then_some(delimiter)
}

/// Whether any line after the one containing `delimiter` equals it.
fn has_terminator_after(source: &str, declaration: &str, delimiter: &str) -> bool {
    let mut seen_declaration = false;
    source.lines().any(|line| {
        if line == declaration {
            seen_declaration = true;
            return false;
        }
        seen_declaration && line == delimiter
    })
}

/// Whether `source` opens a single or double quote and reaches a newline
/// before closing it.
fn has_newline_in_quoted_region(source: &str) -> bool {
    let mut quote: Option<char> = None;
    for ch in source.chars() {
        quote = next_quote_state(quote, ch);
        if quote.is_some() && ch == '\n' {
            return true;
        }
    }
    false
}

/// The quote state after reading `ch`; a backslash inside double quotes skips
/// the escaped character conservatively by leaving state unchanged.
fn next_quote_state(quote: Option<char>, ch: char) -> Option<char> {
    match (quote, ch) {
        (None, '\'' | '"') => Some(ch),
        (Some(open), c) if c == open => None,
        _ => quote,
    }
}

/// Whether `source` opens a `$(` region and reaches a newline before its `)`.
fn has_newline_in_nested_region(source: &str) -> bool {
    source.match_indices("$(").any(|(index, _)| {
        source
            .get(index + 2..)
            .and_then(|rest| rest.split_once(')'))
            .is_some_and(|(body, _)| body.contains('\n'))
    })
}

#[test]
fn the_committed_inputs_hold_their_stated_preconditions() {
    let built = committed_built().expect("the committed corpus must load");
    for precondition in PRECONDITIONS {
        let case = built
            .manifest
            .cases
            .iter()
            .find(|case| case.id == precondition.case_id)
            .unwrap_or_else(|| panic!("the corpus must carry case {}", precondition.case_id));
        let bytes = built
            .inputs
            .get(&case.input.file)
            .unwrap_or_else(|| panic!("case {} must list its input", precondition.case_id));
        let text = std::str::from_utf8(bytes).expect("a shell-source input must be UTF-8");
        assert!(
            (precondition.holds)(text),
            "case {} must contain {} for its observation to be witnessed; input was {text:?}",
            precondition.case_id,
            precondition.what
        );
    }
}

#[test]
fn each_precondition_rejects_content_that_lacks_it() {
    for precondition in PRECONDITIONS {
        assert!(
            !(precondition.holds)(precondition.without),
            "the precondition for {} ({}) must reject content without it",
            precondition.case_id,
            precondition.what
        );
    }
}
