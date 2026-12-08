//! Finds the simple commands in a shell script well enough to know which tools it runs on which
//! paths. It does not run or rewrite anything, so a construct it misreads only means a file is not
//! fetched ahead of time.

use std::path::{Path, PathBuf};

/// A simple command with its words expanded as far as can be done without running anything, and
/// the directory it runs in.
#[derive(Debug, PartialEq)]
pub struct SimpleCommand {
    pub cwd: PathBuf,
    pub words: Vec<String>,
}

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    /// `;`, `&`, `&&`, `||`, `|`, a newline or a brace: a command ends here.
    Break,
    /// A subshell starts: a `cd` inside it ends with it.
    Open,
    Close,
}

/// The simple commands of `script`, run in `cwd`, with `~` and `$HOME` read as `home`.
pub fn commands(script: &str, cwd: &Path, home: &Path) -> Vec<SimpleCommand> {
    let mut out = Vec::new();
    let mut cwd = cwd.to_path_buf();
    let mut outer = Vec::new();
    let mut words = Vec::new();
    for token in lex(script, home).into_iter().chain([Token::Break]) {
        let Token::Word(word) = token else {
            let words = unwrap(std::mem::take(&mut words));
            match words.as_slice() {
                [cd] if cd == "cd" => cwd = home.to_path_buf(),
                [cd, dir, ..] if cd == "cd" && dir != "-" => cwd = cwd.join(dir),
                [] => {}
                _ => out.push(SimpleCommand {
                    cwd: cwd.clone(),
                    words,
                }),
            }
            match token {
                Token::Open => outer.push(cwd.clone()),
                Token::Close => cwd = outer.pop().unwrap_or(cwd),
                _ => {}
            }
            continue;
        };
        words.push(word);
    }
    out
}

/// Drops what runs before the command proper: variable assignments and wrappers such as `env`.
fn unwrap(mut words: Vec<String>) -> Vec<String> {
    loop {
        let Some(first) = words.first() else {
            return words;
        };
        let assignment = first
            .split_once('=')
            .is_some_and(|(name, _)| !name.is_empty() && name.chars().all(is_name_char));
        if assignment
            || matches!(
                first.as_str(),
                "command" | "env" | "exec" | "nohup" | "time"
            )
        {
            words.remove(0);
        } else {
            return words;
        }
    }
}

fn is_name_char(character: char) -> bool {
    character == '_' || character.is_ascii_alphanumeric()
}

