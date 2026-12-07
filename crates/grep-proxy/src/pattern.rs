//! Turns a grep or ripgrep pattern into a regex for the index.
//!
//! The index only picks candidate files; the real tool matches them again. The regex may
//! therefore match more than the tool would, but never less. `None` means no such regex could
//! be built, and the caller fetches every file instead.

use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syntax {
    /// ripgrep's default, and close enough for PCRE patterns that compile as Rust regexes.
    Rust,
    /// POSIX extended (`grep -E`).
    Extended,
    /// POSIX basic (`grep`).
    Basic,
    Fixed,
}

const MAX_LENGTH: usize = 10_000;

pub fn candidate_regex(patterns: &[String], syntax: Syntax, ignore_case: bool) -> Option<String> {
    let alternatives = patterns
        .iter()
        .map(|pattern| match syntax {
            Syntax::Rust => Some(pattern.clone()),
            Syntax::Fixed => Some(regex::escape(pattern)),
            Syntax::Extended => posix(pattern, false),
            Syntax::Basic => posix(pattern, true),
        })
        .collect::<Option<Vec<_>>>()?;
    let body = match alternatives.as_slice() {
        [] => return None,
        [only] => only.clone(),
        many => many
            .iter()
            .map(|alternative| format!("(?:{alternative})"))
            .collect::<Vec<_>>()
            .join("|"),
    };
    // The tools match line by line, so `^` and `$` are line anchors.
    let flags = if ignore_case { "(?mi)" } else { "(?m)" };
    let candidate = format!("{flags}{body}");
    (candidate.len() <= MAX_LENGTH && Regex::new(&candidate).is_ok()).then_some(candidate)
}

fn posix(pattern: &str, basic: bool) -> Option<String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    // Where a basic regex reads `^` as an anchor and `*` as a literal.
    let mut at_start = true;
    while i < chars.len() {
        let c = chars[i];
        let was_start = std::mem::take(&mut at_start);
        match c {
            '\\' => {
                let next = *chars.get(i + 1)?;
                if basic && matches!(next, '(' | ')' | '{' | '}' | '|' | '+' | '?') {
                    out.push(next);
                    at_start = matches!(next, '(' | '|');
                } else {
                    out.push('\\');
                    out.push(next);
                }
                i += 2;
                continue;
            }
            '[' => {
                i = bracket(&chars, i, &mut out)?;
                continue;
            }
            '(' | ')' | '{' | '}' | '|' | '+' | '?' if basic => {
                out.push('\\');
                out.push(c);
            }
            '*' if basic && was_start => out.push_str("\\*"),
            '^' if basic && was_start => {
                out.push('^');
                at_start = true;
            }
            '^' if basic => out.push_str("\\^"),
            '$' if basic && !ends_basic_branch(&chars[i + 1..]) => out.push_str("\\$"),
            _ => out.push(c),
        }
        i += 1;
    }
    Some(out)
}

fn ends_basic_branch(rest: &[char]) -> bool {
    matches!(rest, [] | ['\\', ')' | '|', ..])
}

/// Copies the bracket expression that starts at `chars[start]` and returns the index after it.
/// POSIX reads `\`, `&`, `~` and `[` inside brackets literally; Rust regexes do not.
fn bracket(chars: &[char], start: usize, out: &mut String) -> Option<usize> {
    let mut i = start + 1;
    out.push('[');
    if chars.get(i) == Some(&'^') {
        out.push('^');
        i += 1;
    }
    if chars.get(i) == Some(&']') {
        out.push_str("\\]");
        i += 1;
    }
    loop {
        match *chars.get(i)? {
            ']' => {
                out.push(']');
                return Some(i + 1);
            }
            '[' => match chars.get(i + 1) {
                Some(':') => {
                    let end = (i + 2..chars.len() - 1)
                        .find(|&j| chars[j] == ':' && chars[j + 1] == ']')?;
                    out.extend(&chars[i..end + 2]);
                    i = end + 2;
                    continue;
                }
                // Collating symbols and equivalence classes have no Rust counterpart.
                Some('.' | '=') => return None,
                _ => out.push_str("\\["),
            },
            c @ ('\\' | '&' | '~') => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(pattern: &str, syntax: Syntax) -> Option<String> {
        candidate_regex(&[pattern.to_owned()], syntax, false)
    }

    #[test]
    fn a_basic_regex_keeps_its_unescaped_operators_literal() {
        assert_eq!(
            one("a+(b|c)?", Syntax::Basic).unwrap(),
            r"(?m)a\+\(b\|c\)\?"
        );
    }

    #[test]
    fn a_basic_regex_turns_escaped_operators_into_operators() {
        assert_eq!(
            one(r"\(ab\)\{2\}\|c", Syntax::Basic).unwrap(),
            "(?m)(ab){2}|c"
        );
    }

    #[test]
    fn a_basic_regex_anchors_only_at_the_ends_of_a_branch() {
        assert_eq!(one("^a^b$c$", Syntax::Basic).unwrap(), r"(?m)^a\^b\$c$");
    }

    #[test]
    fn a_leading_star_in_a_basic_regex_is_literal() {
        assert_eq!(one("*a*", Syntax::Basic).unwrap(), r"(?m)\*a*");
    }

    #[test]
    fn a_backslash_inside_posix_brackets_is_a_literal_backslash() {
        let regex = Regex::new(&one(r"[\.]x", Syntax::Extended).unwrap()).unwrap();
        assert!(regex.is_match(r"\x"));
        assert!(regex.is_match(".x"));
    }

    #[test]
    fn a_posix_character_class_passes_through() {
        let regex = Regex::new(&one("[[:digit:]_]+z", Syntax::Extended).unwrap()).unwrap();
        assert!(regex.is_match("4_2z"));
    }

    #[test]
    fn a_fixed_string_matches_itself_only() {
        let regex = Regex::new(&one("a.b(", Syntax::Fixed).unwrap()).unwrap();
        assert!(regex.is_match("a.b("));
        assert!(!regex.is_match("axb("));
    }

    #[test]
    fn several_patterns_match_any_of_them_on_any_line() {
        let patterns = ["^foo".to_owned(), "bar$".to_owned()];
        let regex = Regex::new(&candidate_regex(&patterns, Syntax::Rust, true).unwrap()).unwrap();
        assert!(regex.is_match("x\nFOO"));
        assert!(regex.is_match("BAR\nx"));
        assert!(!regex.is_match("xfoo\nbarx"));
    }

    #[test]
    fn a_pattern_the_index_cannot_compile_has_no_candidate_regex() {
        assert_eq!(one(r"\(a\)\1", Syntax::Basic), None);
        assert_eq!(one("(?<=a)b", Syntax::Rust), None);
    }
}
