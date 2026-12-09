//! Module resolution for Python codemods: what a dotted or relative name
//! resolves to, where a module's name lands, which name reaches a file, and
//! which files import one.
//!
//! Names resolve as [`PyFlow`] resolves them (the workspace root, `src/`
//! under it, the directories above the importing file, `__init__.py`
//! packages and `.pyi` stubs), then in a workspace virtualenv's
//! `site-packages`. File text comes through the provider's snapshot, so
//! answers describe the workspace as it was when the step started.

use crate::flow_host::PyFlow;
use language_core::{
    ByteRange, DefinitionKind, DefinitionResult, FlowEdgeKind, FlowNodeKind, Import, ImportKind,
    Importer, ImportersFile, ImportersResult, SemanticError, SemanticResult, SpecifierOptions,
    SpecifierStyle, SymbolKind, SymbolLocation, UnparsedFile,
};
use language_flow::query::FlowHost;
use language_flow::FileFlow;
use parking_lot::RwLock;
use rayon::prelude::*;
use ruff_python_ast::visitor::{walk_expr, walk_stmt, Visitor};
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_text_size::{Ranged, TextRange};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Virtualenv directories under the workspace root whose `site-packages`
/// are searched after the workspace.
const VENV_DIRS: &[&str] = &[".venv", "venv", "env"];

/// Calls that import the module their first argument names.
const DYNAMIC_CALLS: &[&str] = &["importlib.import_module", "import_module", "__import__"];

/// `patch` as it is usually spelled, alone or with `.dict` / `.multiple`.
const PATCH_CALLS: &[&str] = &["patch", "mock.patch", "unittest.mock.patch", "mocker.patch"];

/// pytest's `monkeypatch` calls that take a `"module.attr"` string.
const MONKEYPATCH_CALLS: &[&str] = &["monkeypatch.setattr", "monkeypatch.delattr"];

/// Every module reference in the workspace, built on the first `importers`
/// query and kept until the cache is cleared: a snapshot, as for `callers()`.
#[derive(Default)]
struct ImportersIndex {
    by_target: HashMap<PathBuf, Vec<(PathBuf, Importer)>>,
    /// The same references by the file that makes them, with their targets.
    by_file: HashMap<PathBuf, Vec<(PathBuf, Importer)>>,
    contents: HashMap<PathBuf, Arc<str>>,
    unparsed: Vec<UnparsedFile>,
}

/// What `importer_uses` found for a module's name.
type ImporterUses = Arc<Vec<(PathBuf, ByteRange)>>;

/// A file's import bindings and the content they were read from.
type ReadAliases = (Arc<str>, Arc<ImportAliases>);

/// The provider's module state: the importers table, and what references
/// queries keep between calls: each file's import bindings (by the content
/// they were read from), the importer uses of each name asked about, and
/// where the importers' imports resolve.
#[derive(Default)]
pub(crate) struct PyModules {
    importers: RwLock<Option<Arc<ImportersIndex>>>,
    aliases: RwLock<HashMap<PathBuf, ReadAliases>>,
    uses: RwLock<HashMap<(PathBuf, String), ImporterUses>>,
    /// Where the importers' imports resolve, kept with `uses` (see
    /// [`Modules::resolve_kept`]).
    resolved: RwLock<Resolved>,
}

/// `resolve_module` answers by the importing file's directory (all it
/// depends on): the canonical directory of each file asked from, and each
/// (directory, specifier) answer. An absolute name depends only on the
/// directory's search roots, which most directories share (the workspace
/// root and `src/` for every file of a package): its answer is kept by
/// those roots, so each name is looked up once, not once per directory.
#[derive(Default)]
struct Resolved {
    dirs: HashMap<PathBuf, Option<PathBuf>>,
    modules: HashMap<(PathBuf, String), Option<PathBuf>>,
    /// Each directory's search roots, as an index into `root_lists`.
    roots_of: HashMap<PathBuf, usize>,
    root_lists: Vec<Arc<[PathBuf]>>,
    root_list_ids: HashMap<Arc<[PathBuf]>, usize>,
    /// (search roots, absolute specifier) answers.
    absolute: HashMap<(usize, String), Option<PathBuf>>,
}

impl PyModules {
    /// A file changed: uses found so far may be stale.
    pub(crate) fn changed(&self) {
        self.uses.write().clear();
        *self.resolved.write() = Resolved::default();
    }

    pub(crate) fn clear(&self) {
        self.aliases.write().clear();
        self.uses.write().clear();
        *self.resolved.write() = Resolved::default();
        *self.importers.write() = None;
    }
}

/// Module queries over one provider: its flow host (for resolution), its
/// module state and its snapshot reader.
pub(crate) struct Modules<'a, F> {
    flow: &'a PyFlow,
    read: F,
    root: PathBuf,
    /// Roots a module is named from: the workspace root, `src/`, then
    /// virtualenv `site-packages`.
    naming_roots: Vec<PathBuf>,
    site_packages: Vec<PathBuf>,
}

