//! A data-flow step reached by a `return`, `assign` or `store` edge names
//! the statement behind it (`statement`): the `return` statement among
//! several, the assignment among several to one variable, an
//! augmented assignment. `range` stays the step's node.

use language_core::{
    ByteRange, FlowDirection, FlowEdgeKind, FlowNodeKind, FlowOptions, SemanticProvider,
};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

const APP: &str = r#"def pick(pg, table, n):
    if pg:
        sql = f"SELECT * FROM {table}"
    else:
        sql = f"SELECT * FROM `{table}`"
    sql += " LIMIT 10"
    if n:
        return sql
    return None


class Holder:
    def set(self, v):
        self.value = v
"#;

fn at(needle: &str, name: &str) -> ByteRange {
    assert_eq!(
        APP.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let start = APP.find(needle).unwrap() + needle.rfind(name).unwrap();
    ByteRange::new(start as u32, (start + name.len()) as u32)
}

fn text(range: ByteRange) -> &'static str {
    &APP[range.start as usize..range.end as usize]
}

/// (node, kind, via, statement) of each step from `range`.
fn steps(
    range: ByteRange,
    direction: FlowDirection,
) -> Vec<(
    &'static str,
    FlowNodeKind,
    FlowEdgeKind,
    Option<&'static str>,
)> {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    fs::write(root.join("app.py"), APP).unwrap();
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let found = provider
        .get_data_flow(
            &root.join("app.py"),
            range,
            FlowOptions {
                direction,
                ..Default::default()
            },
        )
        .unwrap();
    found
        .files
        .iter()
        .flat_map(|file| &file.steps)
        .map(|step| {
            (
                text(step.range),
                step.kind,
                step.via,
                step.statement.map(text),
            )
        })
        .collect()
}

#[test]
fn each_assigned_value_comes_with_its_assignment() {
    let found = steps(at("return sql", "sql"), FlowDirection::Backward);
    // One variable step: the name, with no single statement.
    let variables: Vec<_> = found
        .iter()
        .filter(|(_, kind, _, _)| *kind == FlowNodeKind::Variable)
        .collect();
    assert_eq!(variables.len(), 1, "{found:#?}");
    assert_eq!(variables[0].0, "sql");
    // Then one assign step per value, each with its assignment.
    let mut assigned: Vec<_> = found
        .iter()
        .filter(|(_, _, via, _)| *via == FlowEdgeKind::Assign)
        .map(|(node, _, _, statement)| (*node, *statement))
        .collect();
    assigned.sort();
    assert_eq!(
        assigned,
        vec![
            ("\" LIMIT 10\"", Some("sql += \" LIMIT 10\"")),
            (
                "f\"SELECT * FROM `{table}`\"",
                Some("sql = f\"SELECT * FROM `{table}`\"")
            ),
            (
                "f\"SELECT * FROM {table}\"",
                Some("sql = f\"SELECT * FROM {table}\"")
            ),
        ],
        "{found:#?}"
    );
}

#[test]
fn a_return_step_names_its_return_statement() {
    let found = steps(at("return sql", "sql"), FlowDirection::Forward);
    let returns: Vec<_> = found
        .iter()
        .filter(|(_, _, via, _)| *via == FlowEdgeKind::Return)
        .collect();
    assert_eq!(returns.len(), 1, "{found:#?}");
    // The node is still the function; the statement is this `return`.
    assert!(returns[0].0.starts_with("def pick"));
    assert_eq!(returns[0].3, Some("return sql"));

    let found = steps(at("return None", "None"), FlowDirection::Forward);
    let returns: Vec<_> = found
        .iter()
        .filter(|(_, _, via, _)| *via == FlowEdgeKind::Return)
        .map(|(_, _, _, statement)| *statement)
        .collect();
    assert_eq!(returns, vec![Some("return None")], "{found:#?}");
}

#[test]
fn a_forward_assign_or_store_step_names_its_assignment() {
    let found = steps(
        at(
            "sql = f\"SELECT * FROM {table}\"",
            "f\"SELECT * FROM {table}\"",
        ),
        FlowDirection::Forward,
    );
    let first = found
        .iter()
        .find(|(_, kind, via, _)| *via == FlowEdgeKind::Assign && *kind == FlowNodeKind::Variable)
        .unwrap();
    assert_eq!(first.3, Some("sql = f\"SELECT * FROM {table}\""));

    let found = steps(at("self.value = v", "v"), FlowDirection::Forward);
    let store = found
        .iter()
        .find(|(_, _, via, _)| *via == FlowEdgeKind::Store)
        .unwrap_or_else(|| panic!("{found:#?}"));
    assert_eq!(store.3, Some("self.value = v"), "{found:#?}");
}

#[test]
fn other_steps_have_no_statement() {
    let found = steps(at("return sql", "sql"), FlowDirection::Backward);
    assert!(found
        .iter()
        .filter(|(_, _, via, _)| !matches!(
            via,
            FlowEdgeKind::Assign | FlowEdgeKind::Return | FlowEdgeKind::Store
        ))
        .all(|(_, _, _, statement)| statement.is_none()));
}
