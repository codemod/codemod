use anyhow::Result;
use serde_json::Value;

/// An indexed repository at the commit its snapshot was taken from.
#[derive(Clone, Debug)]
pub struct Repository {
    /// `owner/name`: the repository's directory below the mirror.
    pub slug: String,
    pub commit: String,
    /// What the backend needs to address this snapshot again.
    pub handle: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Query {
    /// A Rust `regex` pattern.
    Regex(String),
    /// An ast-grep rule, in every language when `languages` is `None`.
    Rule {
        rule: Value,
        languages: Option<Vec<String>>,
    },
}

pub struct MatchedFile {
    pub repository: Repository,
    pub path: String,
    /// `None` when the backend left a large page's text out; `read` has it.
    pub source: Option<String>,
}

/// Repositories the backend can name.
pub struct Named {
    pub slugs: Vec<String>,
    /// More are indexed than a backend with a very large index will name.
    pub more: bool,
}

pub struct SearchPage {
    pub files: Vec<MatchedFile>,
    /// Where the next page starts; `None` once every file was examined.
    pub after: Option<Value>,
}

pub struct Entry {
    /// Relative to the repository root.
    pub path: String,
    pub directory: bool,
}

pub struct ListPage {
    pub entries: Vec<Entry>,
    pub after: Option<String>,
}

pub trait Backend {
    /// Where the indexed repositories are hosted, such as `github.com`: their directory below
    /// the mirror.
    fn host(&self) -> &str;

    /// The repository `slug` (`owner/name`) names, if it is indexed.
    fn repository(&self, slug: &str) -> Result<Option<Repository>>;

    /// The indexed repositories of `owner`, or of every owner.
    fn repositories(&self, owner: Option<&str>) -> Result<Named>;

    /// At most this many repositories can scope one search.
    fn scope_limit(&self) -> usize;

    /// One page of the files that match `query`, in the repositories `scope` names or in every
    /// indexed one, and below `directory` unless it is empty. `Ok(None)` means the backend cannot
    /// run this query at all.
    fn search(
        &self,
        scope: Option<&[String]>,
        query: &Query,
        directory: &str,
        after: Option<&Value>,
    ) -> Result<Option<SearchPage>>;

    /// One page of `directory`: its direct children, or everything below it with `recursive`.
    fn list(
        &self,
        repository: &Repository,
        directory: &str,
        recursive: bool,
        after: Option<&str>,
    ) -> Result<ListPage>;

    /// The bytes of the files at `paths`, without those the snapshot does not have.
    fn read(&self, repository: &Repository, paths: &[String]) -> Result<Vec<(String, Vec<u8>)>>;
}