impl<'a, F> Modules<'a, F>
where
    F: Fn(&Path) -> Option<Arc<str>> + Sync,
{
    /// Module queries need the workspace: an `Unsupported` error in file scope.
    pub(crate) fn new(flow: &'a PyFlow, read: F, operation: &str) -> SemanticResult<Self> {
        let Some(root) = flow.root() else {
            return Err(SemanticError::Unsupported {
                operation: operation.to_string(),
                reason: "it needs workspace scope (`--semantic-workspace <dir>` with \
                         `codemod jssg run`)"
                    .to_string(),
            });
        };
        let root = flow.canonical(root);
        let site_packages = site_packages(&root);
        let mut naming_roots = vec![root.clone()];
        let src = root.join("src");
        if src.is_dir() {
            naming_roots.push(src);
        }
        naming_roots.extend(site_packages.iter().cloned());
        Ok(Modules {
            flow,
            read,
            root,
            naming_roots,
            site_packages,
        })
    }

    /// The file `specifier` (`a.b`, `.models`, `..core.db`) resolves to from
    /// `from_file`, or None.
    pub(crate) fn resolve_module(&self, from_file: &Path, specifier: &str) -> Option<PathBuf> {
        if specifier.is_empty()
            || !specifier
                .chars()
                .all(|c| c == '.' || c == '_' || c.is_alphanumeric())
        {
            return None;
        }
        let from = self.flow.canonical(from_file);
        if let Some(found) = self.flow.module_path(&from, specifier) {
            return Some(found);
        }
        if specifier.starts_with('.') {
            return None;
        }
        let parts: Vec<&str> = specifier.split('.').filter(|p| !p.is_empty()).collect();
        self.site_packages
            .iter()
            .find_map(|root| PyFlow::module_file(root, &parts))
            .map(|found| self.flow.canonical(&found))
    }

    /// [`Self::resolve_module`], kept until a file changes: for the
    /// importers table and the importers' uses, which ask the same
    /// questions from every file of a directory (a re-exported name visits
    /// every importer of its package) and each takes file system lookups.
    /// What a specifier resolves to depends only on the directory of the
    /// (canonical) file it is written in.
    fn resolve_kept(&self, from_file: &Path, specifier: &str) -> Option<PathBuf> {
        let modules = &self.flow.modules;
        let dir = modules.resolved.read().dirs.get(from_file).cloned();
        let dir = match dir {
            Some(dir) => dir,
            None => {
                let dir = self
                    .flow
                    .canonical(from_file)
                    .parent()
                    .map(Path::to_path_buf);
                modules
                    .resolved
                    .write()
                    .dirs
                    .insert(from_file.to_path_buf(), dir.clone());
                dir
            }
        };
        let Some(dir) = dir else {
            return self.resolve_module(from_file, specifier);
        };
        let key = (dir, specifier.to_string());
        if let Some(found) = modules.resolved.read().modules.get(&key) {
            return found.clone();
        }
        let found = if is_absolute(specifier) {
            self.resolve_absolute(&key.0, specifier)
        } else {
            self.resolve_module(from_file, specifier)
        };
        modules.resolved.write().modules.insert(key, found.clone());
        found
    }

    /// [`Self::resolve_module`] of an absolute `specifier` from a file in
    /// the canonical directory `dir`: from its search roots, then
    /// virtualenv `site-packages`. Kept by the search roots.
    fn resolve_absolute(&self, dir: &Path, specifier: &str) -> Option<PathBuf> {
        let modules = &self.flow.modules;
        let roots = modules.resolved.read().roots_of.get(dir).copied();
        let roots = match roots {
            Some(roots) => roots,
            None => {
                let list: Arc<[PathBuf]> = self.flow.search_roots_in(Some(dir)).into();
                let mut resolved = modules.resolved.write();
                let next = resolved.root_lists.len();
                let id = *resolved
                    .root_list_ids
                    .entry(Arc::clone(&list))
                    .or_insert(next);
                if id == next {
                    resolved.root_lists.push(list);
                }
                resolved.roots_of.insert(dir.to_path_buf(), id);
                id
            }
        };
        let key = (roots, specifier.to_string());
        if let Some(found) = modules.resolved.read().absolute.get(&key) {
            return found.clone();
        }
        let list = Arc::clone(&modules.resolved.read().root_lists[roots]);
        let parts: Vec<&str> = specifier.split('.').filter(|p| !p.is_empty()).collect();
        let found = self.flow.absolute_module(&list, &parts).or_else(|| {
            self.site_packages
                .iter()
                .find_map(|root| PyFlow::module_file(root, &parts))
                .map(|found| self.flow.canonical(&found))
        });
        modules.resolved.write().absolute.insert(key, found.clone());
        found
    }

    /// Where `name` of the module at `module_path` lands: its definition,
    /// following `from x import y` re-exports, `import a.b as c`, star
    /// imports and `__init__.py` chains; a submodule (`from pkg import mod`)
    /// lands on its file. The import itself when its module does not
    /// resolve. None when the module has no such name.
    pub(crate) fn resolve_export(
        &self,
        module_path: &Path,
        name: &str,
    ) -> Option<DefinitionResult> {
        let module = self.module_file_of(module_path)?;
        self.export_in(&module, name, &mut HashSet::new())
    }

    fn export_in(
        &self,
        module: &Path,
        name: &str,
        seen: &mut HashSet<(PathBuf, String)>,
    ) -> Option<DefinitionResult> {
        if !seen.insert((module.to_path_buf(), name.to_string())) {
            return None;
        }
        let content = (self.read)(module)?;
        let parsed = ruff_python_parser::parse_module(&content).ok();
        let bindings = parsed
            .as_ref()
            .map(|parsed| module_bindings(&parsed.syntax().body))
            .unwrap_or_default();
        if let Some(binding) = bindings.named(name) {
            let found = self.landing(module, &content, binding, seen);
            if found.is_some() {
                return found;
            }
        }
        // `from x import *` brings in x's public names (its `__all__`), the
        // later star import first. One whose module does not resolve may
        // bring in anything: the ones before it are not asked.
        for star in bindings.stars.iter().rev() {
            let Some(next) = self.resolve_module(module, star) else {
                break;
            };
            let brings = self
                .flow
                .flow(&next)
                .is_none_or(|flow| star_brings(flow.star_exports.as_deref(), name));
            if !brings {
                continue;
            }
            if let Some(found) = self.export_in(&next, name, seen) {
                return Some(found);
            }
        }
        // `from pkg import mod`: the submodule, when the package binds no `mod`.
        if is_package_init(module) {
            let dir = module.parent()?;
            if let Some(sub) = PyFlow::module_file(dir, &[name]) {
                return self.module_definition(&self.flow.canonical(&sub));
            }
        }
        None
    }

    /// Where `binding`, bound at the top of `module`, lands: its own name
    /// for a definition; for an import, what the import names, or the
    /// import itself when its module does not resolve.
    fn landing(
        &self,
        module: &Path,
        content: &str,
        binding: &Binding,
        seen: &mut HashSet<(PathBuf, String)>,
    ) -> Option<DefinitionResult> {
        match &binding.what {
            What::Defined(kind) => Some(definition(
                module,
                content,
                binding.range,
                *kind,
                &binding.name,
                DefinitionKind::External,
            )),
            What::From {
                module: from,
                name: imported,
            } => {
                // `from . import mod`, `from pkg import mod`: the submodule.
                let submodule = self.resolve_module(module, &join_specifier(from, imported));
                match (submodule, self.resolve_module(module, from)) {
                    (Some(sub), _) => self.module_definition(&sub),
                    (None, Some(next)) => self.export_in(&next, imported, seen),
                    (None, None) => Some(definition(
                        module,
                        content,
                        binding.range,
                        SymbolKind::Import,
                        &binding.name,
                        DefinitionKind::Import,
                    )),
                }
            }
            What::Module(specifier) => match self.resolve_module(module, specifier) {
                Some(target) => self.module_definition(&target),
                None => Some(definition(
                    module,
                    content,
                    binding.range,
                    SymbolKind::Import,
                    &binding.name,
                    DefinitionKind::Import,
                )),
            },
        }
    }

    /// Where the import binding whose bound name is at `range` in `file`
    /// leads, anywhere in the file (a function's own imports too). None
    /// when no import binds a name there.
    pub(crate) fn follow_import(&self, file: &Path, range: ByteRange) -> Option<DefinitionResult> {
        let file = self.flow.canonical(file);
        let content = (self.read)(&file)?;
        let parsed = ruff_python_parser::parse_module(&content).ok()?;
        let mut finder = ImportAt {
            range: TextRange::new(range.start.into(), range.end.into()),
            found: None,
        };
        finder.visit_body(&parsed.syntax().body);
        let binding = finder.found?;
        self.landing(&file, &content, &binding, &mut HashSet::new())
    }

    /// Where the member at `range` of an imported module lands: `get` in
    /// `h.get()` after `import a.b as h` (or `from a import b as h`, `b` a
    /// submodule), `c` in `a.b.c` after `import a.b`. None when the chain
    /// does not start at an import of a workspace module.
    pub(crate) fn follow_member(&self, file: &Path, range: ByteRange) -> Option<DefinitionResult> {
        let file = self.flow.canonical(file);
        let content = (self.read)(&file)?;
        let parsed = ruff_python_parser::parse_module(&content).ok()?;
        let range = TextRange::new(range.start.into(), range.end.into());
        let mut finder = MemberAt { range, found: None };
        finder.visit_body(&parsed.syntax().body);
        let parts = finder.found?;
        let (base, rest) = parts.split_first()?;
        let (member, middle) = rest.split_last()?;
        let mut imports = ImportBindings::default();
        imports.visit_body(&parsed.syntax().body);
        // The import of `base` that reaches the use: the last one before it.
        let binding = imports
            .0
            .iter()
            .rev()
            .filter(|binding| binding.name == *base)
            .find(|binding| binding.range.start() < range.start())?;
        let mut specifier = match &binding.what {
            What::Module(specifier) => specifier.clone(),
            What::From { module, name } => join_specifier(module, name),
            What::Defined(_) => return None,
        };
        for part in middle {
            specifier = join_specifier(&specifier, part);
        }
        let module = self.resolve_module(&file, &specifier)?;
        self.export_in(&module, member, &mut HashSet::new())
    }

    /// Where the name at `range` lands when no scope of `file` binds it
    /// and the file has star imports: the declaration the later star import
    /// that brings it in leads to, `Some(None)` when none brings it in.
    /// None when this does not apply or is not known (a star import of a
    /// module outside the workspace comes before any that brings it in).
    pub(crate) fn follow_unbound(
        &self,
        file: &Path,
        range: ByteRange,
    ) -> Option<Option<DefinitionResult>> {
        let file = self.flow.canonical(file);
        let flow = self.flow.flow(&file)?;
        if flow.star_imports.is_empty() {
            return None;
        }
        let node = &flow.nodes[flow.exact(range)? as usize];
        if node.kind != FlowNodeKind::Global {
            return None;
        }
        let name = node.name.as_deref()?;
        match self.flow.star_provider(&file, name).ok()? {
            Some(module) => Some(self.export_in(&module, name, &mut HashSet::new())),
            None => Some(None),
        }
    }

    /// Whether `range` in `module` is where the module binds `name` at its
    /// top level, as other modules import it.
    pub(crate) fn is_top_level(&self, module: &Path, name: &str, range: ByteRange) -> bool {
        let module = self.flow.canonical(module);
        self.resolve_export(&module, name).is_some_and(|found| {
            found.location.file_path == module && found.location.range == range
        })
    }

    /// The places outside `module` that use `name`, bound at its top level,
    /// through imports, found with the provider's own module resolution
    /// (each importer's module resolves from where it sits): `from m import
    /// x [as y]` and the uses of its binding, `m.x` after `import m [as
    /// h]` or `from pkg import m`, and uses of `x` brought in by `from m
    /// import *`. A module that re-exports the name (a package `__init__`,
    /// a star import) passes it on to its own importers.
    pub(crate) fn importer_uses(&self, module: &Path, name: &str) -> ImporterUses {
        let module = self.flow.canonical(module);
        let key = (module, name.to_string());
        if let Some(found) = self.flow.modules.uses.read().get(&key) {
            return Arc::clone(found);
        }
        let found = Arc::new(self.find_importer_uses(&key.0, name));
        self.flow
            .modules
            .uses
            .write()
            .insert(key, Arc::clone(&found));
        found
    }

    fn find_importer_uses(&self, module: &Path, name: &str) -> Vec<(PathBuf, ByteRange)> {
        // Enough for long re-export chains; a real program has few hops.
        const MAX_MODULES: usize = 256;
        let index = self.index();
        let module = module.to_path_buf();
        let mut queue = vec![(module.clone(), name.to_string())];
        let mut done: HashSet<(PathBuf, String)> = HashSet::new();
        let mut out: Vec<(PathBuf, ByteRange)> = Vec::new();
        while let Some((target, name)) = queue.pop() {
            if done.len() >= MAX_MODULES || !done.insert((target.clone(), name.clone())) {
                continue;
            }
            let mut importers: Vec<&PathBuf> = index
                .by_target
                .get(&target)
                .into_iter()
                .flatten()
                .map(|(file, _)| file)
                .collect();
            importers.dedup();
            importers.retain(|file| **file != target && **file != module);
            // Each importer on its own (the first visit parses it), taken
            // in order.
            let found: Vec<Uses> = importers
                .par_iter()
                .map(|file| self.uses_in(file, &target, &name))
                .collect();
            for (file, found) in importers.into_iter().zip(found) {
                out.extend(found.ranges.into_iter().map(|range| (file.clone(), range)));
                queue.extend(found.passed_on.into_iter().map(|name| (file.clone(), name)));
            }
        }
        out.sort_by(|a, b| (&a.0, a.1.start, a.1.end).cmp(&(&b.0, b.1.start, b.1.end)));
        out.dedup();
        out
    }

    /// Every import binding in `file` (at `content`), parsed once per
    /// content. None when the file does not parse.
    fn import_aliases(&self, file: &Path, content: &Arc<str>) -> Option<Arc<ImportAliases>> {
        if let Some((read, aliases)) = self.flow.modules.aliases.read().get(file) {
            if Arc::ptr_eq(read, content) || **read == **content {
                return Some(Arc::clone(aliases));
            }
        }
        let parsed = ruff_python_parser::parse_module(content).ok()?;
        let mut imports = ImportAliases::default();
        imports.visit_body(&parsed.syntax().body);
        let imports = Arc::new(imports);
        self.flow.modules.aliases.write().insert(
            file.to_path_buf(),
            (Arc::clone(content), Arc::clone(&imports)),
        );
        Some(imports)
    }

    /// The uses of `name` of the module `target` in `file`, which imports it.
    fn uses_in(&self, file: &Path, target: &Path, name: &str) -> Uses {
        let mut uses = Uses::default();
        let Some(content) = (self.read)(file) else {
            return uses;
        };
        // Every use found below is spelled `name` in the file (an import of
        // it, an attribute, a global), and so is every name passed on but
        // through a star import. A file without that text and without a
        // star import has none and is not parsed. Only for ASCII text: the
        // parser normalizes other identifiers (NFKC).
        let spelled = !content.is_ascii() || content.contains(name);
        if !spelled && !may_import_star(&content) {
            return uses;
        }
        let Some(flow) = self.flow.flow(file) else {
            return uses;
        };
        if !spelled {
            self.star_uses(file, target, name, &flow, &mut uses);
            return uses;
        }
        let Some(imports) = self.import_aliases(file, &content) else {
            return uses;
        };
        let resolves_to_target =
            |specifier: &str| self.resolve_kept(file, specifier).as_deref() == Some(target);
        for alias in &imports.0 {
            let node = flow.exact(byte_range(alias.binding.range));
            let module_level = node.is_some()
                && flow.module_bindings.get(alias.binding.name.as_str()) == node.as_ref();
            match &alias.binding.what {
                What::From {
                    module,
                    name: imported,
                } => {
                    let joined = join_specifier(module, imported);
                    if resolves_to_target(&joined) {
                        // `from pkg import m`: `m` is the module.
                        if let Some(node) = node {
                            member_uses(&flow, &content, node, name, &mut uses.ranges);
                        }
                    } else if imported == name
                        && self.resolve_kept(file, &joined).is_none()
                        && resolves_to_target(module)
                    {
                        uses.ranges.push(byte_range(alias.name));
                        uses.ranges.push(byte_range(alias.binding.range));
                        if let Some(node) = node {
                            reads(&flow, node, &mut uses.ranges);
                        }
                        if module_level {
                            uses.passed_on.push(alias.binding.name.clone());
                        }
                    }
                }
                What::Module(specifier) => {
                    let Some(node) = node else {
                        continue;
                    };
                    let mut stack = vec![(node, specifier.clone(), 0)];
                    while let Some((at, specifier, depth)) = stack.pop() {
                        if resolves_to_target(&specifier) {
                            member_uses(&flow, &content, at, name, &mut uses.ranges);
                            continue;
                        }
                        if depth >= 4 {
                            continue;
                        }
                        for (member, attribute) in members(&flow, at) {
                            stack.push((member, join_specifier(&specifier, &attribute), depth + 1));
                        }
                    }
                }
                What::Defined(_) => {}
            }
        }
        self.star_uses(file, target, name, &flow, &mut uses);
        uses
    }

    /// `name` of `target` brought into `file` by a star import: its uses
    /// there, and it is passed on to the file's importers.
    fn star_uses(&self, file: &Path, target: &Path, name: &str, flow: &FileFlow, uses: &mut Uses) {
        if !flow.star_imports.is_empty()
            && !flow.module_bindings.contains_key(name)
            && self
                .flow
                .star_provider(file, name)
                .ok()
                .flatten()
                .as_deref()
                == Some(target)
        {
            for node in &flow.nodes {
                if node.kind == FlowNodeKind::Global && node.name.as_deref() == Some(name) {
                    uses.ranges.push(node.range);
                }
            }
            uses.passed_on.push(name.to_string());
        }
    }

    /// A module as a definition: the whole file.
    fn module_definition(&self, module: &Path) -> Option<DefinitionResult> {
        let content = (self.read)(module)?;
        let name = self
            .dotted_names(module)
            .into_iter()
            .next()
            .unwrap_or_else(|| module_stem(module));
        let range = ByteRange::new(0, content.len() as u32);
        let mut result = DefinitionResult::new(
            SymbolLocation::new(module.to_path_buf(), range, SymbolKind::Namespace, name),
            content.to_string(),
            DefinitionKind::External,
        );
        result.export_name = None;
        Some(result)
    }

    /// A specifier `from_file` can import `target` with, checked by
    /// resolving it back. Absolute dotted names count as the alias style,
    /// relative ones (`.models`) as the relative style. Without a
    /// preference: absolute when `from_file` itself is importable from a
    /// search root, relative otherwise.
    pub(crate) fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &SpecifierOptions,
    ) -> Option<String> {
        let from = self.flow.canonical(from_file);
        let target = self.module_file_of(target)?;
        let from_names = self.dotted_names(&from);

        let mut candidates: Vec<(String, bool)> = self
            .dotted_names(&target)
            .into_iter()
            .map(|name| (name, false))
            .collect();
        // A script run directly imports from its own directory.
        if from_names.is_empty() {
            if let Some(dir) = from.parent() {
                if let Some(name) = dotted_name(&target, dir) {
                    candidates.push((name, false));
                }
            }
        }
        if let Some(relative) = relative_specifier(&from, &target) {
            let dots = relative.chars().take_while(|c| *c == '.').count();
            // A relative import cannot climb above its top-level package.
            let allowed = match from_names.first() {
                Some(own) => {
                    let depth = own.split('.').count() - usize::from(!is_package_init(&from));
                    dots <= depth
                }
                None => from
                    .parent()
                    .is_some_and(|dir| dir.join("__init__.py").is_file()),
            };
            if allowed {
                candidates.push((relative, true));
            }
        }

        let mut seen = HashSet::new();
        candidates.retain(|(specifier, _)| {
            seen.insert(specifier.clone())
                && self.resolve_module(&from, specifier).as_ref() == Some(&target)
        });

        let like = options.like.as_deref();
        let want_relative = match (like, options.prefer) {
            (Some(like), _) => like.starts_with('.'),
            (None, Some(style)) => style == SpecifierStyle::Relative,
            (None, None) => from_names.is_empty(),
        };
        let common = |specifier: &str| {
            like.map_or(0, |like| {
                specifier
                    .chars()
                    .zip(like.chars())
                    .take_while(|(a, b)| a == b)
                    .count()
            })
        };
        candidates
            .into_iter()
            .min_by_key(|(specifier, relative)| {
                (
                    *relative != want_relative,
                    std::cmp::Reverse(common(specifier)),
                    specifier.len(),
                    specifier.clone(),
                )
            })
            .map(|(specifier, _)| specifier)
    }

    /// The dotted names other code imports `file` with from the workspace's
    /// search roots (and virtualenv `site-packages`), each checked by
    /// resolving it. Empty when the file is not importable.
    pub(crate) fn public_specifiers(&self, file: &Path) -> Vec<String> {
        let Some(file) = self.module_file_of(file) else {
            return Vec::new();
        };
        let probe = self.root.join("__probe__.py");
        let mut names: Vec<String> = self
            .dotted_names(&file)
            .into_iter()
            .filter(|name| self.resolve_module(&probe, name).as_ref() == Some(&file))
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Every place in the workspace that refers to the module at `target`.
    pub(crate) fn importers(&self, target: &Path) -> ImportersResult {
        let Some(target) = self.module_file_of(target) else {
            return ImportersResult::default();
        };
        let index = self.index();
        let mut files: Vec<ImportersFile> = Vec::new();
        for (file, importer) in index.by_target.get(&target).into_iter().flatten() {
            match files.last_mut() {
                Some(last) if &last.file_path == file => last.importers.push(importer.clone()),
                _ => files.push(ImportersFile {
                    file_path: file.clone(),
                    content: index
                        .contents
                        .get(file)
                        .map(|c| c.to_string())
                        .unwrap_or_default(),
                    importers: vec![importer.clone()],
                }),
            }
        }
        ImportersResult {
            files,
            unparsed: index.unparsed.clone(),
        }
    }

    /// The workspace modules `file` refers to, from the importers table:
    /// installed packages (virtual environments, `site-packages`) are left
    /// out.
    pub(crate) fn imports(&self, file: &Path) -> Vec<Import> {
        let file = self.flow.canonical(file);
        self.index()
            .by_file
            .get(&file)
            .into_iter()
            .flatten()
            .filter(|(target, _)| self.flow.in_workspace(target))
            .map(|(target, importer)| Import {
                range: importer.range,
                kind: importer.kind,
                specifier: importer.specifier.clone(),
                target: target.clone(),
            })
            .collect()
    }

    fn index(&self) -> Arc<ImportersIndex> {
        if let Some(index) = self.flow.modules.importers.read().as_ref() {
            return Arc::clone(index);
        }
        let built = Arc::new(self.build_index());
        let mut slot = self.flow.modules.importers.write();
        Arc::clone(slot.get_or_insert(built))
    }

    fn build_index(&self) -> ImportersIndex {
        let mut files = self.flow.workspace_files();
        files.sort();
        type FileRefs = (PathBuf, Arc<str>, Result<Vec<(PathBuf, Importer)>, String>);
        let per_file: Vec<FileRefs> = files
            .into_par_iter()
            .filter_map(|file| {
                let content = (self.read)(&file)?;
                let refs = ruff_python_parser::parse_module(&content)
                    .map_err(|e| e.to_string())
                    .map(|parsed| self.file_refs(&file, &parsed.syntax().body));
                Some((file, content, refs))
            })
            .collect();
        let mut index = ImportersIndex::default();
        for (file, content, refs) in per_file {
            let refs = match refs {
                Ok(refs) => refs,
                Err(message) => {
                    index.unparsed.push(UnparsedFile {
                        file_path: file,
                        message,
                    });
                    continue;
                }
            };
            if refs.is_empty() {
                continue;
            }
            for (target, importer) in &refs {
                index
                    .by_target
                    .entry(target.clone())
                    .or_default()
                    .push((file.clone(), importer.clone()));
            }
            index.by_file.insert(file.clone(), refs);
            index.contents.insert(file, content);
        }
        index
    }

    /// The module references in one file, each with the module it reaches.
    fn file_refs(&self, file: &Path, body: &[Stmt]) -> Vec<(PathBuf, Importer)> {
        let mut collector = Collector::default();
        collector.visit_body(body);
        let mut memo: HashMap<String, Option<PathBuf>> = HashMap::new();
        let mut resolve = |specifier: &str| {
            memo.entry(specifier.to_string())
                .or_insert_with(|| self.resolve_kept(file, specifier))
                .clone()
        };
        let mut refs: Vec<(PathBuf, Importer)> = collector
            .refs
            .into_iter()
            .filter_map(|found| {
                let target = found.modules.iter().find_map(|m| resolve(m))?;
                Some((
                    target,
                    Importer {
                        range: found.range,
                        kind: found.kind,
                        specifier: found.specifier,
                    },
                ))
            })
            .collect();
        refs.sort_by_key(|(_, i)| (i.range.start, i.range.end));
        refs.dedup_by(|a, b| a.0 == b.0 && a.1.range == b.1.range);
        refs
    }

    /// The module file `path` names: the file, or a package directory's
    /// `__init__.py`.
    fn module_file_of(&self, path: &Path) -> Option<PathBuf> {
        let path = self.flow.canonical(path);
        if path.is_dir() {
            return PyFlow::module_file(&path, &[]).map(|init| self.flow.canonical(&init));
        }
        Some(path)
    }

    /// `file`'s dotted names from the naming roots. A root inside another
    /// (`src/` in the workspace root) names the files under it alone.
    fn dotted_names(&self, file: &Path) -> Vec<String> {
        self.naming_roots
            .iter()
            .filter(|root| {
                !self.naming_roots.iter().any(|inner| {
                    inner != *root && inner.starts_with(root) && file.starts_with(inner)
                })
            })
            .filter_map(|root| dotted_name(file, root))
            .collect()
    }
}

