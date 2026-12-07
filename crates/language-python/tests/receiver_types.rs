//! Member lookups through the receiver's type where ty has no answer
//! (`self` it types as Unknown, an un-annotated function's result, an ORM
//! result whose library is not installed) or where types are off:
//! definition, references, callees and `field` flow edges, per receiver
//! shape. Answers ty already gives stay as they are.

use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, DefinitionOptions,
    FlowDirection, FlowEdgeKind, FlowOptions, SemanticProvider,
};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

const REPO: &str = r#"from abc import ABC, abstractmethod
from typing import Generic, Optional, Protocol, TypeVar, Union
from typing_extensions import Self, TypeAlias


class Repo:
    label: str = ""

    def __init__(self):
        self.label = "x"

    def find(self, key):
        return key

    @classmethod
    def create(cls):
        return cls()

    @classmethod
    def build(cls) -> "Repo":
        return cls()

    @classmethod
    def make(cls) -> Self:
        return cls()


class Other:
    def find(self, key):
        return key


class Client:
    def send(self, msg):
        return msg


T = TypeVar("T")


class Box(Generic[T]):
    v: T

    def __init__(self, v: T):
        self.v = v


class RepoBox(Box[Repo]):
    pass


RepoT = Repo
RepoA: TypeAlias = Repo


class Store(Protocol):
    def load(self, key):
        ...


class DiskStore(Store):
    def load(self, key):
        return key


class Runner(ABC):
    @abstractmethod
    def run(self):
        ...


class FastRunner(Runner):
    def run(self):
        return 1


class Shape(Protocol):
    def area(self):
        ...


class Square(Shape):
    def area(self):
        return 1


class Circle(Shape):
    def area(self):
        return 2
"#;

const SVC: &str = r#"import typing
from typing import Any, Optional, Union

from repo import Box, Client, Circle, Other, Repo, RepoA, RepoBox, RepoT, Runner, Shape, Store


def make_repo():
    return Repo()


def typed_repo() -> Repo:
    return Repo()


async def load_repo() -> Repo:
    return Repo()


def either(flag):
    if flag:
        return Repo()
    return Other()


class Svc:
    other: Repo

    def __init__(self, repo: Repo, client: Client):
        self.repo = repo
        self.client = client

    @property
    def prop_repo(self) -> Repo:
        return self.repo

    def get_repo(self) -> Repo:
        return self.repo

    def plain_repo(self):
        return Repo()

    def s1_self_repo(self):
        return self.repo.find(1)

    def s1_class_level(self):
        return self.other.find(1)

    def s1_property(self):
        return self.prop_repo.find(1)

    def s3_method_return(self):
        return self.get_repo().find(1)

    def s3_plain_method(self):
        return self.plain_repo().find(1)


def s1_svc_client(svc: Svc):
    return svc.client.send(1)


def s2_optional(r: Optional[Repo]):
    return r.find(1)


def s2_pipe(r: Repo | None):
    return r.find(1)


def s2_cast(x):
    r = typing.cast(Repo, x)
    return r.find(1)


def s2_alias(r: RepoT):
    return r.find(1)


def s2_typealias(r: RepoA):
    return r.find(1)


def s3_make():
    return make_repo().find(1)


def s3_typed():
    return typed_repo().find(1)


async def s3_await():
    return (await load_repo()).find(1)


def s3_classmethod():
    return Repo.create().find(1)


def s3_classmethod_str():
    return Repo.build().find(1)


def s3_classmethod_self():
    return Repo.make().find(1)


def s4_generic(box: Box[Repo]):
    return box.v.find(1)


def s4_subclass(box: RepoBox):
    return box.v.find(1)


def s5_protocol(s: Store):
    return s.load(1)


def s5_abc(r: Runner):
    return r.run()


def n_any(r: Any):
    return r.find(1)


def n_union(r: Union[Repo, Other]):
    return r.find(1)


def n_two_returns(flag):
    return either(flag).find(1)


def n_unbound(box: Box):
    return box.v.find(1)


def n_two_impls(s: Shape):
    return s.area()


def s1_label(svc: Svc):
    return svc.repo.label


def f_optional(r: Optional[Repo]):
    return r.label


def f_cast(x):
    return typing.cast(Repo, x).label


