//! A value built through a chain of reassignments on branches (`qs =
//! qs.filter(…)`, `if …: qs = qs.only(…)`), then read through an ORM
//! result's members (django's `refresh_from_db`): each call's result and
//! each value's type is worked out once per set of values in progress
//! that the answer depends on ([`language_flow::walk::memo`]), not once per
//! way of reaching it. Before, references of `State.db` here took ~15 s (release) and
//! django's own took ~28 s.

use language_core::{ByteRange, SemanticProvider};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const MODELS: &str = "class State:
    db = None


class Manager:
    pass


class Model:
    objects = Manager()

    def __init__(self):
        self._state = State()

    def refresh(self, using=None, fields=None, qs=None):
        if qs is None:
            qs = Model.objects.db_manager(using)
        elif using is not None:
            qs = qs.using(using)
        qs = qs.filter(pk=1)
        if fields:
            qs = qs.only(0)
        elif using:
            qs = qs.defer(0)
        qs = qs.filter(n=0)
        inst = qs.get()
        self._state.db = inst._state.db
        return inst._state.db
";

/// The references of `State.db`, as (line, column), and how long they took.
fn references(types: bool) -> (Vec<(usize, usize)>, Duration) {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    fs::write(root.join("models.py"), MODELS).unwrap();
    let provider = RuffSemanticProvider::workspace_scope(root.clone()).with_types(types);
    let start = MODELS.find("db = None").unwrap() as u32;
    let began = Instant::now();
    let found = provider
        .find_references(&root.join("models.py"), ByteRange::new(start, start + 2))
        .unwrap();
    let took = began.elapsed();
    let mut at: Vec<(usize, usize)> = found
        .files
        .iter()
        .flat_map(|file| {
            file.locations.iter().map(|location| {
                let start = location.range.start as usize;
                let line = MODELS[..start].matches('\n').count() + 1;
                let column = start - MODELS[..start].rfind('\n').map_or(0, |n| n + 1);
                (line, column)
            })
        })
        .collect();
    at.sort();
    at.dedup();
    (at, took)
}

#[test]
fn a_member_read_through_a_chain_of_reassignments_on_branches_is_found_quickly() {
    let store = MODELS
        .lines()
        .position(|l| l.contains("self._state.db ="))
        .unwrap()
        + 1;
    for types in [false, true] {
        let (found, took) = references(types);
        // The declaration and the store through `self` (the chain's end
        // has no one class: `qs` may be any of its bindings).
        assert_eq!(found, vec![(2, 4), (store, 20)], "types {types}");
        // CODEMOD_WALK_MEMO=check works every answer out afresh too.
        if language_flow::walk::mode() != language_flow::walk::Mode::Check {
            assert!(took < Duration::from_secs(10), "types {types}: {took:?}");
        }
    }
}
