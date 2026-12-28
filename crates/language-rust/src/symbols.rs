//! Definitions, references and types, answered by rust-analyzer.

use crate::facts::range_of;
use crate::workspace::RaWorkspace;
use language_core::{
    ByteRange, DefinitionKind, DefinitionResult, FileReferences, ReferencesResult, SymbolKind,
    SymbolLocation,
};
use ra_ap_hir::{HirDisplay, Semantics};
use ra_ap_ide::{FileId, FilePosition, FindAllRefsConfig, GotoDefinitionConfig, NavigationTarget};
use ra_ap_ide_db::{
    base_db::SourceDatabase,
    defs::{Definition, NameRefClass},
    ra_fixture::RaFixtureConfig,
    RootDatabase,
};
use ra_ap_syntax::{
    ast::{self, HasName},
    AstNode, NodeOrToken, SyntaxNode, TextRange, TextSize,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

fn fixture_config<'a>() -> RaFixtureConfig<'a> {
    RaFixtureConfig {
        disable_ra_fixture: true,
        ..RaFixtureConfig::default()
    }
}

fn symbol_kind(kind: Option<ra_ap_ide::SymbolKind>) -> SymbolKind {
    use ra_ap_ide::SymbolKind as Ra;
    match kind {
        Some(Ra::Function) => SymbolKind::Function,
        Some(Ra::Method) => SymbolKind::Method,
        Some(Ra::Struct | Ra::Union) => SymbolKind::Class,
        Some(Ra::Enum) => SymbolKind::Enum,
        Some(Ra::Variant) => SymbolKind::EnumMember,
        Some(Ra::Trait) => SymbolKind::Interface,
        Some(Ra::TypeAlias) => SymbolKind::Type,
        Some(Ra::Field) => SymbolKind::Property,
        Some(Ra::Module | Ra::CrateRoot) => SymbolKind::Namespace,
        Some(Ra::Const | Ra::Static) => SymbolKind::Constant,
        Some(Ra::ValueParam | Ra::SelfParam) => SymbolKind::Parameter,
        Some(Ra::TypeParam | Ra::ConstParam | Ra::LifetimeParam) => SymbolKind::TypeParameter,
        _ => SymbolKind::Variable,
    }
}

/// A call-sized query asks about the callee, not the receiver or module.
/// A query on the receiver or an argument still asks about that node.
fn query_offset(root: &SyntaxNode, range: TextRange) -> TextSize {
    let covering = root.covering_element(range);
    if let Some(node) = covering.as_node() {
        if let Some(name) = callee_name(node, range) {
            return name.syntax().text_range().start();
        }
    }
    let ident = covering
        .into_node()
        .into_iter()
        .flat_map(|node| node.descendants_with_tokens().collect::<Vec<_>>())
        .filter_map(NodeOrToken::into_token)
        .filter(|t| range.contains_range(t.text_range()))
        .find(|t| {
            t.kind() == ra_ap_syntax::SyntaxKind::IDENT || t.kind() == ra_ap_syntax::T![self]
        });
    ident
        .map(|t| t.text_range().start())
        .unwrap_or(range.start())
}

fn callee_name(node: &SyntaxNode, range: TextRange) -> Option<ast::NameRef> {
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        let receiver = call.receiver()?;
        let name = call.name_ref()?;
        // Tree-sitter also exposes the receiver and member as a field expression.
        return (range.start() == receiver.syntax().text_range().start()
            && range.contains_range(name.syntax().text_range()))
        .then_some(name);
    }
    let expr = if let Some(call) = ast::CallExpr::cast(node.clone()) {
        call.expr()?
    } else {
        ast::Expr::cast(node.clone())?
    };
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    let name = path.path()?.segment()?.name_ref()?;
    range
        .contains_range(name.syntax().text_range())
        .then_some(name)
}

fn location(ws: &RaWorkspace, nav: &NavigationTarget) -> Option<(PathBuf, String, SymbolLocation)> {
    let path = ws.path(nav.file_id)?;
    let content = ws.text(&path)?.to_string();
    let range = nav.focus_range.unwrap_or(nav.full_range);
    let location = SymbolLocation::new(
        path.clone(),
        range_of(range),
        symbol_kind(nav.kind),
        nav.name.as_str().to_string(),
    );
    Some((path, content, location))
}

