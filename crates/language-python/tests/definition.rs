//! Where `symbols("python").definition` lands for a use of an imported name,
//! when the run told the provider only about the importing file.

use language_core::{ByteRange, DefinitionOptions, SemanticProvider};
use language_python::RuffSemanticProvider;
use tempfile::TempDir;

/// Where the last use of `name` in `file` lands, as `file:line kind name`,
/// on a workspace provider told only about `file`.
fn definition(files: &[(&str, &str)], file: &str, name: &str) -> Option<String> {
    let text = files.iter().find(|(path, _)| *path == file).unwrap().1;
    definition_at(files, file, text.rfind(name).unwrap(), name)
}

/// Where `name` at byte `at` in `file` lands, as for [`definition`].
fn definition_at(files: &[(&str, &str)], file: &str, at: usize, name: &str) -> Option<String> {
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
    let start = at as u32;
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

/// A Flask-style app whose packages sit under `api/`, not the workspace
/// root: `bp` is assigned in the package's `__init__.py`, which imports its
/// submodules at the bottom (a circular import).
fn blueprint_app() -> Vec<(&'static str, &'static str)> {
    vec![
        ("api/pyproject.toml", "[project]\nname = \"api\"\n"),
        ("api/controllers/__init__.py", ""),
        (
            "api/controllers/console/__init__.py",
            "from flask import Blueprint\n\nbp = Blueprint(\"console\", __name__)\n\nfrom . import leads\n",
        ),
        (
            "api/controllers/console/leads.py",
            "from controllers.console import bp\n\n@bp.route(\"/leads\")\ndef leads():\n    return []\n",
        ),
    ]
}

#[test]
fn a_name_assigned_in_a_package_init_lands_on_the_assignment() {
    assert_eq!(
        definition(&blueprint_app(), "api/controllers/console/leads.py", "bp").as_deref(),
        Some("api/controllers/console/__init__.py:3 external bp")
    );
}

#[test]
fn the_imported_name_itself_lands_on_the_assignment_in_the_package_init() {
    let files = blueprint_app();
    // The `bp` in the import statement, not the use.
    let at = files[3].1.find("bp").unwrap();
    assert_eq!(
        definition_at(&files, "api/controllers/console/leads.py", at, "bp").as_deref(),
        Some("api/controllers/console/__init__.py:3 external bp")
    );
}

#[test]
fn a_two_hop_re_export_chain_lands_where_the_name_is_declared() {
    let files = [
        ("lib/__init__.py", "from .api import client\n"),
        ("lib/api/__init__.py", "from .http import client\n"),
        ("lib/api/http.py", "client = object()\n"),
        ("main.py", "from lib import client\n\nclient.get()\n"),
    ];
    assert_eq!(
        definition(&files, "main.py", "client").as_deref(),
        Some("lib/api/http.py:1 external client")
    );
}

/// `import a.b.c as h`: `h` and its members, under a workspace root ty
/// does not resolve from.
fn aliased_module() -> Vec<(&'static str, &'static str)> {
    vec![
        ("src2/lib/__init__.py", ""),
        ("src2/lib/api/__init__.py", ""),
        ("src2/lib/api/http.py", "def get():\n    pass\n"),
        ("src2/lib/main.py", "import lib.api.http as h\n\nh.get()\n"),
    ]
}

#[test]
fn an_aliased_import_of_a_dotted_module_lands_on_the_module() {
    let files = aliased_module();
    let at = files[3].1.rfind("h.get").unwrap();
    let found = definition_at(&files, "src2/lib/main.py", at, "h").unwrap();
    assert!(
        found.starts_with("src2/lib/api/http.py:1 external"),
        "{found}"
    );
}

#[test]
fn a_member_of_an_aliased_dotted_module_lands_on_its_declaration() {
    assert_eq!(
        definition(&aliased_module(), "src2/lib/main.py", "get").as_deref(),
        Some("src2/lib/api/http.py:1 external get")
    );
}

/// Two services with a top-level package of the same name: which `app` an
/// import means depends on the importing file, so ty is not told about
/// either, and the provider's own module resolution answers.
fn two_services() -> Vec<(&'static str, &'static str)> {
    let mut files = Vec::new();
    for (init, db, views) in [
        (
            "services/a/app/__init__.py",
            "services/a/app/db.py",
            "services/a/app/views.py",
        ),
        (
            "services/b/app/__init__.py",
            "services/b/app/db.py",
            "services/b/app/views.py",
        ),
    ] {
        files.push((init, "from app.db import connect\n"));
        files.push((db, "def connect():\n    pass\n"));
        files.push((
            views,
            "import app.db as d\nfrom app import connect as c\n\nd.connect()\nc()\n",
        ));
    }
    files
}

#[test]
fn an_aliased_module_ty_does_not_resolve_lands_on_the_importing_services_module() {
    let files = two_services();
    let views = files[5].1;
    let found = definition_at(
        &files,
        "services/b/app/views.py",
        views.rfind("d.").unwrap(),
        "d",
    )
    .unwrap();
    assert!(
        found.starts_with("services/b/app/db.py:1 external"),
        "{found}"
    );
}

#[test]
fn a_member_of_a_module_ty_does_not_resolve_lands_on_its_declaration() {
    assert_eq!(
        definition(&two_services(), "services/b/app/views.py", "connect").as_deref(),
        Some("services/b/app/db.py:1 external connect")
    );
}

#[test]
fn an_import_name_ty_does_not_resolve_lands_through_the_package_init() {
    let files = two_services();
    let views = files[5].1;
    // `connect` in `from app import connect as c`, then the alias `c`.
    let at = views.find("connect as").unwrap();
    assert_eq!(
        definition_at(&files, "services/b/app/views.py", at, "connect").as_deref(),
        Some("services/b/app/db.py:1 external connect")
    );
    assert_eq!(
        definition_at(
            &files,
            "services/b/app/views.py",
            views.rfind("c()").unwrap(),
            "c"
        )
        .as_deref(),
        Some("services/b/app/db.py:1 external connect")
    );
}

/// A builtin's definition is in ty's bundled typeshed stubs
/// (`stdlib/builtins.pyi`). Asking about that node again (the next step of
/// a crawl over `definition`, or `references` of a builtin's use, which asks
/// from its declaration) has no answer; it failed to read the stub before.
#[test]
fn a_question_about_a_bundled_stub_has_no_answer() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let text = "def name(value):\n    return isinstance(value, str)\n";
    let path = root.join("app.py");
    std::fs::write(&path, text).unwrap();
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    provider.notify_file_processed(&path, text).unwrap();
    let start = text.find("str").unwrap() as u32;
    let found = provider
        .get_definition(
            &path,
            ByteRange::new(start, start + 3),
            DefinitionOptions::default(),
        )
        .unwrap()
        .expect("str is defined in the bundled stubs");
    let stub = found.location.file_path.clone();
    assert_eq!(stub.to_str(), Some("stdlib/builtins.pyi"));
    let range = found.location.range;
    assert!(provider
        .get_definition(&stub, range, DefinitionOptions::default())
        .unwrap()
        .is_none());
    assert!(provider
        .find_references(&stub, range)
        .unwrap()
        .files
        .is_empty());
    assert!(provider.get_type(&stub, range).unwrap().is_none());
}
