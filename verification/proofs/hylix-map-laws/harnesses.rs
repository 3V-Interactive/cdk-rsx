// The shape immediately after splitting a 32-row node. The same constructor
// makes a full leaf for the single-node search proof. Independent of SDK offsets.
const fn node<const N: usize>(first: usize, count: usize, leaf: bool) -> [u8; N] {
    let mut bytes = [0; N];
    bytes[0] = count as u8;
    bytes[2] = leaf as u8;
    let mut i = 0;
    while i < count {
        bytes[8 + 8 * i] = (2 * (first + i) + 1) as u8;
        bytes[8 + 8 * (count + i)] = (100 + first + i) as u8;
        i += 1;
    }
    if !leaf {
        // Root with one key and the two full (offset, generation) identities.
        bytes[25] = 12;
        bytes[32] = 2;
        bytes[41] = 20;
        bytes[48] = 3;
    }
    bytes
}

// Observe one write at the interface. Any provider read following a write
// fails this proof. A successful search requires at most two node visits.
struct Image {
    budget: core::cell::Cell<u8>,
    writes: usize,
    last: Option<(Block, u64, u64)>,
}

thread_local! {
    static IMAGE: RefCell<Image> = const { RefCell::new(Image {
        budget: core::cell::Cell::new(2),
        writes: 0,
        last: None,
    }) };
}

impl Storage for Image {
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visitor: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        if self.writes != 0 || at != 0 || len != SPACE {
            return Err(Error::Bounds);
        }
        self.budget
            .set(self.budget.get().checked_sub(1).ok_or(Error::Bounds)?);
        // Only initialized prefixes are available to the visitor.
        const HEAD: [u8; 56] = node(16, 1, false);
        const LOW: [u8; 264] = node(0, 16, true);
        const HIGH: [u8; 248] = node(17, 15, true);
        match block {
            ROOT => visitor(&HEAD),
            LEFT => visitor(&LOW),
            RIGHT => visitor(&HIGH),
            _ => Err(Error::Bounds),
        }
    }

    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        self.last = Some((
            block,
            at,
            u64::from_le_bytes(bytes.try_into().map_err(|_| Error::Bounds)?),
        ));
        Ok(())
    }
}

fn book() -> Book {
    Map {
        root: ROOT,
        len: 32,
        marker: PhantomData,
    }
}

fn before(key: u64) -> Option<u64> {
    (key < 64 && key % 2 == 1).then_some(100 + key / 2)
}

fn write_at(key: u64, value: u64) -> Option<(Block, u64, u64)> {
    before(key)?;
    let index = key / 2;
    let (block, at) = match index {
        0..=15 => (LEFT, 136 + index * 8),
        16 => (ROOT, 16),
        _ => (RIGHT, 128 + (index - 17) * 8),
    };
    Some((block, at, value))
}