/// `file`'s dotted module name relative to `root`: `a/b/c.py` is `a.b.c`,
/// `a/b/__init__.py` is `a.b`. None outside `root` or when a part is not an
/// identifier.
fn dotted_name(file: &Path, root: &Path) -> Option<String> {
    let relative = file.strip_prefix(root).ok()?;
    let mut parts: Vec<String> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    let last = parts.pop()?;
    let stem = last
        .strip_suffix(".py")
        .or_else(|| last.strip_suffix(".pyi"))?;
    if stem != "__init__" {
        parts.push(stem.to_string());
    }
    if parts.is_empty() || !parts.iter().all(|p| is_identifier(p)) {
        return None;
    }
    Some(parts.join("."))
}

/// The relative specifier from `from`'s package to `target`: `.models`,
/// `..core.db`, `.` for the package itself.
fn relative_specifier(from: &Path, target: &Path) -> Option<String> {
    let from_dir: Vec<_> = from.parent()?.components().collect();
    let module: PathBuf = if is_package_init(target) {
        target.parent()?.to_path_buf()
    } else {
        let stem = target.file_stem()?;
        target.parent()?.join(stem)
    };
    let module: Vec<_> = module.components().collect();
    let common = from_dir
        .iter()
        .zip(&module)
        .take_while(|(a, b)| a == b)
        .count();
    let dots = from_dir.len() - common + 1;
    let rest: Vec<String> = module[common..]
        .iter()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    if !rest.iter().all(|p| is_identifier(p)) {
        return None;
    }
    Some(format!("{}{}", ".".repeat(dots), rest.join(".")))
}

