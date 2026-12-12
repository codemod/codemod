//! Semantic analysis kept to the target: a provider that is never handed,
//! and never hands back, a file outside it.
//!
//! [`ConfinedProvider`] wraps another provider. A lookup from a file outside
//! the target is refused before the provider reads it; a file outside the
//! target is never added to what the provider knows; and a definition or
//! reference the provider found in a file outside the target (its source
//! included) is left out of what callbacks get. Paths are compared with
//! links resolved, so a symbolic link inside the target that points out of
//! it counts as outside.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use language_core::{
    ByteRange, CallGraphOptions, CallGraphResult, DefinitionOptions, DefinitionResult, EntryPoint,
    EntryPointRule, FlowOptions, FlowResult, FunctionEntryPoints, Import, ImportersResult,
    MutationOptions, MutationsResult, ProviderMode, ReferencesResult, SemanticError,
    SemanticProvider, SemanticResult, SpecifierOptions,
};

pub struct ConfinedProvider {
    inner: Arc<dyn SemanticProvider>,
    /// The target, links resolved.
    root: PathBuf,
    /// The files it was made with that are inside the target, links
    /// resolved. A lookup about one of them, or an answer in one, is not
    /// resolved again: lookups ask about the same few files thousands of
    /// times a step.
    files: BTreeSet<PathBuf>,
}

impl ConfinedProvider {
    /// Confine `inner` to `target`, with `files` (a step's files) checked
    /// once, now.
    pub fn new(inner: Arc<dyn SemanticProvider>, target: &Path, files: &[PathBuf]) -> Self {
        let root = std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
        let files = files
            .iter()
            .filter_map(|file| resolve(file))
            .filter(|file| file.starts_with(&root))
            .collect();
        Self { inner, root, files }
    }

    /// The files it was made with that are inside the target, links
    /// resolved, in path order.
    pub fn files(&self) -> impl Iterator<Item = &PathBuf> {
        self.files.iter()
    }

    /// Whether `path` is inside the target, links resolved. A path that
    /// does not exist yet (a file a dry run created) is resolved through its
    /// nearest existing directory.
    pub fn contains(&self, path: &Path) -> bool {
        self.files.contains(path) || resolve(path).is_some_and(|path| path.starts_with(&self.root))
    }

    fn refuse(&self, path: &Path) -> SemanticError {
        SemanticError::FileRead {
            path: path.to_path_buf(),
            message: "semantic analysis reads only files inside the target".to_string(),
        }
    }
}

/// `path` with links resolved: canonical when it exists, else its nearest
/// existing ancestor's canonical path with the rest appended. `None` when
/// the rest climbs with `..`, or nothing of it exists.
fn resolve(path: &Path) -> Option<PathBuf> {
    if let Ok(canonical) = std::fs::canonicalize(path) {
        return Some(canonical);
    }
    let mut rest = Vec::new();
    let mut existing = path;
    loop {
        let name = existing.file_name()?;
        rest.push(name.to_os_string());
        existing = existing.parent()?;
        if let Ok(canonical) = std::fs::canonicalize(existing) {
            let below = rest.iter().rev().collect::<PathBuf>();
            if below
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            {
                return None;
            }
            return Some(canonical.join(below));
        }
    }
}

impl SemanticProvider for ConfinedProvider {
    fn prepare(&self, files: &[PathBuf]) {
        let inside: Vec<PathBuf> = files.iter().filter(|f| self.contains(f)).cloned().collect();
        self.inner.prepare(&inside);
    }

    fn get_definition(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        Ok(self
            .inner
            .get_definition(file_path, range, options)?
            .filter(|found| self.contains(&found.location.file_path)))
    }

    fn find_references(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        let mut found = self.inner.find_references(file_path, range)?;
        found.files.retain(|file| {
            self.contains(&file.file_path)
                && file
                    .locations
                    .iter()
                    .all(|location| self.contains(&location.file_path))
        });
        Ok(found)
    }

