// Lawful, fault-free finite effects. The three IDs are the entire primary domain.
// Scalar projection, index shape and Row declarations come from the scalar lane.
impl Ordered {
    fn insert(&mut self, key: u8, id: u8) {
        self.entries[id as usize] = Some(key);
    }
    fn remove(&mut self, _: u8, id: u8) {
        self.entries[id as usize] = None;
    }
    fn conflict(&self, key: u8, skip: Option<u8>) -> Option<u8> {
        let hit = |i: u8| (self.entries[i as usize] == Some(key) && skip != Some(i)).then_some(i);
        hit(0).or(hit(1)).or(hit(2))
    }
}

// Bounded scratch effects for the two local sets and unique owner map.
// At most two calls can add distinct keys. No assumption on their u8 values.
#[derive(Default)]
struct Scratch([Option<(u8, u8)>; 2]);
impl Scratch {
    fn insert(&mut self, key: u8, id: u8) -> Option<u8> {
        let i = usize::from(self.0[0].is_some_and(|(k, _)| k != key));
        if self.0[i].is_some_and(|(k, _)| k != key) {
            panic!("scratch capacity exceeded");
        }
        self.0[i].replace((key, id)).map(|(_, owner)| owner)
    }
}
#[derive(Default)]
struct Ids(Scratch);
impl Ids {
    fn insert(&mut self, id: u8) -> bool {
        self.0.insert(id, id).is_none()
    }
    fn contains(&self, id: &u8) -> bool {
        let key = Some((*id, *id));
        self.0.0[0] == key || self.0.0[1] == key
    }
}

// Native edit_with runs over this exclusive primary slot. No actual B-tree,
// allocator or resource-owning payload is assumed to have been checked.
struct Occupied<'a>(&'a mut Option<Row>);
struct Vacant<'a>(&'a mut Option<Row>);
enum Entry<'a> {
    Occupied(Occupied<'a>),
    Vacant(Vacant<'a>),
}
impl Occupied<'_> {
    fn get(&self) -> &Row {
        self.0.as_ref().unwrap()
    }
    fn insert(&mut self, row: Row) -> Row {
        self.0.replace(row).unwrap()
    }
}
impl<'a> Vacant<'a> {
    fn insert(self, row: Row) -> &'a mut Row {
        self.0.insert(row)
    }
}
trait Primary {
    fn entry(&mut self, key: u8) -> Entry<'_>;
}
impl Primary for [Option<Row>; N] {
    fn entry(&mut self, key: u8) -> Entry<'_> {
        let slot = &mut self[key as usize];
        if slot.is_some() {
            Entry::Occupied(Occupied(slot))
        } else {
            Entry::Vacant(Vacant(slot))
        }
    }
}

struct Context;
struct Scope;
struct Permit;
const PERMIT: Permit = Permit;
struct Handles {
    state: RefCell<State>,
    parents: [bool; N],
}
struct Database<const WRITE: bool, const SELF: bool> {
    handles: Handles,
}
struct View<'a> {
    state: &'a State,
    context: Context,
}
impl View<'_> {
    fn contains_key(&self, id: u8) -> Result<bool> {
        Ok(self.state.rows[id as usize].is_some())
    }
}
impl<const WRITE: bool, const SELF: bool> Database<WRITE, SELF> {
    fn read(&self, _: &Scope, f: impl FnOnce(&mut View<'_>) -> Result<()>) -> Result<()> {
        f(&mut View {
            state: &self.handles.state.borrow(),
            context: Context,
        })
    }
}
fn reference<'a, const WRITE: bool, const SELF: bool>(
    _: &Permit,
    db: &'a Database<WRITE, SELF>,
) -> &'a Handles {
    &db.handles
}

struct Backend;
impl Backend {
    fn read<T>(
        _: &Permit,
        handles: &Handles,
        _: &Scope,
        f: impl FnOnce(&State) -> Result<T>,
    ) -> Result<T> {
        f(&handles.state.borrow())
    }
    fn write<T>(
        _: &Permit,
        handles: &Handles,
        _: &Scope,
        f: impl FnOnce(&mut State) -> Result<T>,
    ) -> Result<T> {
        f(&mut handles.state.borrow_mut())
    }
}
impl Row {
    fn candidate(row: &Row) -> &Row {
        row
    }
    fn get<T>(
        rows: &[Option<Row>; N],
        id: u8,
        ctx: &mut Context,
        f: impl FnOnce(Option<&Row>, &mut Context) -> Result<T>,
    ) -> Result<T> {
        f(rows[id as usize].as_ref(), ctx)
    }
    fn put(rows: &mut [Option<Row>; N], id: u8, input: Row, _: &mut Context) {
        rows[id as usize] = Some(input);
    }
}
fn validate(row: &Row) -> Result<()> {
    if row.valid {
        Ok(())
    } else {
        Err(Error::InvalidKey)
    }
}
struct Child;
impl Child {
    fn exists(handles: &Handles, _: &Scope, row: RowId<u8>, _: &mut Context) -> Result<bool> {
        let id = row.key as usize;
        Ok(id < N
            && if row.table == TABLE {
                handles.state.borrow().rows[id].is_some()
            } else {
                handles.parents[id]
            })
    }
}
