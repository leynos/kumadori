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

/// Shell source text, read as lines or words by the precondition checks.
#[derive(Clone, Copy)]
struct Source<'a>(&'a str);

/// One source line, the unit a heredoc delimiter search compares.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Line<'a>(&'a str);

/// Whether one command segment has a chain of `eval` words deeper than the
/// limit.
fn has_eval_nesting_at_limit(source: Source<'_>) -> bool {
    source
        .0
        .lines()
        .any(|line| longest_eval_chain(line) > EVAL_LIMIT)
}

/// The longest chain of `eval` words beginning a command segment on `line`.
///
/// A `#` that starts a word begins a comment, and `;`, `&`, and `|` separate
/// commands only outside quotes, so quoted text and comments are not chains.
fn longest_eval_chain(line: &str) -> usize {
    unquoted_segments(uncommented(line))
        .into_iter()
        .map(|segment| {
            segment
                .split_whitespace()
                .take_while(|word| *word == "eval")
                .count()
        })
        .max()
        .unwrap_or(0)
}

/// `line` without a `#` comment that starts a word outside quotes.
fn uncommented(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut at_word_start = true;
    for (index, ch) in line.char_indices() {
        if starts_comment(quote, at_word_start, ch) {
            return line.get(..index).unwrap_or("");
        }
        at_word_start = begins_word(quote, ch);
        quote = next_quote_state(quote, ch);
    }
    line
}

/// Whether `ch` opens a `#` comment outside quotes at a word boundary.
fn starts_comment(quote: Option<char>, at_word_start: bool, ch: char) -> bool {
    quote.is_none() && at_word_start && ch == '#'
}

/// Whether the next character after `ch` starts a word outside quotes.
fn begins_word(quote: Option<char>, ch: char) -> bool {
    quote.is_none() && (ch.is_whitespace() || matches!(ch, ';' | '&' | '|'))
}

/// The parts of `line` separated by `;`, `&`, and `|` outside quotes.
fn unquoted_segments(line: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut quote: Option<char> = None;
    let mut start = 0;
    for (index, ch) in line.char_indices() {
        if quote.is_none() && matches!(ch, ';' | '&' | '|') {
            segments.extend(line.get(start..index));
            start = index + ch.len_utf8();
        } else {
            quote = next_quote_state(quote, ch);
        }
    }
    segments.push(line.get(start..).unwrap_or(""));
    segments
}

/// Whether the source contains an `exit` with a non-zero status.
fn has_failing_entry(source: Source<'_>) -> bool {
    let words: Vec<&str> = source.0.split_whitespace().collect();
    words.iter().enumerate().any(|(index, word)| {
        *word == "exit" && words.get(index + 1).is_some_and(|next| is_non_zero(next))
    })
}

/// Whether the source declares a heredoc whose delimiter word holds Unicode
/// whitespace and later terminates that body with the same word.
fn has_unicode_delimiter_whitespace(source: Source<'_>) -> bool {
    lines(source).any(|line| {
        delimiter_after_operator(line)
            .is_some_and(|delimiter| has_terminator_after(source, line, delimiter))
    })
}

