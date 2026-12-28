use language_core::{ByteRange, DefinitionOptions, SemanticProvider};
use language_python::{with_2_1_symbols, RuffSemanticProvider};
use tempfile::TempDir;

#[test]
fn local_class_factory_results_reach_the_instance_method() {
    let source = r#"from typing import Self

class Svc:
    def __init__(self, n):
        self.n = n

    @classmethod
    def make(cls, n):
        return cls(n)

    @classmethod
    def make_self(cls, n):
        return Self(n)

    def run(self):
        return self.n

class Other:
    def run(self):
        return 0

s = Svc.make(1)
s.run()
t = Svc.make_self(2)
t.run()
Svc(3).run()
Svc.make(4).run()
Other().run()

def uncertain(s):
    s.run()

def reassigned(value):
    s = Svc.make(4)
    s = value
    s.run()
"#;
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let path = root.join("svc.py");
    std::fs::write(&path, source).unwrap();
    let run = |prefix: &str| {
        let start = (source.find(&format!("{prefix}run")).unwrap() + prefix.len()) as u32;
        ByteRange::new(start, start + 3)
    };
    let declaration = run("    def ");
    let calls = [
        run("\ns."),
        run("\nt."),
        run("\nSvc(3)."),
        run("\nSvc.make(4)."),
    ];
    let expected: Vec<_> = std::iter::once(declaration)
        .chain(calls)
        .map(|range| range.start)
        .collect();

    for provider in [
        RuffSemanticProvider::workspace_scope(root),
        RuffSemanticProvider::file_scope(),
    ] {
        for (start, _) in source.match_indices("    s.run()") {
            let start = (start + "    s.".len()) as u32;
            assert!(provider
                .get_definition(
                    &path,
                    ByteRange::new(start, start + 3),
                    DefinitionOptions::default()
                )
                .unwrap()
                .is_none());
        }
        for range in calls {
            let found = provider
                .get_definition(&path, range, DefinitionOptions::default())
                .unwrap()
                .unwrap_or_else(|| panic!("no definition for {range:?} via {provider:?}"));
            assert_eq!(found.location.file_path, path);
            assert_eq!(found.location.range, declaration);
        }
        for query in std::iter::once(declaration).chain(calls) {
            let refs = provider.find_references(&path, query).unwrap();
            let mut starts: Vec<_> = refs
                .files
                .iter()
                .flat_map(|file| &file.locations)
                .map(|location| location.range.start)
                .collect();
            starts.sort_unstable();
            assert_eq!(starts, expected, "{query:?} via {provider:?}");
        }
        with_2_1_symbols(|| {
            assert!(provider
                .get_definition(&path, calls[1], DefinitionOptions::default())
                .unwrap()
                .is_none());
            assert!(!provider
                .find_references(&path, declaration)
                .unwrap()
                .files
                .iter()
                .flat_map(|file| &file.locations)
                .any(|location| location.range == calls[1]));
        });
    }
}
