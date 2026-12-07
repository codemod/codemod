//! Types worked out from the code where ty has none: the library a value
//! comes from is not installed (the usual case for a codemod's target), so
//! ty says `Unknown`. Each shape is checked with types on (ty first, then
//! inference) and off (inference only).

use language_core::{ByteRange, SemanticProvider};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

struct Workspace {
    _dir: TempDir,
    root: PathBuf,
    provider: RuffSemanticProvider,
}

impl Workspace {
    fn new(files: &[(&str, &str)], types: bool) -> Self {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for (name, text) in files {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let provider = RuffSemanticProvider::workspace_scope(root.clone()).with_types(types);
        Workspace {
            _dir: dir,
            root,
            provider,
        }
    }

    /// The type of the first `needle` after the first `context` in `file`.
    fn type_in(&self, file: &str, context: &str, needle: &str) -> Option<String> {
        let path = self.root.join(file);
        let text = fs::read_to_string(&path).unwrap();
        let around = text
            .find(context)
            .unwrap_or_else(|| panic!("{context} in {file}"));
        let start = around
            + text[around..]
                .find(needle)
                .unwrap_or_else(|| panic!("{needle} after {context} in {file}"));
        self.provider
            .get_type(
                &path,
                ByteRange::new(start as u32, (start + needle.len()) as u32),
            )
            .unwrap()
    }
}

/// Asserts the type of `needle` (after `context`) in `file`, with types on
/// and off.
fn check(files: &[(&str, &str)], file: &str, context: &str, needle: &str, expected: Option<&str>) {
    for types in [true, false] {
        let ws = Workspace::new(files, types);
        assert_eq!(
            ws.type_in(file, context, needle).as_deref(),
            expected,
            "`{needle}` after `{context}` in {file}, types {}",
            if types { "on" } else { "off" }
        );
    }
}

// The aiforge shape: an app under `api/`, Flask-SQLAlchemy's `db` from an
// extension module, models under `models/`; neither flask_sqlalchemy nor
// sqlalchemy is installed.
const EXTENSIONS: &str = "\
from flask_sqlalchemy import SQLAlchemy

db = SQLAlchemy()
";

const MODELS: &str = "\
from extensions import db


class Conversation(db.Model):
    __tablename__ = \"conversations\"