/// Whether `specifier` is an absolute dotted name [`Modules::resolve_module`]
/// looks up from the search roots: not relative, not empty, and only name
/// characters (anything else resolves to nothing).
fn is_absolute(specifier: &str) -> bool {
    !specifier.is_empty()
        && !specifier.starts_with('.')
        && specifier
            .chars()
            .all(|c| c == '.' || c == '_' || c.is_alphanumeric())
}

/// `site-packages` of the workspace's virtualenvs.
fn site_packages(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for venv in VENV_DIRS {
        let venv = root.join(venv);
        let windows = venv.join("Lib").join("site-packages");
        if windows.is_dir() {
            found.push(windows);
        }
        let Ok(entries) = std::fs::read_dir(venv.join("lib")) else {
            continue;
        };
        let mut pythons: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("python"))
            .map(|e| e.path().join("site-packages"))
            .filter(|p| p.is_dir())
            .collect();
        pythons.sort();
        found.extend(pythons);
    }
    found
        .into_iter()
        .map(|p| p.canonicalize().unwrap_or(p))
        .collect()
}

/// Whether `content` may have a `from m import *`: an `import` keyword,
/// then only white space and line continuations, then `*`. Never false for
/// a file that has one.
fn may_import_star(content: &str) -> bool {
    content.match_indices('*').any(|(at, _)| {
        let before = content[..at].trim_end_matches(|c: char| c.is_whitespace() || c == '\\');
        before.ends_with("import")
            && !before[..before.len() - "import".len()]
                .ends_with(|c: char| c.is_alphanumeric() || c == '_')
    })
}

