// R(rows) is an exact descriptor and initialized node prefix. Neither
// constructor below calls Map or its codec. The serializer establishes R,
// and every admitted step must return R for the next invocation.
const HEADER: [u8; 8] = [3, 0, 1, 0, 0, 0, 0, 0];
const DESCRIPTOR: [u8; 24] = [
    0, 4, 0, 0, 0, 0, 0, 0, // offset 1024
    1, 0, 0, 0, 0, 0, 0, 0, // generation
    3, 0, 0, 0, 0, 0, 0, 0, // length
];

#[derive(Clone, Copy)]
struct Rows {
    keys: [u64; 3],
    values: [u64; 3],
}

impl Rows {
    fn arbitrary() -> Option<Self> {
        let keys: [u64; 3] = kani::any();
        (keys[0] < keys[1] && keys[1] < keys[2]).then_some(Self {
            keys,
            values: kani::any(),
        })
    }

    fn slot(&self, key: u64) -> Option<usize> {
        if key == self.keys[0] {
            Some(0)
        } else if key == self.keys[1] {
            Some(1)
        } else if key == self.keys[2] {
            Some(2)
        } else {
            None
        }
    }

    fn bytes(&self) -> [u8; 56] {
        let mut bytes = [0; 56];
        bytes[..8].copy_from_slice(&HEADER);
        for i in 0..3 {
            bytes[8 + 8 * i..16 + 8 * i].copy_from_slice(&self.keys[i].to_le_bytes());
            bytes[32 + 8 * i..40 + 8 * i].copy_from_slice(&self.values[i].to_le_bytes());
        }
        bytes
    }

    fn reopen(&self) -> Book {
        IMAGE.with_borrow_mut(|image| image.bytes = self.bytes());
        Book::decode(&DESCRIPTOR).unwrap()
    }

    fn represents(&self, map: &Book) -> bool {
        let mut descriptor = [0xa5; 24];
        map.encode(&mut descriptor);
        descriptor == DESCRIPTOR && IMAGE.with_borrow(|image| image.bytes == self.bytes())
    }

    fn total(&self) -> u128 {
        self.values[0] as u128 + self.values[1] as u128 + self.values[2] as u128
    }
}

// One synchronous scope. A full-size node read gets only the initialized
// prefix. Out-of-prefix accesses, partial words and wrong identities fail.
struct Image {
    bytes: [u8; 56],
    writes: usize,
}

thread_local! {
    static IMAGE: RefCell<Image> = const { RefCell::new(Image {
        bytes: [0xa5; 56],
        writes: 0,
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
        if block != ROOT || at != 0 || len != SPACE {
            return Err(Error::Bounds);
        }
        visitor(&self.bytes)
    }

    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        if block != ROOT {
            return Err(Error::Bounds);
        }
        match (at, bytes.len()) {
            (0, 56) => self.bytes.copy_from_slice(bytes),
            (32, 8) => self.bytes[32..40].copy_from_slice(bytes),
            (40, 8) => self.bytes[40..48].copy_from_slice(bytes),
            (48, 8) => self.bytes[48..56].copy_from_slice(bytes),
            _ => return Err(Error::Bounds),
        }
        self.writes += 1;
        Ok(())
    }
}

fn writes() -> usize {
    IMAGE.with_borrow(|image| image.writes)
}

#[kani::proof]
#[kani::unwind(6)]
fn base() {
    let Some(rows) = Rows::arbitrary() else {
        return;
    };
    let [x, y, z] = rows.keys;
    let [a, b, c] = rows.values;
    let node = Node {
        entries: vec![(x, a), (y, b), (z, c)],
        children: Vec::new(),
    };
    let map = Book {
        root: ROOT,
        len: 3,
        marker: PhantomData,
    };
    with_storage(|storage| Book::write_node(storage, ROOT, &node)).unwrap();
    assert!(writes() == 1, "one node initialization");
    kani::cover!(
        x == 0 && z == u64::MAX && a != c,
        "distinct endpoint values"
    );
    assert!(
        rows.represents(&map),
        "serializer establishes the induction representation"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn observe() {
    let Some(rows) = Rows::arbitrary() else {
        return;
    };
    let map = rows.reopen();
    let key = kani::any::<u64>();
    let observed = map.get(&key).as_deref().copied();
    let expected = rows.slot(key).map(|i| rows.values[i]);
    assert!(
        map.root == ROOT && map.len() == 3,
        "descriptor reopens the same root and count"
    );
    assert!(
        writes() == 0 && rows.represents(&map),
        "queries preserve the representation"
    );
    kani::cover!(key == rows.keys[1] && expected == Some(0), "stored zero");
    kani::cover!(key > rows.keys[0] && key < rows.keys[1], "interior gap");
    assert!(
        observed == expected,
        "fresh lookup refines logical selection"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn replace() {
    let Some(rows) = Rows::arbitrary() else {
        return;
    };
    let key = kani::any::<u64>();
    let value = kani::any::<u64>();
    let allow = kani::any::<bool>();
    let mut map = rows.reopen();
    // Outer None denotes refusal. Some(None) denotes an admitted miss.
    let reply = allow.then(|| edit(&mut map, key, value));
    let mut next = rows;
    let old = rows.slot(key).map(|i| {
        if allow {
            next.values[i] = value;
        }
        rows.values[i]
    });
    assert!(reply == allow.then_some(old), "exact old value or refusal");
    assert!(
        writes() == usize::from(allow && old.is_some()),
        "one write only on an admitted hit"
    );
    kani::cover!(
        allow && key == rows.keys[1] && old != Some(0) && value == 0,
        "edit to zero"
    );
    kani::cover!(allow && old.is_none(), "admitted miss");
    kani::cover!(!allow && old.is_some(), "refused hit");
    assert!(
        next.represents(&map),
        "edit preserves the next induction representation"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn transfer() {
    let Some(rows) = Rows::arbitrary() else {
        return;
    };
    let src = usize::from(kani::any::<u8>()) % 3;
    let dst = usize::from(kani::any::<u8>()) % 3;
    if src == dst {
        return;
    }
    let amount = kani::any::<u64>();
    let mut map = rows.reopen();
    let ok = partial(&mut map, rows.keys[src], rows.keys[dst], amount);
    let mut next = rows;
    let credit = rows.values[dst] as u128 + amount as u128;
    let accepted = amount > 0 && amount < rows.values[src] && credit <= u64::MAX as u128;
    if accepted {
        next.values[src] -= amount;
        next.values[dst] = credit as u64;
    }
    assert!(ok == accepted, "exact transfer admission");
    assert!(
        writes() == if accepted { 2 } else { 0 },
        "both transfer writes or none"
    );
    assert!(
        next.total() == rows.total(),
        "the mathematical sum is invariant"
    );
    kani::cover!(ok && src == 0 && dst == 2, "transfer across a bystander");
    kani::cover!(
        ok && src == 2 && dst == 0 && credit == u64::MAX as u128,
        "reverse to maximum"
    );
    kani::cover!(
        !ok && amount == rows.values[src] && amount != 0,
        "depletion refused"
    );
    kani::cover!(
        !ok && amount < rows.values[src] && credit > u64::MAX as u128,
        "overflow refused"
    );
    assert!(
        next.represents(&map),
        "transfer preserves the next induction representation"
    );
}
