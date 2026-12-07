//! Property flow across methods (`via: "field"`): `self.p = v` in one method
//! and `self.p` read in another, through `self`.

use language_core::{ByteRange, FlowDirection, FlowEdgeKind, FlowOptions, FlowResult};
use language_python::PyFlow;
use tempfile::TempDir;

const SVC: &str = "class Svc:
    limit = 10

    def __init__(self, repo):
        self.repo = repo

    def set_label(self, label):
        self.label = label

    def run(self):
        return self.repo.find(self.label, self.limit)

    @staticmethod
    def helper(self):
        return self.label


def untyped(x):
    return x.label
";

fn at(needle: &str, name: &str) -> ByteRange {
    assert_eq!(
        SVC.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let start = SVC.find(needle).unwrap() + needle.find(name).unwrap();
    ByteRange::new(start as u32, (start + name.len()) as u32)
}

fn fields(result: &FlowResult) -> Vec<String> {
    let mut found: Vec<String> = result
        .files
        .iter()
        .flat_map(|file| {
            file.steps
                .iter()
                .filter(|s| s.via == FlowEdgeKind::Field)
                .map(|s| {
                    let start = s.range.start as usize;
                    format!(
                        "{}: {}",
                        file.content[..start].matches('\n').count() + 1,
                        &file.content[start..s.range.end as usize]
                    )
                })
        })
        .collect();
    found.sort();
    found
}

fn hop(direction: FlowDirection, range: ByteRange) -> Vec<String> {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let path = root.join("svc.py");
    std::fs::write(&path, SVC).unwrap();
    let flow = PyFlow::new(Some(root));
    let result = flow
        .data_flow(
            &path,
            SVC,
            range,
            FlowOptions {
                direction,
                one_hop: true,
                across_calls: true,
                ..Default::default()
            },
        )
        .unwrap();
    fields(&result)
}

#[test]
fn init_store_feeds_a_method_read() {
    assert_eq!(
        hop(FlowDirection::Backward, at("self.repo.find", "self.repo")),
        ["5: self.repo"]
    );
}

#[test]
fn setter_method_feeds_another_method() {
    assert_eq!(
        hop(
            FlowDirection::Backward,
            at("self.label, self.limit", "self.label")
        ),
        ["8: self.label"]
    );
    assert_eq!(
        hop(
            FlowDirection::Forward,
            at("self.label = label", "self.label")
        ),
        ["11: self.label"]
    );
}

#[test]
fn class_attribute_is_a_store() {
    let found = hop(FlowDirection::Backward, at("self.limit)", "self.limit"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("2: limit"), "{found:?}");
}

#[test]
fn unknown_receivers_do_not_link() {
    assert!(hop(FlowDirection::Backward, at("return x.label", "x.label")).is_empty());
    assert!(hop(
        FlowDirection::Backward,
        at("return self.label\n", "self.label")
    )
    .is_empty());
}
