use crate::flow_host::PyFlow;
use language_core::{ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions};

fn range_of(source: &str, needle: &str) -> ByteRange {
    let at = source.find(needle).expect(needle);
    ByteRange::new(at as u32, (at + needle.len()) as u32)
}

#[test]
fn callers_include_calls_in_annotations() {
    let src = r#"from typing import Annotated as Metadata

def meta(n):
    return n

class Model:
    a: list[Metadata[int, meta(1)]] = []
    b: int = meta(2)

def f(x: Metadata[int, meta(3)]) -> Metadata[int, meta(4)]:
    return x
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.py");
    std::fs::write(&path, src).unwrap();
    for legacy in [false, true] {
        let mut flow = PyFlow::new(Some(dir.path().to_path_buf()));
        flow.resolution_2_1 = legacy;
        let result = flow
            .call_graph(
                &path,
                src,
                range_of(src, "meta"),
                CallGraphOptions {
                    direction: CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap();
        let mut sites: Vec<_> = result
            .files
            .iter()
            .flat_map(|f| &f.entries)
            .map(|edge| edge.call_site.as_ref().unwrap().1)
            .collect();
        sites.sort_by_key(|site| site.start);
        let expected = if legacy {
            vec![range_of(src, "meta(2)")]
        } else {
            ["meta(1)", "meta(2)", "meta(3)", "meta(4)"]
                .into_iter()
                .map(|call| range_of(src, call))
                .collect()
        };
        assert_eq!(sites, expected, "legacy = {legacy}");
    }
}

#[test]
fn callers_resolve_generic_class_factory_results() {
    let src = r#"import typing as t

class Env:
    def render(self):
        return "env"

class Custom(Env):
    def render(self):
        return "custom"

E = t.TypeVar("E", bound="Env")

def make(cls: type[E]) -> E:
    return cls()

class Template:
    environment_class: type[Env] = Env

    @classmethod
    def build(cls):
        env = make(cls.environment_class)
        return env.render()

def direct():
    return make(Env).render()

def annotated():
    typed: Env = make(Env)
    return typed.render()

def custom():
    return make(cls=Custom).render()

def unknown(cls):
    return make(cls).render()
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.py");
    std::fs::write(&path, src).unwrap();
    for legacy in [false, true] {
        let mut flow = PyFlow::new(Some(dir.path().to_path_buf()));
        flow.resolution_2_1 = legacy;
        let env = if legacy {
            vec!["typed.render()"]
        } else {
            vec!["env.render()", "make(Env).render()", "typed.render()"]
        };
        let custom = if legacy {
            vec![]
        } else {
            vec!["make(cls=Custom).render()"]
        };
        for (class, expected) in [("Env", env), ("Custom", custom)] {
            let start = src.find(&format!("class {class}")).unwrap();
            let name = start + src[start..].find("def render").unwrap() + 4;
            let result = flow
                .call_graph(
                    &path,
                    src,
                    ByteRange::new(name as u32, (name + "render".len()) as u32),
                    CallGraphOptions {
                        direction: CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap();
            let mut sites: Vec<_> = result
                .files
                .iter()
                .flat_map(|f| &f.entries)
                .map(|edge| edge.call_site.as_ref().unwrap().1)
                .collect();
            sites.sort_by_key(|site| site.start);
            assert_eq!(
                sites,
                expected
                    .into_iter()
                    .map(|call| range_of(src, call))
                    .collect::<Vec<_>>(),
                "{class}, legacy = {legacy}"
            );
        }
    }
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

#[test]
fn reading_an_instance_property_calls_the_getter() {
    let src = r#"class Service:
    @property
    def size(self):
        return 2

    def describe(self):
        return self.size

class Child(Service):
    pass

def use(unknown):
    s = Child()
    s.size = 1
    return [s.size, Service.size, unknown.size, s.describe]
"#;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("service.py");
    std::fs::write(&path, src).unwrap();
    let flow = PyFlow::new(Some(dir.path().to_path_buf()));
    let line = range_of(src, "return [s.size");
    let read = ByteRange::new(line.start + 8, line.end);
    let callee = flow
        .call_graph(&path, src, read, CallGraphOptions::default())
        .unwrap();
    let edges: Vec<_> = callee.files.iter().flat_map(|f| &f.entries).collect();
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].via, CallEdgeKind::Getter);
    assert_eq!(edges[0].name.as_deref(), Some("size"));

    let name = range_of(src, "size(self");
    let callers = flow
        .call_graph(
            &path,
            src,
            ByteRange::new(name.start, name.start + 4),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    let sites: Vec<_> = callers
        .files
        .iter()
        .flat_map(|f| &f.entries)
        .filter(|e| e.via == CallEdgeKind::Getter)
        .map(|e| e.call_site.as_ref().unwrap().1)
        .collect();
    assert_eq!(sites, vec![range_of(src, "self.size"), read]);
}