    fn get_type(&self, file_path: &Path, range: ByteRange) -> SemanticResult<Option<String>> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        self.inner.get_type(file_path, range)
    }

    fn types_unavailable(&self, file_path: &Path) -> Option<String> {
        self.inner.types_unavailable(file_path)
    }

    fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        if !self.contains(file_path) {
            return Ok(());
        }
        self.inner.notify_file_processed(file_path, content)
    }

    fn get_data_flow(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        let mut found = self.inner.get_data_flow(file_path, range, options)?;
        found.files.retain(|file| self.contains(&file.file_path));
        Ok(found)
    }

    fn get_call_graph(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        let mut found = self.inner.get_call_graph(file_path, range, options)?;
        found.files.retain(|file| self.contains(&file.file_path));
        for file in &mut found.files {
            file.entries.retain(|entry| {
                entry
                    .call_site
                    .as_ref()
                    .map_or(true, |(site, _)| self.contains(site))
            });
        }
        found.unparsed.retain(|file| self.contains(&file.file_path));
        Ok(found)
    }

    fn get_mutations(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        self.inner.get_mutations(file_path, range, options)
    }

    fn resolve_module(&self, from_file: &Path, specifier: &str) -> SemanticResult<Option<PathBuf>> {
        if !self.contains(from_file) {
            return Err(self.refuse(from_file));
        }
        Ok(self
            .inner
            .resolve_module(from_file, specifier)?
            .filter(|path| self.contains(path)))
    }

    fn resolve_export(
        &self,
        module_path: &Path,
        export_name: &str,
    ) -> SemanticResult<Option<DefinitionResult>> {
        if !self.contains(module_path) {
            return Err(self.refuse(module_path));
        }
        Ok(self
            .inner
            .resolve_export(module_path, export_name)?
            .filter(|found| self.contains(&found.location.file_path)))
    }

    fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &SpecifierOptions,
    ) -> SemanticResult<Option<String>> {
        for path in [from_file, target] {
            if !self.contains(path) {
                return Err(self.refuse(path));
            }
        }
        self.inner.specifier_for(from_file, target, options)
    }

    fn importers(&self, target: &Path) -> SemanticResult<ImportersResult> {
        if !self.contains(target) {
            return Err(self.refuse(target));
        }
        let mut found = self.inner.importers(target)?;
        found.files.retain(|file| self.contains(&file.file_path));
        found.unparsed.retain(|file| self.contains(&file.file_path));
        Ok(found)
    }

    fn imports(&self, file: &Path) -> SemanticResult<Vec<Import>> {
        if !self.contains(file) {
            return Err(self.refuse(file));
        }
        let mut found = self.inner.imports(file)?;
        found.retain(|import| self.contains(&import.target));
        Ok(found)
    }

    fn public_specifiers(&self, file: &Path) -> SemanticResult<Vec<String>> {
        if !self.contains(file) {
            return Err(self.refuse(file));
        }
        self.inner.public_specifiers(file)
    }

    fn set_entry_point_rules(&self, rules: Vec<EntryPointRule>) {
        self.inner.set_entry_point_rules(rules)
    }

    fn entry_point_rules(&self) -> Vec<EntryPointRule> {
        self.inner.entry_point_rules()
    }

    fn get_entry_points(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<Vec<EntryPoint>> {
        if !self.contains(file_path) {
            return Err(self.refuse(file_path));
        }
        self.inner.get_entry_points(file_path, range)
    }

    fn list_entry_points(&self, language: &str) -> SemanticResult<Vec<FunctionEntryPoints>> {
        let mut found = self.inner.list_entry_points(language)?;
        found.retain(|function| self.contains(&function.file_path));
        Ok(found)
    }

    fn snapshot_content(&self, file_path: &Path) -> Option<Arc<str>> {
        if !self.contains(file_path) {
            return None;
        }
        self.inner.snapshot_content(file_path)
    }

    fn supports_language(&self, lang: &str) -> bool {
        self.inner.supports_language(lang)
    }

    fn mode(&self) -> ProviderMode {
        self.inner.mode()
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::sync::Mutex;

    use language_core::{DefinitionKind, FileReferences, SymbolKind, SymbolLocation};

    use super::*;

    /// Records what it is asked about, and answers with a definition and
    /// references in every file it was told about.
    #[derive(Default)]
    struct Recording {
        asked: Mutex<Vec<PathBuf>>,
        known: Mutex<Vec<(PathBuf, String)>>,
    }

    fn location(path: &Path) -> SymbolLocation {
        SymbolLocation::new(
            path.to_path_buf(),
            ByteRange::new(0, 1),
            SymbolKind::Variable,
            "x".into(),
        )
    }

    impl SemanticProvider for Recording {
        fn get_definition(
            &self,
            file_path: &Path,
            _: ByteRange,
            _: DefinitionOptions,
        ) -> SemanticResult<Option<DefinitionResult>> {
            self.asked.lock().unwrap().push(file_path.to_path_buf());
            Ok(self.known.lock().unwrap().last().map(|(path, text)| {
                DefinitionResult::new(location(path), text.clone(), DefinitionKind::External)
            }))
        }
        fn find_references(
            &self,
            file_path: &Path,
            _: ByteRange,
        ) -> SemanticResult<ReferencesResult> {
            self.asked.lock().unwrap().push(file_path.to_path_buf());
            let mut result = ReferencesResult::new();
            for (path, text) in self.known.lock().unwrap().iter() {
                result.add_file(FileReferences::new(
                    path.clone(),
                    text.clone(),
                    vec![location(path)],
                ));
            }
            Ok(result)
        }
        fn get_type(&self, file_path: &Path, _: ByteRange) -> SemanticResult<Option<String>> {
            self.asked.lock().unwrap().push(file_path.to_path_buf());
            Ok(None)
        }
        fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
            self.known
                .lock()
                .unwrap()
                .push((file_path.to_path_buf(), content.to_string()));
            Ok(())
        }
        fn supports_language(&self, _: &str) -> bool {
            true
        }
        fn mode(&self) -> ProviderMode {
            ProviderMode::WorkspaceScope
        }
    }

    /// A file reached through a link inside the target that points out of
    /// it is never given to the provider, asked about, or handed back.
    #[test]
    fn files_outside_the_target_are_not_read_or_returned_links_included() {
        let target = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.ts"), "export const x = 1;\n").unwrap();
        std::fs::write(target.path().join("a.ts"), "export const x = 2;\n").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.ts"),
            target.path().join("link.ts"),
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path(), target.path().join("dir")).unwrap();
        let inner = Arc::new(Recording::default());
        let confined = ConfinedProvider::new(inner.clone(), target.path(), &[]);
        let link = target.path().join("link.ts");
        let through_dir = target.path().join("dir/secret.ts");
        let inside = target.path().join("a.ts");

        for path in [&link, &through_dir, &outside.path().join("secret.ts")] {
            confined
                .notify_file_processed(path, "export const x = 1;\n")
                .unwrap();
            assert!(confined
                .get_definition(path, ByteRange::new(0, 1), DefinitionOptions::default())
                .is_err());
            assert!(confined
                .find_references(path, ByteRange::new(0, 1))
                .is_err());
            assert!(confined.get_type(path, ByteRange::new(0, 1)).is_err());
        }
        assert!(
            inner.known.lock().unwrap().is_empty(),
            "nothing outside was given"
        );
        assert!(
            inner.asked.lock().unwrap().is_empty(),
            "nothing outside was asked"
        );

        confined
            .notify_file_processed(&inside, "export const x = 2;\n")
            .unwrap();
        assert!(confined
            .get_definition(&inside, ByteRange::new(0, 1), DefinitionOptions::default())
            .unwrap()
            .is_some());
        // The provider found something in a linked file: left out.
        inner
            .known
            .lock()
            .unwrap()
            .push((link.clone(), "export const x = 1;\n".into()));
        assert!(confined
            .get_definition(&inside, ByteRange::new(0, 1), DefinitionOptions::default())
            .unwrap()
            .is_none());
        let references = confined
            .find_references(&inside, ByteRange::new(0, 1))
            .unwrap();
        assert_eq!(references.files.len(), 1);
        assert_eq!(references.files[0].file_path, inside);

        // A file a dry run created, not on disk yet, is inside.
        assert!(confined.contains(&target.path().join("new/file.ts")));
        assert!(!confined.contains(&target.path().join("new/../../x.ts")));
    }
}
