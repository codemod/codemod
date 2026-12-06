use crate::flow_query::{self, FlowHost};
use language_core::{
    ByteRange, DefinitionKind, DefinitionOptions, DefinitionResult, FileReferences,
    ReferencesResult, SymbolLocation,
};
use std::path::Path;

fn target(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Option<SymbolLocation> {
    let flow = host.flow(path)?;
    if let Some(decl) = flow
        .member_declarations
        .values()
        .flatten()
        .find(|decl| decl.range == range)
    {
        return Some(SymbolLocation::new(
            path.to_path_buf(),
            decl.range,
            decl.kind,
            decl.name.to_string(),
        ));
    }
    let access = flow
        .member_accesses
        .iter()
        .find(|access| access.name_range == range || access.range == range)?;
    flow_query::member_definition(host, path, &flow, access)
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
    let Some(target) = target(host, path, range) else {
        return result;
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
            if let Some(content) = host.content(&file) {
                result.add_file(FileReferences::new(file, content.to_string(), locations));
            }
        }
    }
    result
}
