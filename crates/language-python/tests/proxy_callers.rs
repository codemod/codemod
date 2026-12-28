use language_core::{ByteRange, CallGraphDirection, CallGraphOptions, SemanticProvider};
use language_python::RuffSemanticProvider;
use tempfile::TempDir;

#[test]
fn a_call_on_a_proxy_reaches_the_method_on_its_second_base_without_ty() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = "class App:\n    def render(self):\n        pass\n";
    let proxy = "\
from typing import TYPE_CHECKING, Protocol, TypeVar

if TYPE_CHECKING:
    from .app import App
    T = TypeVar('T', covariant=True)
    class ProxyMixin(Protocol[T]):
        def _get_current_object(self) -> T: ...
    class AppProxy(ProxyMixin[App], App): ...

current_app: AppProxy = make_proxy()
";
    let user = "\
from .globals import current_app

def show():
    return current_app.render()
";
    for (file, content) in [
        ("src/pkg/__init__.py", ""),
        ("src/pkg/app.py", app),
        ("src/pkg/globals.py", proxy),
        ("src/pkg/helpers.py", user),
    ] {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    let call_sites = |compat| {
        let provider =
            RuffSemanticProvider::workspace_scope(root.clone()).with_2_1_resolution(compat);
        let start = app.find("render").unwrap() as u32;
        provider
            .get_call_graph(
                &root.join("src/pkg/app.py"),
                ByteRange::new(start, start + 6),
                CallGraphOptions {
                    direction: CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap()
            .files
            .into_iter()
            .flat_map(|file| file.entries)
            .filter_map(|entry| entry.call_site)
            .collect::<Vec<_>>()
    };
    let call = "current_app.render()";
    let start = user.find(call).unwrap() as u32;
    assert_eq!(
        call_sites(false),
        [(
            root.join("src/pkg/helpers.py"),
            ByteRange::new(start, start + call.len() as u32),
        )]
    );
    assert!(call_sites(true).is_empty());
}
