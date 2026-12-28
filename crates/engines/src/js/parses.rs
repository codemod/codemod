//! Trees of files that several isolates ask about, so that each text is
//! parsed once: lookups in callbacks come back to the same files.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use crate::language::Lang;
use ast_grep_core::AstGrep;

use super::nodes::{Doc, Tree};

/// How many bytes of text are kept. The files used longest ago go first.
const BUDGET: usize = 32 << 20;

#[derive(Default)]
struct Parses {
    /// Each with when it was used last.
    files: HashMap<String, (AstGrep<Doc>, u64)>,
    bytes: usize,
    clock: u64,
}

static PARSES: LazyLock<Mutex<Parses>> = LazyLock::new(Default::default);

fn parses() -> MutexGuard<'static, Parses> {
    PARSES.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Parses {
    fn find(&mut self, path: &str, text: &str, language: Lang) -> Option<AstGrep<Doc>> {
        self.clock += 1;
        let (grep, used) = self.files.get_mut(path)?;
        if grep.source() != text || *grep.lang() != language {
            return None;
        }
        *used = self.clock;
        Some(grep.clone())
    }

    fn keep(&mut self, path: &str, grep: AstGrep<Doc>) {
        self.bytes += grep.source().len();
        let entry = (grep, self.clock);
        if let Some((old, _)) = self.files.insert(path.to_string(), entry) {
            self.bytes -= old.source().len();
        }
        while self.bytes > BUDGET {
            let oldest = self.files.iter().min_by_key(|(_, (_, used))| *used);
            let Some(oldest) = oldest.map(|(path, _)| path.clone()) else {
                break;
            };
            if let Some((old, _)) = self.files.remove(&oldest) {
                self.bytes -= old.source().len();
            }
        }
    }
}

fn parse(path: &str, text: &str, language: Lang) -> AstGrep<Doc> {
    if let Some(grep) = parses().find(path, text, language) {
        return grep;
    }
    let grep = AstGrep::new(text, language);
    if text.len() <= BUDGET / 4 {
        parses().keep(path, grep.clone());
    }
    grep
}

impl Tree {
    pub(crate) fn new(
        language: Lang,
        text: String,
        path: Option<String>,
        relative: Option<String>,
    ) -> Arc<Self> {
        Self::of(AstGrep::new(text, language), path, relative)
    }

    /// A file's tree for an answer of the program's, which many isolates get.
    pub(crate) fn of_file(
        language: Lang,
        text: &str,
        path: Option<String>,
        relative: Option<String>,
    ) -> Arc<Self> {
        let grep = match &path {
            Some(path) => parse(path, text, language),
            None => AstGrep::new(text, language),
        };
        Self::of(grep, path, relative)
    }
}