/// The delimiter word after `<<` on `line` when that word holds Unicode
/// whitespace. An ASCII space ends the word, as the shell's tokenizer does.
fn delimiter_after_operator(line: Line<'_>) -> Option<Line<'_>> {
    let (_, rest) = line.0.split_once("<<")?;
    let end = rest
        .find(|ch: char| ch.is_ascii() && ch.is_whitespace())
        .unwrap_or(rest.len());
    let delimiter = rest.get(..end)?;
    delimiter
        .chars()
        .any(|ch| !ch.is_ascii() && ch.is_whitespace())
        .then_some(Line(delimiter))
}

/// Whether any line after the declaration line equals `delimiter`.
fn has_terminator_after(source: Source<'_>, declaration: Line<'_>, delimiter: Line<'_>) -> bool {
    lines(source)
        .skip_while(|line| *line != declaration)
        .skip(1)
        .any(|line| line == delimiter)
}

/// Whether the source opens a single or double quote and reaches a newline
/// before closing it.
fn has_newline_in_quoted_region(source: Source<'_>) -> bool {
    let mut quote: Option<char> = None;
    for ch in source.0.chars() {
        quote = next_quote_state(quote, ch);
        if quote.is_some() && ch == '\n' {
            return true;
        }
    }
    false
}

/// The quote state after reading `ch`.
fn next_quote_state(quote: Option<char>, ch: char) -> Option<char> {
    match (quote, ch) {
        (None, '\'' | '"') => Some(ch),
        (Some(open), c) if c == open => None,
        _ => quote,
    }
}

/// Whether the source opens a `$(` region and reaches a newline before its
/// closing `)`.
fn has_newline_in_nested_region(source: Source<'_>) -> bool {
    source.0.match_indices("$(").any(|(index, _)| {
        source
            .0
            .get(index + 2..)
            .and_then(|rest| rest.split_once(')'))
            .is_some_and(|(body, _)| body.contains('\n'))
    })
}

/// Whether the source has a `>` redirection whose operand is a double-quoted
/// word distinct from the command.
fn has_quoted_redirection_operand(source: Source<'_>) -> bool {
    let Some((_, after)) = source.0.split_once('>') else {
        return false;
    };
    after
        .trim_start()
        .strip_prefix('"')
        .is_some_and(|rest| rest.contains('"'))
}

/// Whether `word` is a decimal status other than zero, possibly trailing `;`.
fn is_non_zero(word: &str) -> bool {
    let digits = word.trim_end_matches(';');
    !digits.is_empty()
        && digits.chars().all(|ch| ch.is_ascii_digit())
        && digits.bytes().any(|byte| byte != b'0')
}

/// The source's lines.
fn lines(source: Source<'_>) -> impl Iterator<Item = Line<'_>> { source.0.lines().map(Line) }

/// A precondition one committed case's input must satisfy.
struct Precondition {
    /// What the input must contain for the observation to be witnessed.
    what: &'static str,
    /// The check over the input's text.
    holds: fn(Source<'_>) -> bool,
}

/// A committed case with an observation whose precondition is checked.
struct CheckedCase {
    /// The case identifier.
    case_id: &'static str,
    /// The preconditions its input must satisfy, in order.
    preconditions: &'static [Precondition],
}

impl CheckedCase {
    /// The committed input text of this case, from `built`.
    ///
    /// Returns an error naming the case, input file, or encoding when the
    /// corpus cannot supply the text, so the test reports the cause.
    fn input<'a>(&self, built: &'a crate::support_manifest::Built) -> Result<&'a str, String> {
        let case = built
            .manifest
            .cases
            .iter()
            .find(|case| case.id == self.case_id)
            .ok_or_else(|| format!("precondition case {} is missing", self.case_id))?;
        let bytes = built
            .inputs
            .get(&case.input.file)
            .ok_or_else(|| format!("case {} lacks input {}", self.case_id, case.input.file))?;
        std::str::from_utf8(bytes)
            .map_err(|err| format!("case {} input is not UTF-8: {err}", self.case_id))
    }
}

/// The committed cases whose observations require an input precondition.
const CASES: &[CheckedCase] = &[
    CheckedCase {
        case_id: "netsuke-r4-eval-nesting",
        preconditions: &[Precondition {
            what: "more nested eval commands than the depth limit",
            holds: has_eval_nesting_at_limit,
        }],
    },
    CheckedCase {
        case_id: "netsuke-r5-failure-attribution",
        preconditions: &[Precondition {
            what: "an entry that exits non-zero",
            holds: has_failing_entry,
        }],
    },
    CheckedCase {
        case_id: "netsuke-r2-heredoc-delimiter",
        preconditions: &[Precondition {
            what: "Unicode whitespace inside an unquoted heredoc delimiter word and its terminator",
            holds: has_unicode_delimiter_whitespace,
        }],
    },
    CheckedCase {
        case_id: "diapason-r1-redirection",
        preconditions: &[Precondition {
            what: "a redirection whose operand is a quoted word distinct from the command",
            holds: has_quoted_redirection_operand,
        }],
    },
    CheckedCase {
        case_id: "netsuke-r2-pending-heredoc",
        preconditions: &[
            Precondition {
                what: "a newline inside a quoted region",
                holds: has_newline_in_quoted_region,
            },
            Precondition {
                what: "a newline inside a nested command-substitution region",
                holds: has_newline_in_nested_region,
            },
        ],
    },
];

/// The preconditions as a flat list, in `WITHOUT_CONDITION` order.
fn preconditions() -> impl Iterator<Item = &'static Precondition> {
    CASES
        .iter()
        .flat_map(|checked| checked.preconditions.iter())
}

