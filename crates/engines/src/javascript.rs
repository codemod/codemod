//! Where a specifier of a JavaScript file leads, as `oxc_resolver` finds it,
//! and what the TypeScript checker answers, for `blood/semantic_js`. Which
//! files there are, what is asked, what is remembered and what an answer is
//! made of is decided there.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use oxc_resolver::{
    ResolveOptions, Resolver, TsconfigDiscovery, TsconfigOptions, TsconfigReferences,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tsrs_ast::Kind;

use crate::checker::{library_text, BinaryAst, Checker, FileTexts};
use crate::{answer, bytes, failure, lock, message, read, NEXT};

static RESOLVERS: LazyLock<Mutex<HashMap<u64, Arc<Resolver>>>> = LazyLock::new(Default::default);

/// Which tsconfig.json a resolver goes by.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Tsconfig {
    None,
    /// The one nearest to the importing file.
    Nearest,
    File(String),
}

/// How a resolver looks for files, in oxc_resolver's terms.
#[derive(Deserialize)]
struct Rules {
    tsconfig: Tsconfig,
    extensions: Vec<String>,
    extension_alias: Vec<(String, Vec<String>)>,
    main_fields: Vec<String>,
    conditions: Vec<String>,
}

/// Make a resolver, and return its number, or 0 when it cannot be made.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_javascript_resolver_open(data: *const u8, len: usize) -> u64 {
    let Ok((rules, _)) = read::<Rules>(bytes(data, len)) else {
        return 0;
    };
    let tsconfig = match rules.tsconfig {
        Tsconfig::None => None,
        Tsconfig::Nearest => Some(TsconfigDiscovery::Auto),
        Tsconfig::File(path) => Some(TsconfigDiscovery::Manual(TsconfigOptions {
            config_file: path.into(),
            references: TsconfigReferences::Auto,
        })),
    };
    let resolver = Resolver::new(ResolveOptions {
        tsconfig,
        extensions: rules.extensions,
        extension_alias: rules.extension_alias,
        main_fields: rules.main_fields,
        condition_names: rules.conditions,
        ..Default::default()
    });
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    lock(&RESOLVERS).insert(number, Arc::new(resolver));
    number
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Lookup {
    /// The file that `name` means in a file in the directory `from`.
    Module { from: String, name: String },
    /// The `paths` of the tsconfig file at this path, after its `extends`,
    /// and the directory they start from.
    Paths(String),
}

/// Ask a resolver; the answer to what is not there is `null`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_javascript_resolver_ask(
    number: u64,
    data: *const u8,
    len: usize,
) -> u64 {
    let input = bytes(data, len);
    answer(|| {
        let found = read::<Lookup>(input).and_then(|(lookup, _)| {
            let resolver = lock(&RESOLVERS).get(&number).cloned();
            Ok(look_up(
                &*resolver.ok_or("there is no such resolver")?,
                &lookup,
            ))
        });
        match found {
            Ok(found) => message(&json!({ "found": found }), &[]),
            Err(why) => failure(why),
        }
    })
}

fn look_up(resolver: &Resolver, lookup: &Lookup) -> Option<Value> {
    match lookup {
        Lookup::Module { from, name } => {
            let found = resolver.resolve(Path::new(from), name).ok()?;
            Some(json!(found.into_path_buf().to_string_lossy()))
        }
        Lookup::Paths(path) => {
            let path = Path::new(path);
            let options = &resolver.resolve_tsconfig(path).ok()?.compiler_options;
            let base = match &options.base_url {
                Some(base) => base,
                None => path.parent().unwrap_or(path),
            };
            let paths: Vec<_> = options.paths.iter().flatten().collect();
            Some(json!({ "base": base.to_string_lossy(), "paths": paths }))
        }
    }
}

#[no_mangle]
pub extern "C" fn codemod_javascript_resolver_close(number: u64) {
    lock(&RESOLVERS).remove(&number);
}

/// A TypeScript checker, which starts with its first question.
struct Types {
    workspace: String,
    texts: Arc<FileTexts>,
    checker: OnceLock<Result<Checker, String>>,
}