fn is_package_init(path: &Path) -> bool {
    path.file_stem().is_some_and(|stem| stem == "__init__")
}

fn module_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn is_identifier(part: &str) -> bool {
    let mut chars = part.chars();
    chars.next().is_some_and(|c| c == '_' || c.is_alphabetic())
        && chars.all(|c| c == '_' || c.is_alphanumeric())
}

fn byte_range(range: TextRange) -> ByteRange {
    ByteRange::new(range.start().to_u32(), range.end().to_u32())
}

fn definition(
    module: &Path,
    content: &str,
    range: TextRange,
    kind: SymbolKind,
    name: &str,
    definition_kind: DefinitionKind,
) -> DefinitionResult {
    let mut result = DefinitionResult::new(
        SymbolLocation::new(
            module.to_path_buf(),
            byte_range(range),
            kind,
            name.to_string(),
        ),
        content.to_string(),
        definition_kind,
    );
    result.export_name = Some(name.to_string());
    result
}

/// `module` and `name` joined as one specifier: `a` + `b` is `a.b`, `..` +
/// `b` is `..b`.
fn join_specifier(module: &str, name: &str) -> String {
    if module.is_empty() || module.ends_with('.') {
        format!("{module}{name}")
    } else {
        format!("{module}.{name}")
    }
}