/// Content for the negative control of each precondition, in
/// `preconditions` order. The unquoted redirection is the control for the
/// quoted-operand check; the two comment lines are controls for the quoted
/// and nested-region checks, whose newlines sit outside any quote or `$(`.
const WITHOUT_CONDITION: &[&str] = &[
    "eval 'eval \"printf %s hi\"'\n",
    "printf '%s\\n' 'entry content'\n",
    "cat <<'EOF'\nbody line\nEOF\n",
    "printf '%s\\n' ok > report.txt\n",
    "printf '%s\\n' ok # comment\ncat <<'EOF'\nbody\nEOF\n",
    "printf '%s\\n' ok # comment\ncat <<'EOF'\nbody\nEOF\n",
];

#[test]
fn the_committed_inputs_hold_their_stated_preconditions() -> Result<(), String> {
    let built = committed_built()?;
    for checked in CASES {
        let text = checked.input(&built)?;
        for precondition in checked.preconditions {
            if !(precondition.holds)(Source(text)) {
                return Err(format!(
                    concat!(
                        "case {} must contain {} for its observation to be witnessed; ",
                        "input was {:?}"
                    ),
                    checked.case_id, precondition.what, text
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn each_precondition_rejects_content_that_lacks_it() {
    assert_eq!(
        preconditions().count(),
        WITHOUT_CONDITION.len(),
        "every precondition must have exactly one negative control"
    );
    for (precondition, without) in preconditions().zip(WITHOUT_CONDITION) {
        assert!(
            !(precondition.holds)(Source(without)),
            "the precondition ({}) must reject content without it",
            precondition.what
        );
    }
}

#[test]
fn weaker_inputs_do_not_satisfy_the_preconditions() {
    let separate_evals = "eval\n".repeat(EVAL_LIMIT + 1) + "printf hi\n";
    assert!(
        !has_eval_nesting_at_limit(Source(&separate_evals)),
        "separate eval commands on separate lines must not count as a nested chain"
    );
    let eval_arguments = format!("echo {}hi  \n", "eval ".repeat(EVAL_LIMIT + 1));
    assert!(
        !has_eval_nesting_at_limit(Source(&eval_arguments)),
        "eval words passed as arguments to another command must not count as a chain"
    );
    let quoted_eval_arguments = format!("echo ';{}x'\n", "eval ".repeat(EVAL_LIMIT + 1));
    let commented_evals = format!("#; {}printf\n", "eval ".repeat(EVAL_LIMIT + 1));
    assert_eq!(
        (quoted_eval_arguments.len(), commented_evals.len()),
        (95, 95),
        "both weaker 17-`eval` controls must keep the fixture's 95-byte length"
    );
    assert!(
        !has_eval_nesting_at_limit(Source(&quoted_eval_arguments)),
        "eval words inside a quoted argument must not count as a chain"
    );
    assert!(
        !has_eval_nesting_at_limit(Source(&commented_evals)),
        "eval words inside a comment must not count as a chain"
    );
    assert!(
        !has_failing_entry(Source("exit 00\n")),
        "a zero exit status spelled `00` must not be treated as non-zero"
    );
}
