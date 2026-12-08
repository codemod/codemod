//! Finds the simple commands in a shell script well enough to know which tools it runs on which
//! paths. It does not run or rewrite anything, so a construct it misreads only means a file is not
//! fetched ahead of time.

use std::path::{Path, PathBuf};

/// A simple command with its words expanded as far as can be done without running anything, and
/// the directory it runs in.
#[derive(Debug, Default, PartialEq)]
pub struct SimpleCommand {
    pub cwd: PathBuf,
    pub words: Vec<String>,
    /// The words that hold an unquoted `*`, `?` or `[`, which the shell expands into paths.
    pub globs: Vec<String>,
    /// Files redirected into the command (`< file`).
    pub reads: Vec<String>,
    /// Files the command's output is redirected to (`> file`, `>> file`).
    pub writes: Vec<String>,
}

#[derive(Debug, PartialEq)]
struct Word {
    text: String,
    glob: bool,
}

#[derive(Debug, PartialEq)]
enum Token {
    Word(Word),
    Redirect {
        input: bool,
        target: String,
    },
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
    let mut current = SimpleCommand::default();
    for token in lex(script, home).into_iter().chain([Token::Break]) {
        match token {
            Token::Word(word) => {
                if word.glob {
                    current.globs.push(word.text.clone());
                }
                current.words.push(word.text);
            }
            Token::Redirect { input, target } => match input {
                true => current.reads.push(target),
                false => current.writes.push(target),
            },
            Token::Break | Token::Open | Token::Close => {
                let mut command = std::mem::take(&mut current);
                command.words = unwrap(command.words);
                match command.words.as_slice() {
                    [cd] if cd == "cd" => cwd = home.to_path_buf(),
                    [cd, dir, ..] if cd == "cd" && dir != "-" => cwd = cwd.join(dir),
                    [] if command.reads.is_empty() && command.writes.is_empty() => {}
                    _ => {
                        command.cwd = cwd.clone();
                        out.push(command);
                    }
                }
                match token {
                    Token::Open => outer.push(cwd.clone()),
                    Token::Close => cwd = outer.pop().unwrap_or(cwd),
                    _ => {}
                }
            }
        }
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
                "command" | "env" | "exec" | "nohup" | "time" | "sudo"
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

/// The word being read: its text, whether any of it was written (so that `''` is a word), whether
/// it holds an unquoted wildcard, and whether it is the target of a redirection.
#[derive(Default)]
struct Pending {
    text: String,
    started: bool,
    glob: bool,
    redirect: Option<bool>,
}

impl Pending {
    fn finish(&mut self, tokens: &mut Vec<Token>) {
        if self.started {
            let text = std::mem::take(&mut self.text);
            tokens.push(match self.redirect.take() {
                Some(input) => Token::Redirect {
                    input,
                    target: text,
                },
                None => Token::Word(Word {
                    text,
                    glob: self.glob,
                }),
            });
        }
        self.text.clear();
        self.started = false;
        self.glob = false;
    }
}

fn lex(script: &str, home: &Path) -> Vec<Token> {
    let home = home.to_string_lossy();
    let mut tokens = Vec::new();
    let mut chars = script.chars().peekable();
    let mut word = Pending::default();
    while let Some(character) = chars.next() {
        match character {
            ' ' | '\t' => word.finish(&mut tokens),
            '\\' => {
                match chars.next() {
                    Some('\n') | None => {}
                    Some(escaped) => word.text.push(escaped),
                }
                word.started = true;
            }
            '\'' => {
                for quoted in chars.by_ref() {
                    if quoted == '\'' {
                        break;
                    }
                    word.text.push(quoted);
                }
                word.started = true;
            }
            '"' => {
                while let Some(quoted) = chars.next() {
                    match quoted {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some(escaped @ ('"' | '\\' | '$' | '`')) => word.text.push(escaped),
                            Some(other) => {
                                word.text.push('\\');
                                word.text.push(other);
                            }
                            None => {}
                        },
                        '$' => expand_variable(&mut chars, &mut word.text, &home),
                        other => word.text.push(other),
                    }
                }
                word.started = true;
            }
            '$' => {
                if chars.peek() == Some(&'(') {
                    skip_substitution(&mut chars);
                    word.text.push_str("$(...)");
                } else {
                    expand_variable(&mut chars, &mut word.text, &home);
                }
                word.started = true;
            }
            '`' => {
                for quoted in chars.by_ref() {
                    if quoted == '`' {
                        break;
                    }
                }
                word.text.push_str("$(...)");
                word.started = true;
            }
            '~' if !word.started
                && matches!(chars.peek(), None | Some('/' | ' ' | ';' | '|' | '&')) =>
            {
                word.text.push_str(&home);
                word.started = true;
            }
            '#' if !word.started => {
                for skipped in chars.by_ref() {
                    if skipped == '\n' {
                        break;
                    }
                }
                word.finish(&mut tokens);
                tokens.push(Token::Break);
            }
            '>' | '<' => {
                // `2>` and `2>&1`: a number right before the operator names a file descriptor.
                if word.started
                    && !word.text.is_empty()
                    && word.text.chars().all(|digit| digit.is_ascii_digit())
                {
                    word.text.clear();
                    word.started = false;
                } else {
                    word.finish(&mut tokens);
                }
                if character == '<' && chars.peek() == Some(&'<') {
                    // A here-document: its body is not commands, and is hard to find, so stop.
                    tokens.push(Token::Break);
                    return tokens;
                }
                // `<>` opens the file for writing too.
                let mut input = character == '<';
                while matches!(chars.peek(), Some('>' | '&' | '|')) {
                    if chars.next() == Some('>') {
                        input = false;
                    }
                }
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
                } else {
                    word.redirect = Some(input);
                }
            }
            ';' | '|' | '&' | '\n' => {
                word.finish(&mut tokens);
                if character == '&' && chars.peek() == Some(&'>') {
                    chars.next();
                    if chars.peek() == Some(&'>') {
                        chars.next();
                    }
                    word.redirect = Some(false);
                    continue;
                }
                while matches!(chars.peek(), Some('|' | '&' | ';')) {
                    chars.next();
                }
                tokens.push(Token::Break);
            }
            ')' => {
                word.finish(&mut tokens);
                tokens.push(Token::Close);
            }
            '(' | '{' | '}' if !word.started => tokens.push(match character {
                '(' => Token::Open,
                _ => Token::Break,
            }),
            other => {
                word.glob |= matches!(other, '*' | '?' | '[');
                word.text.push(other);
                word.started = true;
            }
        }
    }
    word.finish(&mut tokens);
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

    fn parsed(script: &str) -> Vec<SimpleCommand> {
        commands(script, Path::new("/work"), Path::new("/home/me"))
    }

    fn words(script: &str) -> Vec<Vec<String>> {
        parsed(script)
            .into_iter()
            .map(|command| command.words)
            .collect()
    }

    #[test]
    fn operators_split_commands_and_redirections_are_not_words() {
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
    fn redirections_are_reads_and_writes() {
        let commands = parsed("cat < ~/a 2>/dev/null >> out; sort <>both &> log");
        assert_eq!(commands[0].reads, ["/home/me/a"]);
        assert_eq!(commands[0].writes, ["/dev/null", "out"]);
        assert_eq!(commands[1].writes, ["both", "log"]);
    }

    #[test]
    fn only_unquoted_wildcards_are_globs() {
        let commands = parsed(r#"cat src/*.ts 'b*' "c?" d\[e"#);
        assert_eq!(commands[0].globs, ["src/*.ts"]);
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