// --- What a module binds at its top level -------------------------------

#[derive(Debug)]
enum What {
    /// `def`, `class`, an assignment.
    Defined(SymbolKind),
    /// `from module import name [as binding]`.
    From { module: String, name: String },
    /// `import a.b as c` (the module `a.b`), `import a.b` (binds `a`).
    Module(String),
}

#[derive(Debug)]
struct Binding {
    name: String,
    /// The binding's name as written.
    range: TextRange,
    what: What,
    /// Bound only in an `except` handler: a fallback.
    fallback: bool,
}

#[derive(Default)]
struct Bindings {
    bindings: Vec<Binding>,
    /// Modules of `from m import *`.
    stars: Vec<String>,
}

impl Bindings {
    /// The binding that holds `name` after the module runs: the last one,
    /// with `except` fallbacks only when nothing else binds it.
    fn named(&self, name: &str) -> Option<&Binding> {
        let all: Vec<&Binding> = self.bindings.iter().filter(|b| b.name == name).collect();
        all.iter()
            .rev()
            .find(|b| !b.fallback)
            .or_else(|| all.last())
            .copied()
    }
}

fn module_bindings(body: &[Stmt]) -> Bindings {
    let mut out = Bindings::default();
    collect_bindings(body, false, &mut out);
    out
}

/// A module's star imports (the modules of its top-level `from m import
/// *`, in order) and the names a star import of it brings in when it lists
/// them: a literal `__all__` list or tuple of strings, with literal
/// `+=`, `.extend()` and `.append()`. None when `__all__` is missing or
/// built some other way.
pub(crate) fn star_facts(body: &[Stmt]) -> (Vec<String>, Option<Vec<String>>) {
    let stars = module_bindings(body).stars;
    let mut all = AllNames::Missing;
    literal_all(body, &mut all);
    let all = match all {
        AllNames::Listed(names) => Some(names),
        AllNames::Missing | AllNames::Dynamic => None,
    };
    (stars, all)
}

enum AllNames {
    Missing,
    Listed(Vec<String>),
    Dynamic,
}

fn literal_all(body: &[Stmt], all: &mut AllNames) {
    /// The strings of a list or tuple literal of strings.
    fn strings(expr: &Expr) -> Option<Vec<String>> {
        let elements = match expr {
            Expr::List(list) => &list.elts,
            Expr::Tuple(tuple) => &tuple.elts,
            _ => return None,
        };
        elements
            .iter()
            .map(|element| match element {
                Expr::StringLiteral(s) => Some(s.value.to_str().to_string()),
                _ => None,
            })
            .collect()
    }
    fn is_all(expr: &Expr) -> bool {
        matches!(expr, Expr::Name(name) if name.id.as_str() == "__all__")
    }
    let extend = |all: &mut AllNames, more: Option<Vec<String>>| {
        *all = match (std::mem::replace(all, AllNames::Dynamic), more) {
            (AllNames::Listed(mut names), Some(more)) => {
                names.extend(more);
                AllNames::Listed(names)
            }
            _ => AllNames::Dynamic,
        };
    };
    for stmt in body {
        match stmt {
            Stmt::Assign(assign) if assign.targets.iter().any(is_all) => {
                *all = match strings(&assign.value) {
                    Some(names) if assign.targets.len() == 1 => AllNames::Listed(names),
                    _ => AllNames::Dynamic,
                };
            }
            Stmt::AnnAssign(assign) if is_all(&assign.target) => {
                *all = match assign.value.as_deref().and_then(strings) {
                    Some(names) => AllNames::Listed(names),
                    None => AllNames::Dynamic,
                };
            }
            Stmt::AugAssign(assign) if is_all(&assign.target) => {
                let more = (assign.op == ast::Operator::Add)
                    .then(|| strings(&assign.value))
                    .flatten();
                extend(all, more);
            }
            Stmt::Expr(expr) => {
                let Expr::Call(call) = expr.value.as_ref() else {
                    continue;
                };
                let Expr::Attribute(method) = call.func.as_ref() else {
                    continue;
                };
                if !is_all(&method.value) {
                    continue;
                }
                let args = &call.arguments.args;
                let more = match (method.attr.as_str(), args.first()) {
                    ("extend", Some(arg)) if args.len() == 1 => strings(arg),
                    ("append", Some(Expr::StringLiteral(s))) if args.len() == 1 => {
                        Some(vec![s.value.to_str().to_string()])
                    }
                    _ => None,
                };
                extend(all, more);
            }
            Stmt::If(if_stmt) => {
                literal_all(&if_stmt.body, all);
                for clause in &if_stmt.elif_else_clauses {
                    literal_all(&clause.body, all);
                }
            }
            Stmt::Try(try_stmt) => {
                literal_all(&try_stmt.body, all);
                for handler in &try_stmt.handlers {
                    let ast::ExceptHandler::ExceptHandler(handler) = handler;
                    literal_all(&handler.body, all);
                }
                literal_all(&try_stmt.orelse, all);
                literal_all(&try_stmt.finalbody, all);
            }
            _ => {}
        }
    }
}

/// Whether a star import of a module with these `__all__` names (None: no
/// literal `__all__`) brings in `name`.
pub(crate) fn star_brings(all: Option<&[impl AsRef<str>]>, name: &str) -> bool {
    match all {
        Some(names) => names.iter().any(|listed| listed.as_ref() == name),
        None => !name.starts_with('_'),
    }
}

