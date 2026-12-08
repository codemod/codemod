//! Finds the simple commands in a shell script well enough to know which tools it runs on which
//! paths. It does not run or rewrite anything, so a construct it misreads only means a file is not
//! fetched ahead of time.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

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
    /// The words that hold a variable or command substitution the parser could not expand, each
    /// with the part before it, which is all that is known of the word.
    pub vague: Vec<(String, String)>,
}

#[derive(Debug, PartialEq)]
struct Word {
    text: String,
    glob: bool,
    /// The text before the first expansion the parser could not read.
    known: Option<String>,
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
    /// `$(...)` or backticks: commands of their own, in the directory the word is read in.
    Substitution(Vec<Token>),
}

/// Stands for `$PWD` until the directory the command runs in is known.
const PWD: &str = "\u{1}";

/// The simple commands of `script`, run in `cwd`, with `~` and `$HOME` read as `home`, and
/// variables the script assigns on their own (`DIR=/x;`, `export DIR=/x`) read as their values.
pub fn commands(script: &str, cwd: &Path, home: &Path) -> Vec<SimpleCommand> {
    let values = HashMap::from([
        ("HOME".to_owned(), home.to_string_lossy().into_owned()),
        ("PWD".to_owned(), PWD.to_owned()),
    ]);
    let mut out = Vec::new();
    collect(lex(script, values), cwd.to_path_buf(), home, &mut out);
    out
}

fn collect(tokens: Vec<Token>, mut cwd: PathBuf, home: &Path, out: &mut Vec<SimpleCommand>) {
    let mut outer = Vec::new();
    let mut current = SimpleCommand::default();
    for token in tokens.into_iter().chain([Token::Break]) {
        match token {
            Token::Word(word) => {
                if word.glob {
                    current.globs.push(word.text.clone());
                }
                if let Some(known) = word.known {
                    current.vague.push((word.text.clone(), known));
                }
                current.words.push(word.text);
            }
            Token::Substitution(inner) => collect(inner, cwd.clone(), home, out),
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
                        let here = cwd.to_string_lossy();
                        let place = |text: &mut String| *text = text.replace(PWD, &here);
                        command.words.iter_mut().for_each(place);
                        command.globs.iter_mut().for_each(place);
                        command.reads.iter_mut().for_each(place);
                        command.writes.iter_mut().for_each(place);
                        for (text, known) in &mut command.vague {
                            place(text);
                            place(known);
                        }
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
}

/// Drops what runs before the command proper: variable assignments, wrappers such as `env`, and
/// the keywords that start a command inside `if`, `while` or `for`. The heads of `for` and `case`
/// run nothing.
fn unwrap(mut words: Vec<String>) -> Vec<String> {
    loop {
        let Some(first) = words.first() else {
            return words;
        };
        if matches!(first.as_str(), "for" | "select" | "case" | "function") {
            return Vec::new();
        }
        if assignment(first).is_some()
            || matches!(
                first.as_str(),
                "command"
                    | "env"
                    | "exec"
                    | "export"
                    | "nohup"
                    | "time"
                    | "sudo"
                    | "do"
                    | "then"
                    | "else"
                    | "elif"
                    | "if"
                    | "while"
                    | "until"
                    | "!"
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
    known: Option<String>,
    redirect: Option<bool>,
}

impl Pending {
    /// Marks the word as holding something the parser cannot expand, from here on.
    fn vague(&mut self) {
        self.known.get_or_insert_with(|| self.text.clone());
    }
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
                    known: self.known.take(),
                }),
            });
        }
        self.text.clear();
        self.started = false;
        self.glob = false;
        self.known = None;
    }
}

/// Variables assigned by a command that is only assignments, which later commands can expand.
struct Variables {
    values: HashMap<String, String>,
    /// Where the current command's tokens start.
    start: usize,
}

impl Variables {
    /// Ends the current command, keeping its assignments if it is nothing else.
    fn settle(&mut self, tokens: &mut Vec<Token>, token: Token) {
        let mut assignments = Vec::new();
        let mut other = false;
        for (index, token) in tokens[self.start..].iter().enumerate() {
            match token {
                Token::Word(word) if index == 0 && word.text == "export" => {}
                Token::Word(word) => match assignment(&word.text) {
                    Some(pair) => assignments.push((pair, word.known.is_some())),
                    None => other = true,
                },
                _ => other = true,
            }
        }
        if !other {
            for ((name, value), vague) in assignments {
                if vague {
                    self.values.remove(name);
                } else {
                    self.values.insert(name.to_owned(), value.to_owned());
                }
            }
        }
        tokens.push(token);
        self.start = tokens.len();
    }
}

fn assignment(word: &str) -> Option<(&str, &str)> {
    word.split_once('=')
        .filter(|(name, _)| !name.is_empty() && name.chars().all(is_name_char))
}

