use crate::flow_host::PyFlow;
use language_core::{ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions};

fn range_of(source: &str, needle: &str) -> ByteRange {
    let at = source.find(needle).expect(needle);
    ByteRange::new(at as u32, (at + needle.len()) as u32)
}

#[test]
fn builtin_descriptor_decorators_are_not_runtime_callbacks() {
    let src = r#"class Service:
    @classmethod
    def make(cls):
        return cls()

    @staticmethod
    def helper():
        return 1

    @property
    def size(self):
        return 2

def use():
    Service.make()
    Service.helper()
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("service.py");
    std::fs::write(&path, src).unwrap();
    let flow = PyFlow::new(Some(dir.path().to_path_buf()));
    for (name, decorator, invoked) in [
        ("make", "@classmethod", true),
        ("helper", "@staticmethod", true),
        ("size", "@property", false),
    ] {
        let decl = range_of(src, &format!("def {name}("));
        let result = flow
            .call_graph(
                &path,
                src,
                ByteRange::new(decl.start + 4, decl.end - 1),
                CallGraphOptions {
                    direction: CallGraphDirection::Callers,
                    transitive: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let edges: Vec<_> = result.files.iter().flat_map(|f| &f.entries).collect();
        assert_eq!(edges.len(), 1 + usize::from(invoked), "{name}");
        assert!(edges.iter().any(|e| {
            e.via == CallEdgeKind::Decorator
                && e.call_site.as_ref().unwrap().1 == range_of(src, decorator)
        }));
        assert!(edges.iter().all(|e| e.via != CallEdgeKind::Callback));
    }
}