fn collect_bindings(body: &[Stmt], fallback: bool, out: &mut Bindings) {
    let bind = |out: &mut Bindings, name: &str, range: TextRange, what: What| {
        out.bindings.push(Binding {
            name: name.to_string(),
            range,
            what,
            fallback,
        })
    };
    for stmt in body {
        match stmt {
            Stmt::FunctionDef(def) => bind(
                out,
                def.name.as_str(),
                def.name.range,
                What::Defined(SymbolKind::Function),
            ),
            Stmt::ClassDef(class) => bind(
                out,
                class.name.as_str(),
                class.name.range,
                What::Defined(SymbolKind::Class),
            ),
            Stmt::Assign(assign) => {
                for target in &assign.targets {
                    bind_targets(target, fallback, out);
                }
            }
            Stmt::AnnAssign(assign) => bind_targets(&assign.target, fallback, out),
            Stmt::AugAssign(assign) => bind_targets(&assign.target, fallback, out),
            Stmt::TypeAlias(alias) => {
                if let Expr::Name(name) = alias.name.as_ref() {
                    bind(
                        out,
                        name.id.as_str(),
                        name.range,
                        What::Defined(SymbolKind::Type),
                    );
                }
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    let full = alias.name.as_str();
                    match &alias.asname {
                        Some(asname) => bind(
                            out,
                            asname.as_str(),
                            asname.range,
                            What::Module(full.to_string()),
                        ),
                        None => {
                            let first = full.split('.').next().unwrap_or(full);
                            bind(
                                out,
                                first,
                                alias.name.range,
                                What::Module(first.to_string()),
                            )
                        }
                    }
                }
            }
            Stmt::ImportFrom(import) => {
                let module = from_module(import);
                for alias in &import.names {
                    if alias.name.as_str() == "*" {
                        out.stars.push(module.clone());
                        continue;
                    }
                    let (name, range) = match &alias.asname {
                        Some(asname) => (asname.as_str(), asname.range),
                        None => (alias.name.as_str(), alias.name.range),
                    };
                    bind(
                        out,
                        name,
                        range,
                        What::From {
                            module: module.clone(),
                            name: alias.name.to_string(),
                        },
                    );
                }
            }
            Stmt::If(if_stmt) => {
                collect_bindings(&if_stmt.body, fallback, out);
                for clause in &if_stmt.elif_else_clauses {
                    collect_bindings(&clause.body, fallback, out);
                }
            }
            Stmt::Try(try_stmt) => {
                collect_bindings(&try_stmt.body, fallback, out);
                for handler in &try_stmt.handlers {
                    let ast::ExceptHandler::ExceptHandler(handler) = handler;
                    collect_bindings(&handler.body, true, out);
                }
                collect_bindings(&try_stmt.orelse, fallback, out);
                collect_bindings(&try_stmt.finalbody, fallback, out);
            }
            Stmt::With(with) => collect_bindings(&with.body, fallback, out),
            Stmt::For(for_stmt) => {
                bind_targets(&for_stmt.target, fallback, out);
                collect_bindings(&for_stmt.body, fallback, out);
                collect_bindings(&for_stmt.orelse, fallback, out);
            }
            Stmt::While(while_stmt) => {
                collect_bindings(&while_stmt.body, fallback, out);
                collect_bindings(&while_stmt.orelse, fallback, out);
            }
            Stmt::Match(match_stmt) => {
                for case in &match_stmt.cases {
                    collect_bindings(&case.body, fallback, out);
                }
            }
            _ => {}
        }
    }
}

fn bind_targets(target: &Expr, fallback: bool, out: &mut Bindings) {
    match target {
        Expr::Name(name) => out.bindings.push(Binding {
            name: name.id.to_string(),
            range: name.range,
            what: What::Defined(SymbolKind::Variable),
            fallback,
        }),
        Expr::Tuple(tuple) => {
            for element in &tuple.elts {
                bind_targets(element, fallback, out);
            }
        }
        Expr::List(list) => {
            for element in &list.elts {
                bind_targets(element, fallback, out);
            }
        }
        Expr::Starred(starred) => bind_targets(&starred.value, fallback, out),
        _ => {}
    }
}

/// The module of `from <module> import …` as written: dots, then the name.
fn from_module(import: &ast::StmtImportFrom) -> String {
    format!(
        "{}{}",
        ".".repeat(import.level as usize),
        import.module.as_ref().map(|m| m.as_str()).unwrap_or("")
    )
}

// --- Module references in a file -----------------------------------------

/// One reference, with the modules it may name, best first.
struct Found {
    range: ByteRange,
    kind: ImportKind,
    specifier: String,
    modules: Vec<String>,
}

#[derive(Default)]
struct Collector {
    refs: Vec<Found>,
}

impl Collector {
    fn push(
        &mut self,
        range: TextRange,
        kind: ImportKind,
        specifier: String,
        modules: Vec<String>,
    ) {
        self.refs.push(Found {
            range: byte_range(range),
            kind,
            specifier,
            modules,
        });
    }

    fn call(&mut self, call: &ast::ExprCall) {
        let Some(callee) = dotted_expr(&call.func) else {
            return;
        };
        let Some(Expr::StringLiteral(first)) = call.arguments.args.first() else {
            return;
        };
        let written = first.value.to_str().to_string();
        if !written
            .chars()
            .all(|c| c == '.' || c == '_' || c.is_alphanumeric())
        {
            return;
        }
        if DYNAMIC_CALLS.contains(&callee.as_str()) {
            let module = if written.starts_with('.') {
                // `import_module(".b", package="a")`; `__import__` levels are not followed.
                if callee == "__import__" {
                    return;
                }
                let package = call
                    .arguments
                    .args
                    .get(1)
                    .or_else(|| {
                        call.arguments
                            .keywords
                            .iter()
                            .find(|k| k.arg.as_ref().is_some_and(|a| a.as_str() == "package"))
                            .map(|k| &k.value)
                    })
                    .and_then(|e| match e {
                        Expr::StringLiteral(s) => Some(s.value.to_str().to_string()),
                        _ => None,
                    });
                let Some(package) = package else {
                    return;
                };
                let Some(absolute) = absolutize(&written, &package) else {
                    return;
                };
                absolute
            } else {
                written.clone()
            };
            self.push(call.range, ImportKind::Dynamic, written, vec![module]);
            return;
        }
        let patch = PATCH_CALLS.iter().any(|base| {
            callee == *base
                || callee == format!("{base}.dict")
                || callee == format!("{base}.multiple")
        });
        if (patch || MONKEYPATCH_CALLS.contains(&callee.as_str())) && !written.starts_with('.') {
            // `"a.b.attr"`: the longest prefix that is a module.
            let parts: Vec<&str> = written.split('.').collect();
            let modules = (1..=parts.len())
                .rev()
                .map(|n| parts[..n].join("."))
                .collect();
            self.push(call.range, ImportKind::Mock, written, modules);
        }
    }
}

impl<'a> Visitor<'a> for Collector {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::Import(import) => {
                for alias in &import.names {
                    let name = alias.name.to_string();
                    self.push(import.range, ImportKind::Import, name.clone(), vec![name]);
                }
            }
            Stmt::ImportFrom(import) => {
                let module = from_module(import);
                self.push(
                    import.range,
                    ImportKind::Import,
                    module.clone(),
                    vec![module.clone()],
                );
                // `from a import b`, `from . import b`: b may be a submodule.
                for alias in &import.names {
                    if alias.name.as_str() == "*" {
                        continue;
                    }
                    let joined = join_specifier(&module, alias.name.as_str());
                    self.push(
                        import.range,
                        ImportKind::Import,
                        joined.clone(),
                        vec![joined],
                    );
                }
            }
            _ => {}
        }
        walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if let Expr::Call(call) = expr {
            self.call(call);
        }
        walk_expr(self, expr);
    }
}

/// `a.b.c` for a name or attribute chain.
fn dotted_expr(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Name(name) => Some(name.id.to_string()),
        Expr::Attribute(attribute) => Some(format!(
            "{}.{}",
            dotted_expr(&attribute.value)?,
            attribute.attr.as_str()
        )),
        _ => None,
    }
}

/// `importlib`'s relative names: `.b` in package `a` is `a.b`, `..c` in
/// `a.b` is `a.c`.
fn absolutize(relative: &str, package: &str) -> Option<String> {
    let dots = relative.chars().take_while(|c| *c == '.').count();
    let mut parts: Vec<&str> = package.split('.').filter(|p| !p.is_empty()).collect();
    if dots > parts.len() {
        return None;
    }
    parts.truncate(parts.len() + 1 - dots);
    let rest = &relative[dots..];
    if !rest.is_empty() {
        parts.push(rest);
    }
    (!parts.is_empty()).then(|| parts.join("."))
}

