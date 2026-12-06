//! Type text as written, made comparable: comments dropped, whitespace
//! collapsed, no space inside brackets, no trailing separators.

/// `text` without comments, with runs of whitespace made one space, no
/// space just inside brackets or before `,` `;` `:` `?`, and no `,` or `;`
/// right before a closing bracket.
pub(crate) fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut space = false;
    while i < chars.len() {
        let c = chars[i];
        // Comments.
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            space = true;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            space = true;
            continue;
        }
        if c.is_whitespace() {
            space = true;
            i += 1;
            continue;
        }
        // String and template literals, kept as they are.
        if c == '"' || c == '\'' || c == '`' {
            push_space(&mut out, &mut space, c);
            let quote = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                out.push(chars[i]);
                if chars[i] == '\\' && i + 1 < chars.len() {
                    out.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if chars[i - 1] == quote {
                    break;
                }
            }
            continue;
        }
        if matches!(c, ')' | ']' | '}' | '>') {
            while out.ends_with([',', ';', ' ']) {
                out.pop();
            }
            space = false;
        }
        push_space(&mut out, &mut space, c);
        out.push(c);
        i += 1;
    }
    out.trim().trim_end_matches([';', ',']).trim().to_string()
}

/// Writes the pending space before `next`, unless it would sit just inside
/// an opening bracket or before a separator.
fn push_space(out: &mut String, space: &mut bool, next: char) {
    if *space
        && !out.is_empty()
        && !out.ends_with(['(', '[', '<', '{'])
        && !matches!(next, ',' | ';' | ':' | '?' | ')' | ']' | '>')
    {
        out.push(' ');
    }
    *space = false;
}

/// The identifier-like tokens of `text`: what a type refers to by name.
pub(crate) fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
        .filter(|token| !token.is_empty())
}

/// Jaccard similarity of two token multisets, as sets.
pub(crate) fn similarity(a: &str, b: &str) -> f32 {
    use std::collections::HashSet;
    let a: HashSet<&str> = tokens(a).collect();
    let b: HashSet<&str> = tokens(b).collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let shared = a.intersection(&b).count() as f32;
    shared / (a.len() + b.len()) as f32 * 2.0
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn collapses_whitespace_and_comments() {
        assert_eq!(
            normalize("{\n  /** doc */\n  a: string;\n  b?: number; // x\n}"),
            "{a: string; b?: number}"
        );
        assert_eq!(normalize("Array< string >"), "Array<string>");
        assert_eq!(
            normalize("( a : string , b ) => void"),
            "(a: string, b) => void"
        );
        assert_eq!(normalize("\"a  b\" | 'c'"), "\"a  b\" | 'c'");
    }
}