def f_make():
    return make_repo().label


def f_classmethod():
    return Repo.create().label


def f_box(box: Box[Repo]):
    return box.v.label


def f_subbox(box: RepoBox):
    return box.v.label


def f_prop(svc: Svc):
    return svc.prop_repo.label


def f_get(svc: Svc):
    return svc.get_repo().label


async def f_await():
    return (await load_repo()).label


def f_union(r: Union[Repo, Other]):
    return r.label
"#;

const EXT: &str = "from flask_sqlalchemy import SQLAlchemy\n\ndb = SQLAlchemy()\n";

const MODELS: &str = r#"from extensions import db


class Conversation(db.Model):
    name = db.Column(db.String)

    def rename(self, name):
        self.name = name
"#;

const TASK: &str = r#"from sqlalchemy import select

from extensions import db
from models import Conversation


def s6_orm(conversation_id):
    conversation = db.session.scalar(select(Conversation).where(Conversation.id == conversation_id))
    print(conversation.name)
    conversation.rename("x")
"#;

struct Workspace {
    _dir: TempDir,
    root: PathBuf,
    provider: RuffSemanticProvider,
}

const FILES: &[(&str, &str)] = &[
    ("repo.py", REPO),
    ("svc.py", SVC),
    ("extensions.py", EXT),
    ("models.py", MODELS),
    ("task.py", TASK),
];

impl Workspace {
    fn new(types: bool) -> Self {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for (name, text) in FILES {
            fs::write(root.join(name), text).unwrap();
        }
        let provider = RuffSemanticProvider::workspace_scope(root.clone()).with_types(types);
        for (name, text) in FILES {
            provider
                .notify_file_processed(&root.join(name), text)
                .unwrap();
        }
        Workspace {
            _dir: dir,
            root,
            provider,
        }
    }

    /// The first `needle` after the first `context` in `file`.
    fn at(&self, file: &str, context: &str, needle: &str) -> (PathBuf, ByteRange) {
        let path = self.root.join(file);
        let text = fs::read_to_string(&path).unwrap();
        let around = text
            .find(context)
            .unwrap_or_else(|| panic!("{context} in {file}"));
        let start = around
            + text[around..]
                .find(needle)
                .unwrap_or_else(|| panic!("{needle} after {context} in {file}"));
        (
            path,
            ByteRange::new(start as u32, (start + needle.len()) as u32),
        )
    }

    /// The member name after `.` past `context`.
    fn member(&self, file: &str, context: &str, name: &str) -> (PathBuf, ByteRange) {
        let (path, dotted) = self.at(file, context, &format!(".{name}"));
        (path, ByteRange::new(dotted.start + 1, dotted.end))
    }

    fn definition(&self, (path, range): &(PathBuf, ByteRange)) -> Option<(PathBuf, ByteRange)> {
        self.provider
            .get_definition(path, *range, DefinitionOptions::default())
            .unwrap()
            .map(|def| (def.location.file_path, def.location.range))
    }

    fn references(&self, (path, range): &(PathBuf, ByteRange)) -> Vec<(PathBuf, ByteRange)> {
        let found = self.provider.find_references(path, *range).unwrap();
        found
            .files
            .iter()
            .flat_map(|file| {
                file.locations
                    .iter()
                    .map(|at| (file.file_path.clone(), at.range))
            })
            .collect()
    }

    /// (callee's file and name range, how) for the calls `function` makes.
    fn callees(&self, file: &str, function: &str) -> Vec<(PathBuf, ByteRange, CallEdgeKind)> {
        let (path, range) = self.at(file, &format!("def {function}("), function);
        let result = self
            .provider
            .get_call_graph(
                &path,
                range,
                CallGraphOptions {
                    direction: CallGraphDirection::Callees,
                    ..Default::default()
                },
            )
            .unwrap();
        result
            .files
            .iter()
            .flat_map(|file| file.entries.iter().map(move |entry| (file, entry)))
            .filter(|(_, entry)| entry.resolved)
            .map(|(file, entry)| (file.file_path.clone(), entry.range, entry.via))
            .collect()
    }