fn lex(script: &str, values: HashMap<String, String>) -> Vec<Token> {
    let home = values.get("HOME").cloned().unwrap_or_default();
    let mut variables = Variables { values, start: 0 };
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
                        '$' if chars.peek() == Some(&'(') => {
                            word.vague();
                            let inner = substitution(&mut chars);
                            tokens.push(Token::Substitution(lex(&inner, variables.values.clone())));
                            word.text.push_str("$(...)");
                        }
                        '$' => {
                            let known = word.text.clone();
                            if !expand_variable(&mut chars, &mut word.text, &variables.values) {
                                word.known.get_or_insert(known);
                            }
                        }
                        other => word.text.push(other),
                    }
                }
                word.started = true;
            }
            '$' => {
                if chars.peek() == Some(&'(') {
                    word.vague();
                    let inner = substitution(&mut chars);
                    tokens.push(Token::Substitution(lex(&inner, variables.values.clone())));
                    word.text.push_str("$(...)");
                } else {
                    let known = word.text.clone();
                    if !expand_variable(&mut chars, &mut word.text, &variables.values) {
                        word.known.get_or_insert(known);
                    }
                }
                word.started = true;
            }
            '`' => {
                word.vague();
                let inner: String = chars.by_ref().take_while(|&quoted| quoted != '`').collect();
                tokens.push(Token::Substitution(lex(&inner, variables.values.clone())));
                word.text.push_str("$(...)");
                word.started = true;
            }
            // The shell also expands `~` at the start of an assignment's value.
            '~' if (!word.started
                || assignment(&word.text).is_some_and(|(_, value)| value.is_empty()))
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
                variables.settle(&mut tokens, Token::Break);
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
                    variables.settle(&mut tokens, Token::Break);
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
                variables.settle(&mut tokens, Token::Break);
            }
            ')' => {
                word.finish(&mut tokens);
                variables.settle(&mut tokens, Token::Close);
            }
            '(' | '{' | '}' if !word.started => variables.settle(
                &mut tokens,
                match character {
                    '(' => Token::Open,
                    _ => Token::Break,
                },
            ),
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

/// Reads `$NAME` or `${NAME}` as its known value. Any other variable stays as written and is
/// reported as unknown; a `$` that starts no name is a plain `$`.
fn expand_variable(
    chars: &mut std::iter::Peekable<std::str::Chars>,
    word: &mut String,
    values: &HashMap<String, String>,
) -> bool {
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
    if let Some(value) = values.get(&name) {
        word.push_str(value);
        return true;
    }
    word.push('$');
    word.push_str(&name);
    name.is_empty()
}

/// The script inside `$(...)`, with the `$(` already read up to the `(`.
fn substitution(chars: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut depth = 0;
    let mut inner = String::new();
    for character in chars.by_ref() {
        match character {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        if depth > 0 && !(depth == 1 && character == '(' && inner.is_empty()) {
            inner.push(character);
        }
    }
    inner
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
    fn variables_a_command_only_assigns_are_expanded_later() {
        let commands = parsed(
            "S=/tmp/s; export D=~/cgcode; mkdir -p $S; X=1 rg a \"$D/x\" > $S/hits 2>${S}/err; echo $X",
        );
        assert_eq!(commands[0].words, ["mkdir", "-p", "/tmp/s"]);
        assert_eq!(commands[1].words, ["rg", "a", "/home/me/cgcode/x"]);
        assert_eq!(commands[1].writes, ["/tmp/s/hits", "/tmp/s/err"]);
        assert_eq!(commands[2].words, ["echo", "$X"]);
    }

    #[test]
    fn comments_and_here_documents_are_not_commands_but_substitutions_are() {
        assert_eq!(
            words("grep x $(find . -name y) # rg z\ncat <<EOF\nrg not-a-command\nEOF"),
            [
                vec!["find", ".", "-name", "y"],
                vec!["grep", "x", "$(...)"],
                vec!["cat"]
            ]
        );
    }

    #[test]
    fn commands_in_loops_and_substitutions_run_where_the_loop_does() {
        let commands = parsed(
            "cd /m/vercel && for r in */; do n=$(ast-grep run -p 'a($$$)' -l $l \"$PWD/$r\" | wc -l); done",
        );
        assert_eq!(
            commands[0].words,
            [
                "ast-grep",
                "run",
                "-p",
                "a($$$)",
                "-l",
                "$l",
                "/m/vercel/$r"
            ]
        );
        assert_eq!(commands[0].cwd, Path::new("/m/vercel"));
        assert_eq!(
            commands[0].vague,
            [
                ("$l".to_owned(), String::new()),
                ("/m/vercel/$r".to_owned(), "/m/vercel/".to_owned())
            ]
        );
        assert_eq!(commands[1].words, ["wc", "-l"]);
    }
}
