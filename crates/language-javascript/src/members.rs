use crate::flow_query::{self, FlowHost};
use language_core::{
    ByteRange, DefinitionKind, DefinitionOptions, DefinitionResult, FileReferences,
    ReferencesResult, SymbolLocation,
};
use language_flow::facts::{FileFlow, MemberDecl};
use std::path::{Path, PathBuf};

/// The member declared at `range`. A setter or an overload answers for the
/// member's first declaration, which is what accesses resolve to.
fn declaration_at(flow: &FileFlow, range: ByteRange) -> Option<&MemberDecl> {
    flow.member_declarations.values().find_map(|decls| {
        let decl = decls.iter().find(|decl| decl.range == range)?;
        decls
            .iter()
            .find(|first| first.is_static == decl.is_static && first.name == decl.name)
    })
}

/// Whether `range` declares a member, e.g. a TS parameter property, whose
/// name is also a local binding.
pub(crate) fn declares_member(host: &dyn FlowHost, path: &Path, range: ByteRange) -> bool {
    host.flow(path)
        .is_some_and(|flow| declaration_at(&flow, range).is_some())
}

fn target(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Option<SymbolLocation> {
    let flow = host.flow(path)?;
    // A member access (expression or key) is not a declaration key.
    // Resolve it without visiting unrelated declarations in the file.
    if let Some(access) = flow
        .member_accesses
        .iter()
        .find(|access| access.name_range == range || access.range == range)
    {
        return flow_query::member_definition(host, path, &flow, access);
    }
    let decl = declaration_at(&flow, range)?;
    Some(SymbolLocation::new(
        path.to_path_buf(),
        decl.range,
        decl.kind,
        decl.name.to_string(),
    ))
}

pub(crate) fn definition(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    options: DefinitionOptions,
) -> Option<DefinitionResult> {
    let location = target(host, path, range)?;
    let kind = if path == location.file_path {
        DefinitionKind::Local
    } else if options.resolve_external {
        DefinitionKind::External
    } else {
        return None;
    };
    let content = host.content(&location.file_path)?;
    Some(DefinitionResult::new(location, content.to_string(), kind))
}

pub(crate) fn references(host: &dyn FlowHost, path: &Path, range: ByteRange) -> ReferencesResult {
    let mut result = ReferencesResult::new();
    for (file, locations) in accesses(host, path, range) {
        if let Some(content) = host.content(&file) {
            result.add_file(FileReferences::new(file, content.to_string(), locations));
        }
    }
    result
}

/// Accesses of the member declared or accessed at `range`, by file. Only
/// accesses whose receiver resolves to the same declaration count.
pub(crate) fn accesses(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
) -> Vec<(PathBuf, Vec<SymbolLocation>)> {
    let mut out = Vec::new();
    let Some(target) = target(host, path, range) else {
        return out;
    };
    for file in host.workspace_files() {
        let Some(flow) = host.flow(&file) else {
            continue;
        };
        let locations = flow
            .member_accesses
            .iter()
            .filter(|access| *access.name == target.name)
            .filter(|access| {
                flow_query::member_definition(host, &file, &flow, access).as_ref() == Some(&target)
            })
            .map(|access| {
                SymbolLocation::new(
                    file.clone(),
                    access.name_range,
                    target.kind,
                    target.name.clone(),
                )
            })
            .collect::<Vec<_>>();
        if !locations.is_empty() {
            out.push((file, locations));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accurate::AccurateAnalyzer;
    use tempfile::TempDir;

    #[test]
    fn member_access_and_declaration_ranges_keep_their_own_answers() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("members.ts");
        let source = r#"class Example {
    static value = 0;
    get value() { return 1; }
    set value(_: number) {}
    read() { return this.value; }
}
function unknownReceiver(input: any) { return input.value; }
"#;
        std::fs::write(&path, source).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let query = |prefix: &str| {
            let at = (source.find(prefix).unwrap() + prefix.len()) as u32;
            analyzer
                .get_definition(
                    &path,
                    source,
                    ByteRange::new(at, at + "value".len() as u32),
                    DefinitionOptions::default(),
                )
                .unwrap()
                .map(|result| result.location.range.start as usize)
        };
        let getter = source.find("get value").unwrap() + "get ".len();
        let static_value = source.find("static value").unwrap() + "static ".len();
        assert_eq!(query("this."), Some(getter));
        assert_eq!(query("set "), Some(getter));
        assert_eq!(query("static "), Some(static_value));
        assert_eq!(query("input."), None);
    }
}