static TYPES: LazyLock<Mutex<HashMap<u64, Arc<Types>>>> = LazyLock::new(Default::default);

fn types(number: u64) -> Result<Arc<Types>, String> {
    let types = lock(&TYPES).get(&number).cloned();
    types.ok_or_else(|| "there is no such checker".to_string())
}

/// Make a checker for the workspace at a path, and return its number.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_javascript_types_open(data: *const u8, len: usize) -> u64 {
    let types = Types {
        workspace: String::from_utf8_lossy(bytes(data, len)).into_owned(),
        texts: Arc::default(),
        checker: OnceLock::new(),
    };
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    lock(&TYPES).insert(number, Arc::new(types));
    number
}

/// Give a checker the text it reads for a file instead of the disk's: the
/// path, a line break, and the text. Returns 0 when it cannot.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_javascript_types_text(
    number: u64,
    data: *const u8,
    len: usize,
) -> u64 {
    let (Ok(types), Ok(input)) = (types(number), std::str::from_utf8(bytes(data, len))) else {
        return 0;
    };
    let Some((path, text)) = input.split_once('\n') else {
        return 0;
    };
    types.texts.set(Path::new(path), text);
    1
}

/// A question of TypeScript's API.
#[derive(Deserialize)]
struct Question {
    method: String,
    params: Value,
}

/// Ask a checker. The answer is JSON; for `getSourceFile` it is a table with
/// four words for each node (see [`encode_nodes`]), and the head has the
/// number that node handles call the file by and the numbers of [`KINDS`].
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_javascript_types_ask(
    number: u64,
    data: *const u8,
    len: usize,
) -> u64 {
    let input = bytes(data, len);
    answer(|| ask(number, input).unwrap_or_else(failure))
}

fn ask(number: u64, input: &[u8]) -> Result<Vec<u8>, String> {
    let (question, _) = read::<Question>(input)?;
    let types = types(number)?;
    let checker = types
        .checker
        .get_or_init(|| Checker::start(Path::new(&types.workspace), Arc::clone(&types.texts)));
    let checker = checker.as_ref().map_err(Clone::clone)?;
    let answer = checker.ask(&question.method, &question.params)?;
    if question.method != "getSourceFile" {
        return Ok(message(&json!({}), &answer));
    }
    // The answer is empty for a file the project does not have.
    let ast = BinaryAst::new(answer).ok_or("there is no such file")?;
    // As text: JSON numbers are not always read as whole ones.
    let kinds = KINDS.map(|kind| (format!("{kind:?}"), json!(kind as u32)));
    let kinds: serde_json::Map<_, _> = kinds.into_iter().collect();
    let head = json!({ "file": ast.file_id().to_string(), "kinds": kinds });
    Ok(message(&head, &encode_nodes(&ast)))
}

/// The kinds of nodes that questions tell apart. Their numbers change with
/// TypeScript.
const KINDS: [Kind; 7] = [
    Kind::Identifier,
    Kind::PrivateIdentifier,
    Kind::PropertyDeclaration,
    Kind::MethodDeclaration,
    Kind::GetAccessor,
    Kind::PropertyAssignment,
    Kind::ShorthandPropertyAssignment,
];

/// For each node its kind (times 2, or 1 for a list), where it starts and
/// ends in UTF-16 units, and one more than its parent, or 0.
fn encode_nodes(ast: &BinaryAst) -> Vec<u8> {
    let words = ast.nodes().flat_map(|node| {
        let kind = if node.is_list { 1 } else { node.kind << 1 };
        let parent = node.parent.map_or(0, |parent| parent + 1);
        [kind, node.pos, node.end, parent]
    });
    words.flat_map(u32::to_le_bytes).collect()
}

#[no_mangle]
pub extern "C" fn codemod_javascript_types_close(number: u64) {
    lock(&TYPES).remove(&number);
}

/// The text of a declaration file that is part of the checker, by its path.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_javascript_library(data: *const u8, len: usize) -> u64 {
    let path = String::from_utf8_lossy(bytes(data, len)).into_owned();
    answer(|| match library_text(Path::new(&path)) {
        Some(text) => message(&json!({}), text.as_bytes()),
        None => failure("there is none"),
    })
}