    /// Files the `field` steps back from a member read land in.
    fn field_sources(&self, (path, range): &(PathBuf, ByteRange)) -> Vec<PathBuf> {
        let result = self
            .provider
            .get_data_flow(
                path,
                *range,
                FlowOptions {
                    direction: FlowDirection::Backward,
                    interprocedural: true,
                    ..Default::default()
                },
            )
            .unwrap();
        result
            .files
            .iter()
            .filter(|file| {
                file.steps
                    .iter()
                    .any(|step| step.via == FlowEdgeKind::Field)
            })
            .map(|file| file.file_path.clone())
            .collect()
    }
}

/// Each receiver shape's `find` (or `send`) call: (function, member).
const SHAPES: &[(&str, &str)] = &[
    ("s1_self_repo", "find"),
    ("s1_class_level", "find"),
    ("s1_property", "find"),
    ("s1_svc_client", "send"),
    ("s2_optional", "find"),
    ("s2_pipe", "find"),
    ("s2_cast", "find"),
    ("s2_alias", "find"),
    ("s2_typealias", "find"),
    ("s3_method_return", "find"),
    ("s3_plain_method", "find"),
    ("s3_make", "find"),
    ("s3_typed", "find"),
    ("s3_await", "find"),
    ("s3_classmethod", "find"),
    ("s3_classmethod_str", "find"),
    ("s3_classmethod_self", "find"),
    ("s4_generic", "find"),
    ("s4_subclass", "find"),
];

/// The `.label` reads, one per receiver shape.
const LABEL_READS: &[&str] = &[
    "f_optional",
    "f_cast",
    "f_make",
    "f_classmethod",
    "f_box",
    "f_subbox",
    "f_prop",
    "f_get",
    "f_await",
];

fn declaration(ws: &Workspace, name: &str) -> (PathBuf, ByteRange) {
    let class = if name == "send" {
        "class Client"
    } else {
        "class Repo"
    };
    let (path, def) = ws.at("repo.py", class, &format!("def {name}"));
    (path, ByteRange::new(def.start + 4, def.end))
}

#[test]
fn definition_lands_on_the_member_for_each_receiver_shape() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        for (function, name) in SHAPES {
            let use_ = ws.member("svc.py", &format!("def {function}("), name);
            assert_eq!(
                ws.definition(&use_),
                Some(declaration(&ws, name)),
                "{function}, types {types}"
            );
        }
        for function in LABEL_READS {
            let use_ = ws.member("svc.py", &format!("def {function}("), "label");
            assert_eq!(
                ws.definition(&use_),
                Some(ws.at("repo.py", "class Repo", "label")),
                "{function}, types {types}"
            );
        }
        // `self.repo` itself: what `__init__` assigns.
        let repo = ws.member("svc.py", "def s1_self_repo(", "repo");
        assert_eq!(
            ws.definition(&repo),
            Some(ws.member("svc.py", "def __init__", "repo")),
            "types {types}"
        );
    }
}

#[test]
fn callees_follow_each_receiver_shape() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        for (function, name) in SHAPES {
            let (path, range) = declaration(&ws, name);
            let found = ws.callees("svc.py", function);
            let call = found
                .iter()
                .find(|(p, r, _)| *p == path && range.is_within(r))
                .unwrap_or_else(|| panic!("{function} calls {name}, types {types}: {found:?}"));
            // ty's answers stay ty's: what it resolves keeps `via: type`.
            let by_ty = types
                && matches!(
                    *function,
                    "s2_cast" | "s3_await" | "s4_generic" | "s4_subclass"
                );
            let expected = if by_ty {
                CallEdgeKind::Type
            } else {
                CallEdgeKind::Method
            };
            assert_eq!(call.2, expected, "{function}, types {types}");
        }
    }
}

#[test]
fn references_include_uses_through_each_receiver_shape() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        let find = ws.references(&declaration(&ws, "find"));
        for (function, name) in SHAPES.iter().filter(|(_, name)| *name == "find") {
            let use_ = ws.member("svc.py", &format!("def {function}("), name);
            assert!(find.contains(&use_), "{function}, types {types}");
        }
        let label = ws.references(&ws.at("repo.py", "class Repo", "label"));
        for function in LABEL_READS {
            let use_ = ws.member("svc.py", &format!("def {function}("), "label");
            assert!(label.contains(&use_), "{function}, types {types}");
        }
    }
}

