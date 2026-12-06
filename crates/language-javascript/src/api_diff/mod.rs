//! The public API of a TypeScript package at a git ref, and the difference
//! between two of them: the first slice of the semantic history
//! (`docs/design/semantic-history.md`).
//!
//! - [`source`] reads the files of a ref from git objects (`git ls-tree`,
//!   `git cat-file --batch`), never the working tree, or the working tree
//!   itself when no ref is given.
//! - [`surface`] parses them with oxc and lists what another package can
//!   import: the exports of the package's entry files (its `package.json`
//!   `exports`, `types`), and of every `declare module "name"` block, through
//!   re-exports. Classes, interfaces, object type aliases and inline object
//!   return types also list their members.
//! - [`diff`] matches the two lists by module, name, kind and container,
//!   then pairs what is left over into renames and moves by signature
//!   similarity, and marks each change breaking or not.
//!
//! Signatures are the declared types, as written (normalized): declaration
//! files carry every type, but an unannotated `.ts` export has no return
//! type here. Narrowed and widened are decided on union members only; any
//! other type change counts as breaking.

pub mod diff;
mod normalize;
pub mod source;
pub mod surface;
pub mod timeline;

pub use diff::{diff_surfaces, ApiChange, ApiDiff, ChangeKind, Side, Summary};
pub use source::{read_files, SourceFile, SourceSpec};
pub use surface::{api_surface, ApiEntry, ApiSurface, EntryKind, PackageJson};

/// Options of [`api_diff`]: which files form the API, and the package that
/// names its entry points.
#[derive(Debug, Clone, Default)]
pub struct ApiDiffOptions {
    /// Globs (relative to the repository root) of the files to analyze.
    /// Empty: every `.ts`, `.tsx`, `.mts`, `.cts` file (declaration files
    /// included).
    pub include: Vec<String>,
    /// Globs of files to leave out.
    pub exclude: Vec<String>,
    /// The `package.json` (relative to the repository root) whose `name`,
    /// `exports` and `types` say which files are public, and by which
    /// specifiers. Without one, every file is public by its path.
    pub package: Option<String>,
}

/// The public API of `repo` at `from` against `to` (`None`: the working
/// tree), with every change between them.
pub fn api_diff(
    repo: &std::path::Path,
    from: &str,
    to: Option<&str>,
    options: &ApiDiffOptions,
) -> Result<ApiDiff, String> {
    let spec = SourceSpec {
        include: options.include.clone(),
        exclude: options.exclude.clone(),
        extra: options.package.iter().cloned().collect(),
    };
    let side = |reference: Option<&str>| -> Result<(String, ApiSurface), String> {
        let read = read_files(repo, reference, &spec)?;
        let package = options
            .package
            .as_deref()
            .and_then(|path| read.files.iter().find(|file| file.path == path))
            .map(|file| PackageJson::parse(&file.path, &file.text))
            .transpose()?;
        let files: Vec<&SourceFile> = read
            .files
            .iter()
            .filter(|file| Some(file.path.as_str()) != options.package.as_deref())
            .collect();
        Ok((read.commit, api_surface(&files, package.as_ref())))
    };
    let (from_commit, a) = side(Some(from))?;
    let (to_commit, b) = side(to)?;
    let mut result = diff_surfaces(&a, &b);
    result.from.reference = from.to_string();
    result.from.commit = from_commit;
    result.to.reference = to.unwrap_or("working tree").to_string();
    result.to.commit = to_commit;
    for change in &mut result.changes {
        if let Some(side) = &mut change.from {
            side.reference = result.from.reference.clone();
        }
        if let Some(side) = &mut change.to {
            side.reference = result.to.reference.clone();
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
