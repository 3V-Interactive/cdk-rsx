// Live two-key leaf. Expose precisely its initialized prefix, including
// the two values that the production guard can write below.
struct Image {
    root: [u8; 40],
    writes: usize,
}

thread_local! {
    static IMAGE: RefCell<Image> = const { RefCell::new(Image {
        root: [0; 40],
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
        if at != 0 || len != SPACE {
            return Err(Error::Bounds);
        }
        match block {
            ROOT => visitor(&self.root),
            _ => Err(Error::Bounds),
        }
    }

    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        // The only legal writes to this supplied leaf are the two
        // eight-byte value slots. Any other address trips must().
        match (block, at) {
            (ROOT, 24) => self.root[24..32].copy_from_slice(bytes),
            (ROOT, 32) => self.root[32..40].copy_from_slice(bytes),
            _ => return Err(Error::Bounds),
        }
        Ok(())
    }
}

fn leaf(x: u64, y: u64, a: u64, b: u64) -> Book {
    IMAGE.with_borrow_mut(|image| {
        let bytes = &mut image.root;
        bytes[0] = 2;
        bytes[2] = 1;
        bytes[8..16].copy_from_slice(&x.to_le_bytes());
        bytes[16..24].copy_from_slice(&y.to_le_bytes());
        bytes[24..32].copy_from_slice(&a.to_le_bytes());
        bytes[32..40].copy_from_slice(&b.to_le_bytes());
    });
    Book {
        root: ROOT,
        len: 2,
        marker: PhantomData,
    }
}

#[kani::proof]
#[kani::unwind(3)]
fn leaf_update() {
    // All strictly ordered two-key leaves. The same key may be edited to zero.
    let x = kani::any::<u64>();
    let y = kani::any::<u64>();
    if x >= y {
        return;
    }
    let a = kani::any::<u64>();
    let b = kani::any::<u64>();
    let key = kani::any::<u64>();
    let other = kani::any::<u64>();
    let value = kani::any::<u64>();
    let mut map = leaf(x, y, a, b);
    let slot = |k| {
        if x == k {
            Some(a)
        } else if y == k {
            Some(b)
        } else {
            None
        }
    };
    let old = edit(&mut map, key, value);
    assert!(
        IMAGE.with_borrow(|i| i.writes) == usize::from(slot(key).is_some()),
        "one leaf write on hit and none on miss"
    );
    assert!(old == slot(key), "arbitrary leaf values and exact old slot");
    let mut descriptor = [0; 24];
    map.encode(&mut descriptor);
    let reopened = Book::decode(&descriptor).unwrap();
    let expected = if other == key {
        slot(key).map(|_| value)
    } else {
        slot(other)
    };
    assert!(
        reopened.get(&other).as_deref().copied() == expected,
        "arbitrary leaf readback after point edit"
    );
    assert!(
        reopened.root == ROOT && reopened.len() == 2,
        "arbitrary leaf descriptor"
    );
    kani::cover!(
        key == x && x == 0 && y == u64::MAX && other == y,
        "other endpoint preserved"
    );
    kani::cover!(
        key == y && other == y && value == 0 && b > 0,
        "write back a zero"
    );
    kani::cover!(x < key && key < y && other == key, "middle gap stays empty");
}

// Existing accounts only. Full spending that needs row deletion is excluded.
fn partial(map: &mut Book, src: u64, dst: u64, amount: u64) -> bool {
    let source = *map.get(&src).unwrap();
    let target = *map.get(&dst).unwrap();
    let Some(credit) = target.checked_add(amount) else {
        return false;
    };
    if amount == 0 || amount >= source {
        return false;
    }
    edit(map, src, source - amount).unwrap();
    edit(map, dst, credit).unwrap();
    true
}

#[kani::proof]
#[kani::unwind(3)]
fn partial_transfer() {
    let x = kani::any::<u64>();
    let y = kani::any::<u64>();
    let a = kani::any::<u64>();
    let b = kani::any::<u64>();
    if x == y || a == 0 || b == 0 {
        return;
    }
    let amount = kani::any::<u64>();
    let other = kani::any::<u64>();
    let mut map = if x < y {
        leaf(x, y, a, b)
    } else {
        leaf(y, x, b, a)
    };
    let ok = partial(&mut map, x, y, amount);
    let admitted = amount > 0 && amount < a && amount <= u64::MAX - b;
    assert!(
        ok == admitted,
        "exact admission for partial debit to a funded row"
    );
    assert!(
        IMAGE.with_borrow(|i| i.writes) == if admitted { 2 } else { 0 },
        "two writes or none"
    );
    let mut descriptor = [0; 24];
    map.encode(&mut descriptor);
    let reopened = Book::decode(&descriptor).unwrap();
    let next = if other == x {
        Some(if admitted { a - amount } else { a })
    } else if other == y {
        Some(if admitted { b + amount } else { b })
    } else {
        None
    };
    // Establish the two successful admissions before testing readback.
    // The address-alias control must still reach them both.
    kani::cover!(
        ok && x > y && other == x && a - amount == 1,
        "debit leaves one unit"
    );
    kani::cover!(
        ok && x < y && other == y && b + amount == u64::MAX,
        "maximum credit without overflow"
    );
    kani::cover!(!ok && amount == a, "depletion refused");
    kani::cover!(
        !ok && amount < a && amount > u64::MAX - b,
        "overflow refused despite funds"
    );
    assert!(
        reopened.root == ROOT
            && reopened.len() == 2
            && reopened.get(&other).as_deref().copied() == next,
        "partial transfer fresh descriptor and point lookup"
    );
}