fn lex(script: &str, home: &Path) -> Vec<Token> {
    let home = home.to_string_lossy();
    let mut tokens = Vec::new();
    let mut chars = script.chars().peekable();
    // The word being read, and whether any of it was written (so that `''` is a word).
    let mut word = String::new();
    let mut started = false;
    let mut redirect = false;
    let finish =
        |word: &mut String, started: &mut bool, redirect: &mut bool, tokens: &mut Vec<Token>| {
            if *started {
                if *redirect {
                    *redirect = false;
                } else {
                    tokens.push(Token::Word(std::mem::take(word)));
                }
            }
            word.clear();
            *started = false;
        };
    while let Some(character) = chars.next() {
        match character {
            ' ' | '\t' => finish(&mut word, &mut started, &mut redirect, &mut tokens),
            '\\' => {
                match chars.next() {
                    Some('\n') | None => {}
                    Some(escaped) => word.push(escaped),
                }
                started = true;
            }
            '\'' => {
                for quoted in chars.by_ref() {
                    if quoted == '\'' {
                        break;
                    }
                    word.push(quoted);
                }
                started = true;
            }
            '"' => {
                while let Some(quoted) = chars.next() {
                    match quoted {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(escaped @ ('"' | '\\' | '$' | '`')) => word.push(escaped),
                            Some(other) => {
                                word.push('\\');
                                word.push(other);
                            }
                            None => {}
                        },
                        '$' => expand_variable(&mut chars, &mut word, &home),
                        other => word.push(other),
                    }
                }
                started = true;
            }
            '$' => {
                if chars.peek() == Some(&'(') {
                    skip_substitution(&mut chars);
                    word.push_str("$(...)");
                } else {
                    expand_variable(&mut chars, &mut word, &home);
                }
                started = true;
            }
            '`' => {
                for quoted in chars.by_ref() {
                    if quoted == '`' {
                        break;
                    }
                }
                word.push_str("$(...)");
                started = true;
            }
            '~' if !started && matches!(chars.peek(), None | Some('/' | ' ' | ';' | '|' | '&')) => {
                word.push_str(&home);
                started = true;
            }
            '#' if !started => {
                for skipped in chars.by_ref() {
                    if skipped == '\n' {
                        break;
                    }
                }
                finish(&mut word, &mut started, &mut redirect, &mut tokens);
                tokens.push(Token::Break);
            }
            '>' | '<' => {
                // `2>` and `2>&1`: a number right before the operator names a file descriptor.
                if started && !word.is_empty() && word.chars().all(|digit| digit.is_ascii_digit()) {
                    word.clear();
                    started = false;
                } else {
                    finish(&mut word, &mut started, &mut redirect, &mut tokens);
                }
                if character == '<' && chars.peek() == Some(&'<') {
                    // A here-document: its body is not commands, and is hard to find, so stop.
                    tokens.push(Token::Break);
                    return tokens;
                }
                while matches!(chars.peek(), Some('>' | '&' | '|')) {
                    chars.next();
                }
                redirect = true;
                // `2>&1` names a descriptor, not a file, and has no word after it.
                if chars
                    .peek()
                    .is_some_and(|next| next.is_ascii_digit() || *next == '-')
                {
                    while chars
                        .peek()
                        .is_some_and(|next| next.is_ascii_digit() || *next == '-')
                    {
                        chars.next();
                    }
                    redirect = false;
                }
            }
            ';' | '|' | '&' | '\n' => {
                finish(&mut word, &mut started, &mut redirect, &mut tokens);
                if character == '&' && chars.peek() == Some(&'>') {
                    chars.next();
                    redirect = true;
                    continue;
                }
                while matches!(chars.peek(), Some('|' | '&' | ';')) {
                    chars.next();
                }
                tokens.push(Token::Break);
            }
            ')' => {
                finish(&mut word, &mut started, &mut redirect, &mut tokens);
                tokens.push(Token::Close);
            }
            '(' | '{' | '}' if !started => tokens.push(match character {
                '(' => Token::Open,
                _ => Token::Break,
            }),
            other => {
                word.push(other);
                started = true;
            }
        }
    }
    finish(&mut word, &mut started, &mut redirect, &mut tokens);
    tokens
}

/// Reads `$HOME` or `${HOME}` as the home directory; any other variable stays as written, so that
/// the word it is in is not taken for a real path.
fn expand_variable(
    chars: &mut std::iter::Peekable<std::str::Chars>,
    word: &mut String,
    home: &str,
) {
    let braced = chars.peek() == Some(&'{');
    if braced {
        chars.next();
    }
    let mut name = String::new();
    while let Some(&next) = chars.peek() {
        if braced && next == '}' {
            chars.next();
            break;
        }
        if !braced && !is_name_char(next) {
            break;
        }
        name.push(next);
        chars.next();
    }
    if name == "HOME" {
        word.push_str(home);
    } else {
        word.push('$');
        word.push_str(&name);
    }
}

fn skip_substitution(chars: &mut std::iter::Peekable<std::str::Chars>) {
    let mut depth = 0;
    for character in chars.by_ref() {
        match character {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(script: &str) -> Vec<Vec<String>> {
        commands(script, Path::new("/work"), Path::new("/home/me"))
            .into_iter()
            .map(|command| command.words)
            .collect()
    }

    #[test]
    fn operators_split_commands_and_redirections_are_dropped() {
        assert_eq!(
            words("rg -n 'a b' ~/x 2>&1 | head -5 && FOO=1 command ls >out.txt; wc -l <in &"),
            [
                vec!["rg", "-n", "a b", "/home/me/x"],
                vec!["head", "-5"],
                vec!["ls"],
                vec!["wc", "-l"],
            ]
        );
    }

    #[test]
    fn home_is_expanded_and_other_variables_are_kept() {
        assert_eq!(
            words(r#"cat "$HOME/a" ${HOME}/b "$DIR/c" '~/d' \~/e"#),
            [vec![
                "cat",
                "/home/me/a",
                "/home/me/b",
                "$DIR/c",
                "~/d",
                "~/e"
            ]]
        );
    }

    #[test]
    fn comments_substitutions_and_here_documents_are_not_commands() {
        assert_eq!(
            words("grep x $(find . -name y) # rg z\ncat <<EOF\nrg not-a-command\nEOF"),
            [vec!["grep", "x", "$(...)"], vec!["cat"]]
        );
    }
}