#[test]
fn field_edges_reach_the_store_through_each_receiver_shape() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        for function in LABEL_READS {
            let use_ = ws.member("svc.py", &format!("def {function}("), "label");
            assert!(
                ws.field_sources(&use_).contains(&ws.root.join("repo.py")),
                "{function}, types {types}"
            );
        }
        let name = ws.member("task.py", "print(", "name");
        assert!(
            ws.field_sources(&name).contains(&ws.root.join("models.py")),
            "types {types}"
        );
    }
}

#[test]
fn an_orm_result_s_members_resolve_on_the_model() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        let name = ws.member("task.py", "print(", "name");
        let declared = ws.at("models.py", "class Conversation", "name");
        assert_eq!(
            ws.definition(&name),
            Some(declared.clone()),
            "types {types}"
        );
        assert!(ws.references(&declared).contains(&name), "types {types}");
        // Asked at the use: the declaration, and the model's own uses.
        let from_use = ws.references(&name);
        assert!(
            from_use.contains(&declared),
            "types {types}: {from_use:?} {declared:?}"
        );
        assert!(
            from_use.contains(&ws.member("models.py", "def rename", "name")),
            "types {types}"
        );
        let rename = ws.member("task.py", "conversation.rename", "rename");
        let method = ws.at("models.py", "def rename", "rename");
        assert_eq!(
            ws.definition(&rename),
            Some(method.clone()),
            "types {types}"
        );
        assert!(
            ws.callees("task.py", "s6_orm")
                .iter()
                .any(|(p, r, via)| *p == method.0
                    && method.1.is_within(r)
                    && *via == CallEdgeKind::Method),
            "types {types}"
        );
    }
}

#[test]
fn a_protocol_or_abc_with_one_subclass_answers_for_its_implementation() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        let use_ = ws.member("svc.py", "def s5_protocol(", "load");
        let protocol = ws.at("repo.py", "class Store", "load");
        let implementation = ws.at("repo.py", "class DiskStore", "load");
        assert_eq!(
            ws.definition(&use_),
            Some(protocol.clone()),
            "types {types}"
        );
        let of_protocol = ws.references(&protocol);
        assert!(of_protocol.contains(&implementation), "types {types}");
        assert!(of_protocol.contains(&use_), "types {types}");
        let of_implementation = ws.references(&implementation);
        assert!(of_implementation.contains(&protocol), "types {types}");
        assert!(of_implementation.contains(&use_), "types {types}");

        let abc_use = ws.member("svc.py", "def s5_abc(", "run");
        let abstract_run = ws.at("repo.py", "class Runner", "run");
        let concrete_run = ws.at("repo.py", "class FastRunner", "run");
        assert_eq!(
            ws.definition(&abc_use),
            Some(abstract_run.clone()),
            "types {types}"
        );
        let of_concrete = ws.references(&concrete_run);
        assert!(of_concrete.contains(&abstract_run), "types {types}");
        assert!(of_concrete.contains(&abc_use), "types {types}");
    }
}

#[test]
fn receivers_with_no_one_class_give_no_answer() {
    for types in [true, false] {
        let ws = Workspace::new(types);
        for function in ["n_any", "n_two_returns", "n_unbound"] {
            let use_ = ws.member("svc.py", &format!("def {function}("), "find");
            assert_eq!(ws.definition(&use_), None, "{function}, types {types}");
            assert!(
                !ws.references(&declaration(&ws, "find")).contains(&use_),
                "{function}, types {types}"
            );
        }
        for function in ["n_any", "n_unbound"] {
            assert_eq!(
                ws.callees("svc.py", function),
                vec![],
                "{function}, types {types}"
            );
        }
        // A protocol with two implementations: neither answers for it.
        let square = ws.at("repo.py", "class Square", "area");
        let shape = ws.at("repo.py", "class Shape", "area");
        let use_ = ws.member("svc.py", "def n_two_impls(", "area");
        let of_square = ws.references(&square);
        assert!(!of_square.contains(&shape), "types {types}");
        assert!(!of_square.contains(&use_), "types {types}");
        assert!(!ws.references(&shape).contains(&square), "types {types}");
    }
}
