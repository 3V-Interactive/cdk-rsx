// Explicit finite logical effect embedding, not any SDK Backend implementation.
// Three complete primary identities; each index is a set with at most one key
// for each ID. Initial coherence makes that restriction inductive for this lane.
use std::cell::RefCell;
use core::marker::PhantomData;
const TABLE: usize = 0;
const PARENT: usize = 1;
const N: usize = 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq, kani::Arbitrary)]
struct Row { score: Option<u8>, parent: Option<u8>, valid: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ordered { entries: [Option<u8>; N] }
impl Ordered {
    fn insert(&mut self, key: u8, id: u8) {
        assert!(self.entries[id as usize].is_none(), "LOWER_INDEX_INSERT_FRESH_PAIR");
        self.entries[id as usize] = Some(key);
    }
    fn remove(&mut self, key: u8, id: u8) {
        assert!(self.entries[id as usize] == Some(key), "LOWER_INDEX_REMOVE_EXACT_PAIR");
        self.entries[id as usize] = None;
    }
    fn conflict(&self, key: u8, skip: Option<u8>) -> Option<u8> {
        for id in 0..N {
            if Some(id as u8) != skip && self.entries[id] == Some(key) { return Some(id as u8); }
        }
        None
    }
}
trait Projection { fn project(row: &Row) -> Result<Option<u8>>; }
struct Score;
struct Parent;
impl Projection for Score { fn project(row: &Row) -> Result<Option<u8>> { Ok(row.score) } }
impl Projection for Parent { fn project(row: &Row) -> Result<Option<u8>> { Ok(row.parent) } }
struct ScorePosition;
impl ScorePosition { const INDEX: usize = 0; }
struct ChildTable;
struct ParentTable;
struct TargetPosition<const SELF: bool>;
impl<const SELF: bool> TargetPosition<SELF> {
    const INDEX: usize = if SELF { TABLE } else { PARENT };
    const TYPE_ID: core::any::TypeId = if SELF { core::any::TypeId::of::<ChildTable>() }
        else { core::any::TypeId::of::<ParentTable>() };
}
struct Unique;
struct Foreign<const SELF: bool>;
struct ForeignTail<const SELF: bool>;
struct Pair<const SELF: bool>;
struct Nil;
type IndexState = (Ordered, (Ordered, ()));
type Delta = (Change<u8>, (Change<u8>, ()));
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct State { rows: [Option<Row>; N], indexes: IndexState }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault { None, OpenRead, OpenWrite, ParentRead, Install, Publish }
struct Handles { state: RefCell<State>, parents: [bool; N], fault: Fault }
struct Database<const WRITE: bool, const SELF: bool> { handles: Handles }
struct Scope<'a>(PhantomData<&'a ()>);
struct Context<'a> { fault: Fault, parent_reads: u8, marker: PhantomData<&'a ()> }
struct Permit;
const PERMIT: Permit = Permit;
struct Backend;
fn publication(fault: Fault) {
    assert!(fault != Fault::Publish, "LOWER_POSTCALLBACK_PUBLICATION_FATAL");
}
fn reference<'d, const WRITE: bool, const SELF: bool>(_: &Permit, db: &'d Database<WRITE, SELF>) -> &'d Handles { &db.handles }
impl Backend {
    fn read<T>(_: &Permit, handles: &Handles, _: &Scope<'_>, read: impl FnOnce(&State)->Result<T>) -> Result<T> {
        if handles.fault == Fault::OpenRead { return Err(Error::Resource); }
        read(&handles.state.borrow())
    }
    fn write<T>(_: &Permit, handles: &Handles, _: &Scope<'_>, write: impl FnOnce(&mut State)->Result<T>) -> Result<T> {
        if handles.fault == Fault::OpenWrite { return Err(Error::Resource); }
        // Borrow lifetime is real: a mistaken self-parent read under this loan
        // would fail RefCell's dynamic safety check, not silently succeed.
        let output = write(&mut handles.state.borrow_mut())?;
        publication(handles.fault);
        Ok(output)
    }
}
impl Row {
    fn candidate(input: &Row) -> &Row { input }
    fn get<T>(rows: &[Option<Row>;N], id: u8, context: &mut Context<'_>, read: impl FnOnce(Option<&Row>, &mut Context<'_>)->Result<T>) -> Result<T> {
        read(rows[id as usize].as_ref(), context)
    }
    fn put(rows: &mut [Option<Row>;N], id: u8, input: Row, context: &mut Context<'_>) {
        assert!(context.fault != Fault::Install, "LOWER_PRIMARY_INSTALL_FATAL");
        rows[id as usize] = Some(input);
    }
}
struct Child;
impl Child {
    fn exists(handles: &Handles, _: &Scope<'_>, row: RowId<u8>, context: &mut Context<'_>) -> Result<bool> {
        context.parent_reads += 1;
        if context.fault == Fault::ParentRead { return Err(Error::Resource); }
        if row.key as usize >= N { return Ok(false); }
        Ok(if row.table == TABLE { handles.state.borrow().rows[row.key as usize].is_some() }
           else { handles.parents[row.key as usize] })
    }
}
fn validate(row: &Row) -> Result<()> { if row.valid { Ok(()) } else { Err(Error::InvalidKey) } }
fn context(fault: Fault) -> Context<'static> { Context { fault, parent_reads: 0, marker: PhantomData } }
fn coherent<const SELF: bool>(state: &State, parents: [bool; N]) -> bool {
    for id in 0..N {
        let score = state.rows[id].and_then(|r| r.score);
        let parent = state.rows[id].and_then(|r| r.parent);
        if state.indexes.0.entries[id] != score || state.indexes.1.0.entries[id] != parent { return false; }
        if let Some(row) = state.rows[id] {
            if !row.valid { return false; }
            if let Some(key) = row.parent {
                if key as usize >= N { return false; }
                if SELF { if state.rows[key as usize].is_none() { return false; } }
                else if !parents[key as usize] { return false; }
            }
        }
        for other in 0..id {
            if score.is_some() && score == state.rows[other].and_then(|r|r.score) { return false; }
        }
    }
    true
}
fn initial<const SELF: bool>() -> (State, [bool; N]) {
    let rows: [Option<Row>;N] = kani::any();
    let parents: [bool;N] = kani::any();
    let mut state = State { rows, indexes: (Ordered { entries: [None;N] }, (Ordered { entries:[None;N] }, ())) };
    for id in 0..N {
        state.indexes.0.entries[id] = rows[id].and_then(|r|r.score);
        state.indexes.1.0.entries[id] = rows[id].and_then(|r|r.parent);
    }
    kani::assume(coherent::<SELF>(&state,parents));
    (state,parents)
}
