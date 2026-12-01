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

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use language_core::{
    ByteRange, DefinitionOptions, DefinitionResult, ProviderMode, ReferencesResult, SemanticError,
    SemanticProvider, SemanticResult,
};

pub struct ConfinedProvider {
    inner: Arc<dyn SemanticProvider>,
    /// The target, links resolved.
    root: PathBuf,
}

impl ConfinedProvider {
    pub fn new(inner: Arc<dyn SemanticProvider>, target: &Path) -> Self {
        Self {
            inner,
            root: std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf()),
        }
    }

    /// Whether `path` is inside the target, links resolved. A path that
    /// does not exist yet (a file a dry run created) is resolved through its
    /// nearest existing directory.
    pub fn contains(&self, path: &Path) -> bool {
        resolve(path).is_some_and(|path| path.starts_with(&self.root))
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

    fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        if !self.contains(file_path) {
            return Ok(());
        }
        self.inner.notify_file_processed(file_path, content)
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
        let confined = ConfinedProvider::new(inner.clone(), target.path());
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