#[kani::proof]
#[kani::unwind(6)]
fn all_ranks() {
    // All 1,024 ordered hit/gap classes across 0..=31 live keys.
    const KEYS: [u8; SPACE] = node(0, 31, true);
    let count = usize::from(kani::any::<u8>() & 31);
    let query = kani::any::<u64>();
    let rank = (query / 2).min(count as u64) as usize;
    let hit = query % 2 == 1 && rank < count;
    let comparisons = core::cell::Cell::new(0);
    let answer = Book::search_in(&KEYS, count, &|k| {
        if *k >= 2 * count as u64 {
            panic!("read past search prefix");
        }
        comparisons.set(comparisons.get() + 1);
        k.cmp(&query)
    })
    .unwrap();
    assert!(
        Book::CAPACITY == 31 && Book::NODE_SIZE == SPACE,
        "u64 packed geometry"
    );
    assert!(
        answer == if hit { Ok(rank) } else { Err(rank) },
        "exact hit or lower bound"
    );
    assert!(comparisons.get() <= 5, "at most five key comparisons");
    kani::cover!(count == 0 && answer == Err(0), "empty node");
    kani::cover!(count == 31 && answer == Ok(30), "full node final key");
    kani::cover!(
        count == 31 && answer == Err(31) && query == u64::MAX,
        "unsigned upper miss"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn point_edit() {
    let key = kani::any::<u64>();
    let other = kani::any::<u64>();
    let value = kani::any::<u64>();
    let mut map = book();
    let old = edit(&mut map, key, value);
    let (writes, last) = IMAGE.with_borrow(|i| (i.writes, i.last));
    assert!(old == before(key), "edit returns the exact old slot");
    assert!(
        writes == usize::from(old.is_some()) && last == write_at(key, value),
        "only the selected value bytes are written"
    );
    let mut descriptor = [0; 24];
    map.encode(&mut descriptor);
    let reopened = Book::decode(&descriptor).unwrap();
    assert!(
        reopened.root == ROOT && reopened.len() == 32,
        "unchanged root and cardinality"
    );
    if key != other
        && let Some((b1, at, _)) = last
        && let Some((b2, j, _)) = write_at(other, 0)
    {
        assert!(
            b1 != b2 || at + 8 <= j || j + 8 <= at,
            "write disjoint from arbitrary bystander value"
        );
    }
    kani::cover!(
        key == 33 && old == Some(116) && value == 0,
        "edit promoted root key to zero"
    );
    kani::cover!(
        key == 31 && value == u64::MAX && other == 29,
        "edit left leaf beside a live row"
    );
    kani::cover!(
        key == 63 && value == 0 && other == 33,
        "edit rightmost row beside root"
    );
    kani::cover!(
        key == 32 && old.is_none() && writes == 0,
        "left of separator miss"
    );
    kani::cover!(
        key == 34 && old.is_none() && writes == 0,
        "right of separator miss"
    );
}
#[kani::proof]
#[kani::unwind(6)]
fn value_plane() {
    let count = usize::from(kani::any::<u8>() & 31);
    let at = usize::from(kani::any::<u8>());
    let other = usize::from(kani::any::<u8>());
    if at >= count {
        return;
    }
    let old = kani::any::<u64>();
    let value = kani::any::<u64>();
    let mut edit = Edit::new(old, LEFT, Book::value_offset(count, at) as u64);
    assert!(*edit == old, "arbitrary old u64 in edit");
    *edit = value;
    drop(edit);
    let (writes, last) = IMAGE.with_borrow(|i| (i.writes, i.last));
    let (block, offset, actual) = last.unwrap();
    let position = offset as usize;
    assert!(
        writes == 1 && block == LEFT && actual == value,
        "exact eight-byte write"
    );
    assert!(
        position == 8 * (count + at + 1) && position + 8 <= Book::children_at(count),
        "selected value plane span"
    );
    assert!(
        position >= 8 * (count + 1) && position + 8 <= 8 + 16 * count,
        "header keys and children outside write"
    );
    let other_at = 8 * (1 + count + other);
    assert!(
        other == at || position + 8 <= other_at || other_at + 8 <= position,
        "other value spans disjoint"
    );
    kani::cover!(
        count == 31 && at == 30 && other == 0 && value == u64::MAX,
        "last value of full node"
    );
}

// Identical harnesses over unmodified source and over one mutation each.
#[kani::proof]
#[kani::unwind(6)]
fn right_child() {
    let old = edit(&mut book(), 63, 7);
    assert!(old == Some(131), "right child contains the last key");
}

#[kani::proof]
#[kani::unwind(6)]
fn root_offset() {
    edit(&mut book(), 33, 7);
    assert!(
        IMAGE.with_borrow(|i| i.last) == Some((ROOT, 16, 7)),
        "root edit addresses its value"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn no_extra_write() {
    edit(&mut book(), 29, 7);
    assert!(
        IMAGE.with_borrow(|i| i.writes) == 1,
        "a leaf edit writes only once"
    );
}
