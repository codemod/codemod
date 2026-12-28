//! Where `symbols("python").definition` lands for a use of an imported name,
//! when the run told the provider only about the importing file.

use language_core::{ByteRange, DefinitionOptions, SemanticProvider};
use language_python::RuffSemanticProvider;
use tempfile::TempDir;

/// Where the last use of `name` in `file` lands, as `file:line kind name`,
/// on a workspace provider told only about `file`.
fn definition(files: &[(&str, &str)], file: &str, name: &str) -> Option<String> {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let path = root.join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    provider.notify_file_processed(&path, &text).unwrap();
    let start = text.rfind(name).unwrap() as u32;
    let range = ByteRange::new(start, start + name.len() as u32);
    let found = provider
        .get_definition(&path, range, DefinitionOptions::default())
        .unwrap()?;
    let at = &found.location;
    let line = found.content[..at.range.start as usize]
        .matches('\n')
        .count()
        + 1;
    Some(format!(
        "{}:{line} {} {}",
        at.file_path.strip_prefix(&root).unwrap().display(),
        found.kind.as_str(),
        &found.content[at.range.start as usize..at.range.end as usize],
    ))
}

#[test]
fn a_from_import_lands_on_the_declaration_in_the_imported_module() {
    let files = [
        ("pkg/__init__.py", ""),
        (
            "pkg/signals.py",
            "from x import Signal\norder_placed = Signal()\n",
        ),
        (
            "pkg/checkout.py",
            "from pkg.signals import order_placed\n\ndef place():\n    order_placed.send()\n",
        ),
    ];
    assert_eq!(
        definition(&files, "pkg/checkout.py", "order_placed").as_deref(),
        Some("pkg/signals.py:2 external order_placed")
    );
}

#[test]
fn a_name_a_package_init_re_exports_lands_where_it_is_declared() {
    let files = [
        ("app/__init__.py", "from .pagination import paginate\n"),
        (
            "app/pagination.py",
            "def paginate(rows):\n    return rows\n",
        ),
        ("main.py", "from app import paginate\n\npaginate([])\n"),
    ];
    assert_eq!(
        definition(&files, "main.py", "paginate").as_deref(),
        Some("app/pagination.py:1 external paginate")
    );
}

#[test]
fn an_import_from_a_module_outside_the_workspace_stays_the_import() {
    let files = [(
        "main.py",
        "from django.dispatch import receiver\n\nreceiver(1)\n",
    )];
    assert_eq!(
        definition(&files, "main.py", "receiver").as_deref(),
        Some("main.py:1 import receiver")
    );
}

#[test]
fn method_calls_resolve_on_self_and_annotated_locals() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let methods = root.join("e.py");
    let callers = root.join("f.py");
    let class = "\
class E:
    def run(self):
        return self.helper()

    def helper(self):
        return 1
";
    let local = "\
from e import E

def opt(obj, name):
    h: E | None = getattr(obj, name, None)
    if h is not None:
        h.helper()
";
    std::fs::write(&methods, class).unwrap();
    std::fs::write(&callers, local).unwrap();
    let provider = RuffSemanticProvider::workspace_scope(root);
    let method = class.rfind("helper").unwrap() as u32;
    for (path, text) in [(&methods, class), (&callers, local)] {
        let start = text.find("helper").unwrap() as u32;
        let definition = || {
            provider
                .get_definition(
                    path,
                    ByteRange::new(start, start + 6),
                    DefinitionOptions::default(),
                )
                .unwrap()
        };
        let found = definition().unwrap();
        assert_eq!(found.location.file_path, methods);
        assert_eq!(found.location.range, ByteRange::new(method, method + 6));
        assert!(language_python::with_2_1_symbols(definition).is_none());
    }
}

#[test]
fn plain_self_and_cls_members_resolve_to_their_definitions() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let path = root.join("engine.py");
    let source = "\
class Other:
    CACHE = 'other'

class Engine:
    CACHE = {}
    LIMIT: int = 0

    def __init__(self, fast):
        if fast:
            self.impl = 'fast'
        else:
            self.impl = 'slow'

    @property
    def args(self):
        return ()

    @args.setter
    def args(self, value):
        pass

    def fallback(self):
        pass

    def run(self):
        a = self.args
        c = self.CACHE
        f = getattr(self, 'x', self.fallback)
        i = self.impl
        self.CACHE = c
        self.args = a

    @classmethod
    def configure(cls):
        limit = cls.LIMIT
        cls.LIMIT = limit
        cls.setting = True
        return cls.setting

    @staticmethod
    def unrelated(self):
        return self.CACHE
";
    std::fs::write(&path, source).unwrap();
    let provider = RuffSemanticProvider::workspace_scope(root);
    let range_in = |context: &str, name: &str| {
        let at = source.find(context).unwrap() + context.find(name).unwrap();
        ByteRange::new(at as u32, (at + name.len()) as u32)
    };
    let definition = |context: &str, name: &str| {
        provider
            .get_definition(&path, range_in(context, name), DefinitionOptions::default())
            .unwrap()
    };
    for (query, name, declaration, target) in [
        ("a = self.args", "args", "def args(self):", "args"),
        ("c = self.CACHE", "CACHE", "CACHE = {}", "CACHE"),
        (
            "self.fallback",
            "fallback",
            "def fallback(self)",
            "fallback",
        ),
        ("i = self.impl", "impl", "self.impl = 'fast'", "self.impl"),
        (
            "self.impl = 'fast'",
            "impl",
            "self.impl = 'fast'",
            "self.impl",
        ),
        ("self.CACHE = c", "CACHE", "CACHE = {}", "CACHE"),
        ("self.args = a", "args", "def args(self):", "args"),
        ("limit = cls.LIMIT", "LIMIT", "LIMIT: int", "LIMIT"),
        ("cls.LIMIT = limit", "LIMIT", "LIMIT: int", "LIMIT"),
        (
            "return cls.setting",
            "setting",
            "cls.setting = True",
            "cls.setting",
        ),
    ] {
        let found = definition(query, name).unwrap_or_else(|| panic!("no definition for {query}"));
        assert_eq!(found.location.file_path, path, "{query}");
        assert_eq!(
            found.location.range,
            range_in(declaration, target),
            "{query}"
        );
        assert_eq!(found.kind, language_core::DefinitionKind::Local, "{query}");
    }
    assert!(definition("return self.CACHE", "CACHE").is_none());
    assert!(language_python::with_2_1_symbols(|| definition("a = self.args", "args")).is_none());
}