/// The binding an import statement makes for the name at `range`: the bound
/// name, the imported name of `x as y`, or the whole `x as y` (what ty
/// answers for an aliased import).
struct ImportAt {
    range: TextRange,
    found: Option<Binding>,
}

impl<'a> Visitor<'a> for ImportAt {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if self.found.is_some() {
            return;
        }
        // One binding per alias, in order; `*` binds none.
        let aliases: Vec<TextRange> = match stmt {
            Stmt::Import(import) => import.names.iter().map(Ranged::range).collect(),
            Stmt::ImportFrom(import) => import
                .names
                .iter()
                .filter(|alias| alias.name.as_str() != "*")
                .map(Ranged::range)
                .collect(),
            _ => {
                walk_stmt(self, stmt);
                return;
            }
        };
        let mut bound = Bindings::default();
        collect_bindings(std::slice::from_ref(stmt), false, &mut bound);
        let at = aliases
            .iter()
            .position(|alias| alias.contains_range(self.range) || self.range == *alias);
        self.found = at
            .filter(|_| bound.bindings.len() == aliases.len())
            .map(|at| bound.bindings.swap_remove(at));
    }
}

/// Every import binding in a file, anywhere in it (a function's own imports
/// too), in source order.
#[derive(Default)]
struct ImportBindings(Vec<Binding>);

impl<'a> Visitor<'a> for ImportBindings {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::Import(_) | Stmt::ImportFrom(_) = stmt {
            let mut bound = Bindings::default();
            collect_bindings(std::slice::from_ref(stmt), false, &mut bound);
            self.0.extend(bound.bindings);
            return;
        }
        walk_stmt(self, stmt);
    }
}

/// What [`Modules::uses_in`] finds in one importer.
#[derive(Default)]
struct Uses {
    ranges: Vec<ByteRange>,
    /// Names the importer binds at its top level to the used name, which
    /// its own importers can import from it.
    passed_on: Vec<String>,
}

/// One name an import statement binds, with the name it imports as
/// written: `x` of `from m import x as y` (the bound name otherwise).
struct ImportAlias {
    binding: Binding,
    name: TextRange,
}

/// Every import binding in a file, anywhere in it, in source order.
#[derive(Default)]
struct ImportAliases(Vec<ImportAlias>);

impl<'a> Visitor<'a> for ImportAliases {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        let names: Vec<TextRange> = match stmt {
            Stmt::Import(import) => import.names.iter().map(|a| a.name.range).collect(),
            Stmt::ImportFrom(import) => import
                .names
                .iter()
                .filter(|alias| alias.name.as_str() != "*")
                .map(|a| a.name.range)
                .collect(),
            _ => {
                walk_stmt(self, stmt);
                return;
            }
        };
        let mut bound = Bindings::default();
        collect_bindings(std::slice::from_ref(stmt), false, &mut bound);
        if bound.bindings.len() == names.len() {
            self.0.extend(
                bound
                    .bindings
                    .into_iter()
                    .zip(names)
                    .map(|(binding, name)| ImportAlias { binding, name }),
            );
        }
    }
}

/// Where the value of the binding `node` is read.
fn reads(flow: &FileFlow, node: u32, out: &mut Vec<ByteRange>) {
    for &(to, edge) in &flow.out_edges[node as usize] {
        if edge == FlowEdgeKind::Read {
            out.push(flow.nodes[to as usize].range);
        }
    }
}

/// The attributes read off `node` (a binding: off each read of it), with
/// their names: `d.connect` for `d`.
fn members(flow: &FileFlow, node: u32) -> Vec<(u32, String)> {
    let bases: Vec<u32> = if flow.nodes[node as usize].binding {
        flow.out_edges[node as usize]
            .iter()
            .filter(|(_, edge)| *edge == FlowEdgeKind::Read)
            .map(|(to, _)| *to)
            .collect()
    } else {
        vec![node]
    };
    let mut found = Vec::new();
    for base in bases {
        for &(member, edge) in &flow.out_edges[base as usize] {
            let member_node = &flow.nodes[member as usize];
            if edge == FlowEdgeKind::Property && member_node.kind == FlowNodeKind::Member {
                if let Some(attribute) = member_node.name.as_deref() {
                    found.push((member, attribute.to_string()));
                }
            }
        }
    }
    found
}

/// The attribute names `name` read off `node`: the `x` of each `m.x`.
fn member_uses(flow: &FileFlow, content: &str, node: u32, name: &str, out: &mut Vec<ByteRange>) {
    for (member, attribute) in members(flow, node) {
        if attribute == name {
            let whole = flow.nodes[member as usize].range;
            let start = attribute_start(content, whole.end as usize) as u32;
            out.push(ByteRange::new(start, whole.end));
        }
    }
}

/// Where the attribute name that ends at `end` starts in `content`. Not
/// `end - name.len()`: the parser normalizes identifiers (NFKC), so the
/// name `area` may be spelled `ａrea`, with more bytes, in the text. The name
/// is the run of identifier characters before `end`: ASCII letters, digits
/// and `_`, and any non-ASCII character (what separates an attribute from
/// its `.` is ASCII: whitespace, a line continuation or a comment's end).
fn attribute_start(content: &str, end: usize) -> usize {
    content[..end]
        .char_indices()
        .rev()
        .take_while(|(_, c)| !c.is_ascii() || c.is_ascii_alphanumeric() || *c == '_')
        .last()
        .map_or(end, |(at, _)| at)
}

/// The attribute chain whose last name is at `range`: `["h", "get"]` for the
/// `get` of `h.get()`, `["a", "b", "c"]` for the `c` of `a.b.c`.
struct MemberAt {
    range: TextRange,
    found: Option<Vec<String>>,
}

impl<'a> Visitor<'a> for MemberAt {
    fn visit_expr(&mut self, expr: &'a Expr) {
        if self.found.is_some() {
            return;
        }
        if let Expr::Attribute(attribute) = expr {
            if attribute.attr.range == self.range {
                let mut parts = vec![attribute.attr.to_string()];
                let mut value = attribute.value.as_ref();
                loop {
                    match value {
                        Expr::Attribute(inner) => {
                            parts.push(inner.attr.to_string());
                            value = inner.value.as_ref();
                        }
                        Expr::Name(name) => {
                            parts.push(name.id.to_string());
                            parts.reverse();
                            self.found = Some(parts);
                            return;
                        }
                        _ => return,
                    }
                }
            }
        }
        walk_expr(self, expr);
    }
}

#[cfg(test)]
mod tests {
    use super::may_import_star;

    #[test]
    fn a_star_import_is_never_missed() {
        for text in [
            "from a import *\n",
            "from .a import *",
            "from a import\t*  # all\n",
            "from a import \\\n    *\n",
            "x = 1\nfrom a.b import *\n",
        ] {
            assert!(may_import_star(text), "{text:?}");
        }
        for text in [
            "def f(*args, **kw):\n    return 2 * 3\n",
            "from a import b  # *\n",
            "reimport *x",
            "x = 1\n",
        ] {
            assert!(!may_import_star(text), "{text:?}");
        }
    }
}