/// Where the name at `range` of `path` is declared.
pub(crate) fn definition(
    ws: &RaWorkspace,
    path: &Path,
    range: ByteRange,
) -> Option<DefinitionResult> {
    let file_id = ws.file_id(path)?;
    let root = ws.ask(|a| a.parse(file_id)).syntax().clone();
    let range = TextRange::new(range.start.into(), range.end.into());
    let offset = query_offset(&root, range);
    let config = GotoDefinitionConfig {
        ra_fixture: fixture_config(),
    };
    let targets = ws
        .ask(|a| a.goto_definition(FilePosition { file_id, offset }, &config))?
        .info;
    // Prefer a declaration in the workspace over one in a dependency.
    let nav = targets
        .iter()
        .find(|nav| ws.path(nav.file_id).is_some_and(|p| ws.is_local(&p)))
        .or_else(|| targets.first())?;
    let (target, content, location) = location(ws, nav)?;
    let kind = if target == path {
        DefinitionKind::Local
    } else {
        DefinitionKind::External
    };
    Some(DefinitionResult {
        location,
        content: content.into(),
        kind,
        export_name: None,
    })
}

/// Every use of the name at `range` of `path`, in the workspace's files.
pub(crate) fn references(
    ws: &RaWorkspace,
    path: &Path,
    range: ByteRange,
    resolution_2_1: bool,
) -> ReferencesResult {
    let mut result = ReferencesResult::new();
    let Some(file_id) = ws.file_id(path) else {
        return result;
    };
    let root = ws.ask(|a| a.parse(file_id)).syntax().clone();
    let range = TextRange::new(range.start.into(), range.end.into());
    let offset = query_offset(&root, range);
    let config = FindAllRefsConfig {
        search_scope: None,
        ra_fixture: fixture_config(),
        exclude_imports: false,
        exclude_tests: false,
    };
    let Some(found) = ws.ask(|a| a.find_all_refs(FilePosition { file_id, offset }, &config)) else {
        return result;
    };
    let mut by_file: BTreeMap<PathBuf, Vec<SymbolLocation>> = BTreeMap::new();
    for search in found {
        let name = search
            .declaration
            .as_ref()
            .map(|d| d.nav.name.as_str().to_string())
            .unwrap_or_default();
        let kind = symbol_kind(search.declaration.as_ref().and_then(|d| d.nav.kind));
        if !resolution_2_1 && matches!(kind, SymbolKind::Function | SymbolKind::Method) {
            if let Some(declaration) = search.declaration.as_ref() {
                let nav = &declaration.nav;
                if let Some(range) = nav.focus_range {
                    if let Some(uses) = ws.macro_references().get(&(nav.file_id, range)) {
                        for &(file_id, range) in uses {
                            if let Some(file_path) = ws.path(file_id) {
                                by_file.entry(file_path.clone()).or_default().push(
                                    SymbolLocation::new(
                                        file_path,
                                        range_of(range),
                                        kind,
                                        name.clone(),
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
        for (file, ranges) in search.references {
            let Some(file_path) = ws.path(file) else {
                continue;
            };
            if !ws.is_local(&file_path) {
                continue;
            }
            for (range, _) in ranges {
                by_file
                    .entry(file_path.clone())
                    .or_default()
                    .push(SymbolLocation::new(
                        file_path.clone(),
                        range_of(range),
                        kind,
                        name.clone(),
                    ));
            }
        }
    }
    add_alias_uses(ws, &mut by_file);
    for (file_path, mut locations) in by_file {
        locations.sort_by_key(|l| (l.range.start, l.range.end));
        locations.dedup_by_key(|l| (l.range.start, l.range.end));
        let content = ws
            .text(&file_path)
            .map(|t| t.to_string())
            .unwrap_or_default();
        result.add_file(FileReferences::new(file_path, content, locations));
    }
    result
}

/// rust-analyzer's references stop at `use a::b as c`: the uses of `c` are
/// uses of `b`'s declaration, so they are added, with the alias itself, for
/// each reference that is the renamed path of a `use` (followed through
/// aliases of aliases).
fn add_alias_uses(ws: &RaWorkspace, by_file: &mut BTreeMap<PathBuf, Vec<SymbolLocation>>) {
    let uses: Vec<(FileId, SymbolLocation)> = by_file
        .iter()
        .filter_map(|(path, locations)| Some((ws.file_id(path)?, locations)))
        .flat_map(|(file, locations)| locations.iter().map(move |l| (file, l.clone())))
        .collect();
    for (file, range, of) in ws.with_db(|db| alias_uses(db, ws, &uses)) {
        let Some(path) = ws.path(file) else {
            continue;
        };
        let of = &uses[of].1;
        by_file
            .entry(path.clone())
            .or_default()
            .push(SymbolLocation::new(
                path,
                range_of(range),
                of.kind,
                of.name.clone(),
            ));
    }
}

/// For each of `uses` that is the path a `use ... as alias` renames: the
/// alias, and every use of it in the workspace's files, each with the index
/// in `uses` of the one it comes from.
///
/// The files are searched once for all the aliases found so far, then again
/// for the aliases of those. Each alias of a declaration is searched for
/// once, however many `use`s make it, so this ends without a limit (one
/// would leave uses out with no sign of it).
fn alias_uses(
    db: &RootDatabase,
    ws: &RaWorkspace,
    uses: &[(FileId, SymbolLocation)],
) -> Vec<(FileId, TextRange, usize)> {
    let mut found = Vec::new();
    let mut next: HashMap<FileId, Vec<(TextRange, usize)>> = HashMap::new();
    for (of, (file, location)) in uses.iter().enumerate() {
        let range = TextRange::new(location.range.start.into(), location.range.end.into());
        next.entry(*file).or_default().push((range, of));
    }
    let mut seen: HashSet<(FileId, TextRange)> = next
        .iter()
        .flat_map(|(file, ranges)| ranges.iter().map(|(range, _)| (*file, *range)))
        .collect();
    let mut followed: HashSet<(Definition, String)> = HashSet::new();
    loop {
        let mut aliases: HashMap<String, Vec<(Definition, usize)>> = HashMap::new();
        for (file, ranges) in std::mem::take(&mut next) {
            // One per file: it keeps every tree it parses.
            let sema = Semantics::new(db);
            let source = sema.parse_guess_edition(file);
            for (range, of) in ranges {
                let Some((alias, target)) = renamed_by_use(&sema, source.syntax(), range) else {
                    continue;
                };
                let alias_range = alias.syntax().text_range();
                if seen.insert((file, alias_range)) {
                    found.push((file, alias_range, of));
                }
                let alias = alias.text().to_string();
                if followed.insert((target, alias.clone())) {
                    aliases.entry(alias).or_default().push((target, of));
                }
            }
        }
        if aliases.is_empty() {
            return found;
        }
        for path in ws.local_files() {
            let Some(file) = ws.file_id(&path) else {
                continue;
            };
            if !names_any(db.file_text(file).text(db), &aliases) {
                continue;
            }
            let sema = Semantics::new(db);
            let root = sema.parse_guess_edition(file);
            for candidate in root.syntax().descendants().filter_map(ast::NameRef::cast) {
                let Some(targets) = aliases.get(candidate.text()) else {
                    continue;
                };
                let Some(NameRefClass::Definition(def, _)) =
                    NameRefClass::classify(&sema, &candidate)
                else {
                    continue;
                };
                let Some(&(_, of)) = targets.iter().find(|(target, _)| *target == def) else {
                    continue;
                };
                let range = candidate.syntax().text_range();
                if seen.insert((file, range)) {
                    found.push((file, range, of));
                    next.entry(file).or_default().push((range, of));
                }
            }
        }
    }
}

/// Whether a word of `text` is one of `names`: reads it once, however many
/// names there are.
fn names_any<T>(text: &str, names: &HashMap<String, T>) -> bool {
    let raw = names.keys().any(|name| name.starts_with("r#"));
    text.split(|c: char| c.is_ascii() && !c.is_ascii_alphanumeric() && c != '_')
        .any(|word| names.contains_key(word) || (raw && names.contains_key(&format!("r#{word}"))))
}

/// When the name at `range` is the path a `use ... as alias` renames: the
/// alias, and what the path names.
fn renamed_by_use<'db>(
    sema: &Semantics<'db, RootDatabase>,
    source: &SyntaxNode,
    range: TextRange,
) -> Option<(ast::Name, Definition<'db>)> {
    let name_ref = source
        .token_at_offset(range.start())
        .right_biased()?
        .parent_ancestors()
        .find_map(ast::NameRef::cast)?;
    let use_tree = name_ref.syntax().ancestors().find_map(ast::UseTree::cast)?;
    let renamed = use_tree.path()?.segment()?.name_ref()?;
    let alias = use_tree.rename()?.name()?;
    if renamed != name_ref {
        return None;
    }
    match NameRefClass::classify(sema, &name_ref)? {
        NameRefClass::Definition(target, _) => Some((alias, target)),
        _ => None,
    }
}

/// The type of the expression, pattern, name or type at `range`, as
/// rust-analyzer infers it; for a function, its signature.
pub(crate) fn type_of(ws: &RaWorkspace, path: &Path, range: ByteRange) -> Option<String> {
    let file_id = ws.file_id(path)?;
    ws.with_db(|db| type_in(db, file_id, range))
}

fn type_in(db: &RootDatabase, file_id: ra_ap_ide::FileId, range: ByteRange) -> Option<String> {
    let sema = Semantics::new(db);
    let source = sema.parse_guess_edition(file_id);
    let range = TextRange::new(range.start.into(), range.end.into());
    let covering = match source.syntax().covering_element(range) {
        NodeOrToken::Node(node) => node,
        NodeOrToken::Token(token) => token.parent()?,
    };
    let module = sema.file_to_module_def(file_id)?;
    let target = module.krate(db).to_display_target(db);
    for node in covering.ancestors() {
        if node.text_range() != range && !range.contains_range(node.text_range()) {
            break;
        }
        if let Some(expr) = ast::Expr::cast(node.clone()) {
            if let Some(info) = sema.type_of_expr(&expr) {
                return Some(
                    info.original
                        .display_truncated(db, None, target)
                        .to_string(),
                );
            }
        }
        if let Some(pat) = ast::IdentPat::cast(node.clone()) {
            if let Some(ty) = sema.type_of_binding_in_pat(&pat) {
                return Some(ty.display_truncated(db, None, target).to_string());
            }
        }
        if let Some(pat) = ast::Pat::cast(node.clone()) {
            if let Some(info) = sema.type_of_pat(&pat) {
                return Some(
                    info.original
                        .display_truncated(db, None, target)
                        .to_string(),
                );
            }
        }
        if let Some(param) = ast::SelfParam::cast(node.clone()) {
            if let Some(ty) = sema.type_of_self(&param) {
                return Some(ty.display_truncated(db, None, target).to_string());
            }
        }
        if let Some(function) = ast::Fn::cast(node.clone()) {
            let def = sema.to_def(&function)?;
            return Some(def.display(db, target).to_string());
        }
        if let Some(name) = ast::Name::cast(node.clone()) {
            // The name of a `let`, a parameter or a function.
            if let Some(parent) = name.syntax().parent() {
                if let Some(pat) = ast::IdentPat::cast(parent.clone()) {
                    if let Some(ty) = sema.type_of_binding_in_pat(&pat) {
                        return Some(ty.display_truncated(db, None, target).to_string());
                    }
                }
                if let Some(function) = ast::Fn::cast(parent) {
                    let def = sema.to_def(&function)?;
                    return Some(def.display(db, target).to_string());
                }
            }
        }
    }
    let ty = covering.ancestors().find_map(|node| {
        ast::Type::cast(node.clone())
            .or_else(|| ast::TypeAlias::cast(node).and_then(|alias| alias.ty()))
    })?;
    Some(
        sema.resolve_type(&ty)?
            .display_truncated(db, None, target)
            .to_string(),
    )
}
