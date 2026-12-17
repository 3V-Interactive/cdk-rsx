// Fields observed by retry are selected from Takt. Immutable payload handles
// are represented by their values, so comparisons observe bytes, not identity.
use std::cell::{Ref, RefCell, RefMut};
use std::collections::VecDeque;
use std::ops::{Bound, RangeBounds};

type Result<T, E = ()> = std::result::Result<T, E>;
type Outcome<T> = Result<Result<T, Problem>>;
type Principal = u8;
type String = u64;
type SharedSlice<T> = [T; 8];
type Rc<T> = T;
type Cell<T> = T;
type Map<K, V> = std::marker::PhantomData<(K, V)>;

trait NyxusData: Copy + Eq {}
impl NyxusData for u8 {}

// SDK_ROWS
// SDK_READY

mod table {
    use super::*;
    type Vec<T> = [T; 2];
    // SDK_TABLE
    impl<D: NyxusData, E: NyxusData> NodeTable<D, E> {
        // SDK_LOOKUP
    }
}
use table::NodeTable;

mod commit {
    use super::*;
    use std::mem::swap;
    // SDK_COMMIT
}

// One execution with two live nodes. Clone shares the table across the
// engine's detached execution snapshot and the saved execution.
struct Nodes<D: NyxusData, E: NyxusData> {
    rows: RefCell<NodeTable<D, E>>,
    writes: std::cell::Cell<u8>,
}
impl<D: NyxusData, E: NyxusData> Nodes<D, E> {
    fn read(&self, _: ()) -> Result<Ref<'_, NodeTable<D, E>>> {
        Ok(self.rows.borrow())
    }
    fn write(&self, _: ()) -> Result<RefMut<'_, NodeTable<D, E>>> {
        let rows = self.rows.borrow_mut();
        self.writes.set(self.writes.get() + 1);
        Ok(rows)
    }
}

#[derive(Clone)]
struct Execution<'a, D: NyxusData, E: NyxusData> {
    id: u64,
    version: u32,
    status: SharedStatus<D, E>,
    nodes: &'a Nodes<D, E>,
}

struct Single<'a, D: NyxusData, E: NyxusData>(Execution<'a, D, E>);
impl<'a, D: NyxusData, E: NyxusData> Single<'a, D, E> {
    fn get(&self, id: &u64) -> Option<&Execution<'a, D, E>> {
        (*id == self.0.id).then_some(&self.0)
    }
}

struct State<'a, D: NyxusData, E: NyxusData> {
    executions: Single<'a, D, E>,
    ready: VecDeque<Work>,
}
struct Binding<'a, D: NyxusData, E: NyxusData>(RefCell<State<'a, D, E>>);
impl<'a, D: NyxusData, E: NyxusData> Binding<'a, D, E> {
    fn scope(&self) {}
}

#[derive(Default)]
struct Runtime {
    notifications: std::cell::Cell<u8>,
    last: std::cell::Cell<u64>,
}
impl Runtime {
    fn changed(&self, namespace: u64) {
        self.last.set(namespace);
        self.notifications.set(self.notifications.get() + 1);
    }
}

struct Engine<'a, D: NyxusData, E: NyxusData> {
    namespace: u64,
    state: Binding<'a, D, E>,
    access: (),
    runtime: Runtime,
}
impl<'a, D: NyxusData, E: NyxusData> Engine<'a, D, E> {
    fn read_state(&self) -> Result<Ref<'_, State<'a, D, E>>> {
        Ok(self.state.0.borrow())
    }
    fn write_state(&self) -> Result<RefMut<'_, State<'a, D, E>>> {
        Ok(self.state.0.borrow_mut())
    }
    fn insert_node(&self, _: &Execution<'_, D, E>, _: Node<D, E>) -> Result<()> {
        panic!("resuming an existing task must not insert a row")
    }
    // SDK_ENGINE
}

// The operation sees exactly two blocked nodes in the selected execution.
// Preserve the iterator and order and require exactly two values.
struct Vec<T>([T; 2]);
impl<T> FromIterator<T> for Vec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut items = iter.into_iter();
        let rows = [
            items.next().expect("first eligible row"),
            items.next().expect("second eligible row"),
        ];
        if items.next().is_some() {
            panic!("more than two blocked rows");
        }
        Self(rows)
    }
}
impl<T> Vec<T> {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
impl<T> IntoIterator for Vec<T> {
    type Item = T;
    type IntoIter = std::array::IntoIter<T, 2>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl<'a, T> IntoIterator for &'a Vec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