    def rename(self, name):
        self.name = name


class Message(db.Model):
    pass
";

const TASK: &str = "\
from sqlalchemy import select

from extensions import db
from models.conversation import Conversation, Message


def generate_conversation_summary_task(conversation_id: str):
    conversation = db.session.scalar(select(Conversation).where(Conversation.id == conversation_id))
    if not conversation:
        return
    conversation.rename(\"x\")


def by_get(conversation_id):
    found = db.session.get(Conversation, conversation_id)
    return found


def by_query(conversation_id):
    first = db.session.query(Conversation).filter(Conversation.id == conversation_id).first()
    one = db.session.query(Conversation).one()
    by_id = db.session.query(Conversation).get(conversation_id)
    every = db.session.query(Conversation).filter_by(name=\"a\").all()
    return first, one, by_id, every


def by_scalars():
    stmt = select(Message).where(Message.id > 3)
    messages = db.session.scalars(stmt).all()
    for message in messages:
        print(message)
    newest = db.session.execute(select(Message)).scalars().first()
    single = db.session.execute(stmt).scalar_one()
    return messages, newest, single


def not_a_model(conversation_id, model):
    column = db.session.scalar(select(Conversation.id))
    raw = db.session.scalar(text(\"select 1\"))
    unknown = db.session.get(model, conversation_id)
    lookup = cache.get(Conversation, conversation_id)
    rows = db.session.execute(select(Conversation)).first()
    return column, raw, unknown, lookup, rows
";

fn sqlalchemy() -> Vec<(&'static str, &'static str)> {
    vec![
        ("api/extensions.py", EXTENSIONS),
        ("api/models/__init__.py", ""),
        ("api/models/conversation.py", MODELS),
        ("api/tasks/__init__.py", ""),
        ("api/tasks/generate_conversation_summary_task.py", TASK),
    ]
}

const TASK_PATH: &str = "api/tasks/generate_conversation_summary_task.py";

#[test]
fn session_scalar_of_a_select_is_the_model() {
    check(
        &sqlalchemy(),
        TASK_PATH,
        "conversation = ",
        "conversation",
        Some("Conversation"),
    );
    check(
        &sqlalchemy(),
        TASK_PATH,
        "if not conversation",
        "conversation",
        Some("Conversation"),
    );
    check(
        &sqlalchemy(),
        TASK_PATH,
        "conversation.rename",
        "conversation",
        Some("Conversation"),
    );
}

#[test]
fn a_select_is_a_select_of_its_model() {
    check(
        &sqlalchemy(),
        TASK_PATH,
        "stmt = ",
        "stmt",
        Some("Select[Message]"),
    );
}

#[test]
fn session_get_of_a_model_class_is_the_model() {
    check(
        &sqlalchemy(),
        TASK_PATH,
        "found = ",
        "found",
        Some("Conversation"),
    );
    // Returned from an un-annotated function.
    check(
        &sqlalchemy(),
        TASK_PATH,
        "return found",
        "found",
        Some("Conversation"),
    );
}

#[test]
fn session_query_results() {
    let files = sqlalchemy();
    check(&files, TASK_PATH, "first = ", "first", Some("Conversation"));
    check(&files, TASK_PATH, "one = ", "one", Some("Conversation"));
    check(&files, TASK_PATH, "by_id = ", "by_id", Some("Conversation"));
    check(
        &files,
        TASK_PATH,
        "every = ",
        "every",
        Some("list[Conversation]"),
    );
}

#[test]
fn scalars_all_is_a_list_of_the_model_and_its_loop_variable_the_model() {
    let files = sqlalchemy();
    check(
        &files,
        TASK_PATH,
        "messages = ",
        "messages",
        Some("list[Message]"),
    );
    check(&files, TASK_PATH, "for message", "message", Some("Message"));
    check(
        &files,
        TASK_PATH,
        "print(message",
        "message",
        Some("Message"),
    );
    check(&files, TASK_PATH, "newest = ", "newest", Some("Message"));
    check(&files, TASK_PATH, "single = ", "single", Some("Message"));
}

#[test]
fn what_is_not_a_known_shape_of_a_model_stays_unknown() {
    let files = sqlalchemy();
    // A column, not the model.
    check(&files, TASK_PATH, "column = ", "column", None);
    // Not a select.
    check(&files, TASK_PATH, "raw = ", "raw", None);
    // Not a class the workspace defines.
    check(&files, TASK_PATH, "unknown = ", "unknown", None);
    // Not a session.
    check(&files, TASK_PATH, "lookup = ", "lookup", None);
    // A row, not the model.
    check(&files, TASK_PATH, "rows = ", "rows", None);
}

const DJANGO_MODELS: &str = "\
from django.db import models


class Order(models.Model):
    total = models.IntegerField()
";

const DJANGO_VIEWS: &str = "\
from shop.models import Order


def views(pk, objects):
    order = Order.objects.get(pk=pk)
    newest = Order.objects.filter(total__gt=1).order_by(\"-id\").first()
    created = Order.objects.create(total=1)
    pending = Order.objects.filter(total=0)
    every = Order.objects.all()
    for each in pending:
        each.save()
    other = objects.get(pk=pk)
    return order, newest, created, pending, every, other
";

fn django() -> Vec<(&'static str, &'static str)> {
    vec![
        ("shop/__init__.py", ""),
        ("shop/models.py", DJANGO_MODELS),
        ("shop/views.py", DJANGO_VIEWS),
    ]
}

#[test]
fn django_manager_lookups_are_the_model() {
    let files = django();
    check(&files, "shop/views.py", "order = ", "order", Some("Order"));
    check(
        &files,
        "shop/views.py",
        "newest = ",
        "newest",
        Some("Order"),
    );
    check(
        &files,
        "shop/views.py",
        "created = ",
        "created",
        Some("Order"),
    );
}

#[test]
fn django_filters_are_a_queryset_of_the_model() {
    let files = django();
    check(
        &files,
        "shop/views.py",
        "pending = ",
        "pending",
        Some("QuerySet[Order]"),
    );
    check(
        &files,
        "shop/views.py",
        "every = ",
        "every",
        Some("QuerySet[Order]"),
    );
    check(&files, "shop/views.py", "for each", "each", Some("Order"));
}

#[test]
fn django_objects_of_something_not_a_model_class_stays_unknown() {
    check(&django(), "shop/views.py", "other = ", "other", None);
}

// With stubs for the libraries: ty's answer where it has one.
const LOOSE_STUB: &str = "\
from typing import Any

def select(*entities: Any) -> Any: ...

class Session:
    def scalar(self, statement: Any) -> Any: ...
";

const TYPED_STUB: &str = "\
from typing import Generic, TypeVar

T = TypeVar(\"T\")

class Select(Generic[T]):
    def where(self, *clauses: object) -> \"Select[T]\": ...

def select(entity: type[T]) -> Select[T]: ...

class Session:
    def scalar(self, statement: Select[T]) -> T | None: ...
";

const FLASK_STUB: &str = "\
from sqlalchemy import Session

class SQLAlchemy:
    session: Session
    Model: type
";

const STUBBED_TASK: &str = "\
from sqlalchemy import select

from extensions import db
from models import Conversation


def task(conversation_id: str):
    conversation = db.session.scalar(select(Conversation).where(Conversation.id == conversation_id))
    return conversation
";

fn stubbed(sqlalchemy: &'static str) -> Vec<(&'static str, &'static str)> {
    stubbed_with(sqlalchemy, MODELS)
}

fn stubbed_with(
    sqlalchemy: &'static str,
    models: &'static str,
) -> Vec<(&'static str, &'static str)> {
    vec![
        ("sqlalchemy/__init__.pyi", sqlalchemy),
        ("flask_sqlalchemy/__init__.pyi", FLASK_STUB),
        ("extensions.py", EXTENSIONS),
        ("models.py", models),
        ("task.py", STUBBED_TASK),
    ]
}

/// A model ty can solve `type[T]` for: no base from the stubbed `db`.
const PLAIN_MODELS: &str = "\
class Conversation:
    id: int
";

#[test]
fn a_typed_stub_ty_solves_is_what_ty_says() {
    let ws = Workspace::new(&stubbed_with(TYPED_STUB, PLAIN_MODELS), true);
    assert_eq!(
        ws.type_in("task.py", "conversation = ", "conversation")
            .as_deref(),
        Some("Conversation | None")
    );
}

#[test]
fn a_stub_that_says_any_says_less_than_the_shape() {
    check(
        &stubbed(LOOSE_STUB),
        "task.py",
        "conversation = ",
        "conversation",
        Some("Conversation"),
    );
}

#[test]
fn a_typed_stub_is_what_ty_says() {
    let ws = Workspace::new(&stubbed(TYPED_STUB), true);
    assert_eq!(
        ws.type_in("task.py", "conversation = ", "conversation")
            .as_deref(),
        Some("Conversation | None")
    );
    // Without ty, the shape.
    let ws = Workspace::new(&stubbed(TYPED_STUB), false);
    assert_eq!(
        ws.type_in("task.py", "conversation = ", "conversation")
            .as_deref(),
        Some("Conversation")
    );
}

// Workspace code with no library involved.
const REPO: &str = "\
class Repo:
    def save(self, order):
        pass


def make_repo() -> Repo:
    return Repo()


def build():
    return Repo()


def build_either(flag):
    if flag:
        return Repo()
    return make_repo()
";

const SERVICE: &str = "\
from repo import Repo, build, build_either, make_repo


class Service:
    def __init__(self, repo: Repo):
        self.repo = repo

    def run(self, repos: list[Repo]):
        made = make_repo()
        built = build()
        either = build_either(True)
        alias = made
        for item in repos:
            item.save(1)
        current = self.repo
        return made, built, either, alias, current
";

fn workspace() -> Vec<(&'static str, &'static str)> {
    vec![("repo.py", REPO), ("service.py", SERVICE)]
}

#[test]
fn a_call_of_an_annotated_workspace_function_across_files_is_its_return_type() {
    check(&workspace(), "service.py", "made = ", "made", Some("Repo"));
}

#[test]
fn a_call_of_an_unannotated_workspace_function_is_what_it_returns() {
    check(
        &workspace(),
        "service.py",
        "built = ",
        "built",
        Some("Repo"),
    );
    check(
        &workspace(),
        "service.py",
        "either = ",
        "either",
        Some("Repo"),
    );
}

#[test]
fn an_assignment_from_another_variable_has_its_type() {
    check(
        &workspace(),
        "service.py",
        "alias = ",
        "alias",
        Some("Repo"),
    );
}

#[test]
fn a_loop_variable_over_an_annotated_list_is_the_element_type() {
    check(&workspace(), "service.py", "for item", "item", Some("Repo"));
    check(
        &workspace(),
        "service.py",
        "item.save",
        "item",
        Some("Repo"),
    );
}

#[test]
fn a_self_attribute_assigned_an_annotated_parameter_has_its_type() {
    check(
        &workspace(),
        "service.py",
        "current = ",
        "current",
        Some("Repo"),
    );
}

const NOT_RETURNED: &str = "\
from repo import Repo


def repos():
    yield Repo()


async def fetch():
    return Repo()


def use():
    walked = repos()
    pending = fetch()
    return walked, pending
";

#[test]
fn a_generator_or_coroutine_call_is_not_what_it_yields_or_returns() {
    let ws = Workspace::new(&[("repo.py", REPO), ("use.py", NOT_RETURNED)], false);
    assert_eq!(ws.type_in("use.py", "walked = ", "walked"), None);
    assert_eq!(ws.type_in("use.py", "pending = ", "pending"), None);
}

const MAYBE: &str = "\
from repo import Repo


def maybe(flag):
    if flag:
        return Repo()
    return


def use():
    found = maybe(True)
    return found
";

#[test]
fn a_function_that_also_returns_nothing_may_give_none() {
    let ws = Workspace::new(&[("repo.py", REPO), ("use.py", MAYBE)], false);
    assert_eq!(
        ws.type_in("use.py", "found = ", "found").as_deref(),
        Some("Repo | None")
    );
}

const LOOPED: &str = "\
def walk(node, session):
    while node:
        node = node.parent()
    for _ in range(3):
        session = session.get(node)
    return node, session
";

/// A value built from itself in a loop (`node = node.parent()`) has no
/// type to find, and asking does not go round forever.
#[test]
fn a_value_built_from_itself_in_a_loop_ends() {
    let files = [("walk.py", LOOPED)];
    check(&files, "walk.py", "node = ", "node.parent()", None);
    check(&files, "walk.py", "return", "node", None);
    check(&files, "walk.py", "session = ", "session.get(node)", None);
}

// django/forms/forms.py's `BaseForm.get_initial_for_field`, cut down.
const CALLED_ITSELF: &str = "\
def initial(value):
    if callable(value):
        value = value()
        value = value.replace(microsecond=0)
    return value
";

/// A value called and then built from its own result on a branch: the
/// call's type asks for the class its callee names, which reads the value
/// again. Overflowed the stack before (callers of any function in django).
#[test]
fn a_value_called_and_built_from_itself_ends() {
    let files = [("forms.py", CALLED_ITSELF)];
    check(&files, "forms.py", "value = ", "value()", None);
    check(
        &files,
        "forms.py",
        "value = value.",
        "value.replace(microsecond=0)",
        None,
    );
    check(&files, "forms.py", "return", "value", None);
}
