//! Fixed compiled v1/v2/v3 owner-local synchronous migrations, never a runtime
//! schema interpreter. Header selects Arena cache. Commands are five bytes:
//! [op, group, key, value, extra]; (op&127) modulo10 = add/replace branch, add/replace
//! leaf, edit leaf, remove leaf, add/replace unchanged module, edit branch,
//! migrate to next version, reopen/admission checks, loan checks, remove branch.
//! Group/key operands are modulo8. At most4 branches/16 leaves remain live.
//! Bit7 returns a business Err after ordinary commands, never from converters.
//! Converters add/remove fields and an attachment, adopt unchanged maps, move
//! nested byte owners, and filter owning children by frozen key rules. They
//! read only their source owner. No terminal consumed failure is injected.
use super::store_support::{Bytes, Ledger, index, pattern, quiescent, store};
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_hylix::{Block, Codec, HylixValue};
use cdk_rsx_store::{
    Access, ChildMap, ChildSlot, Error, Identity, MemoryKey, ModuleChildren, ModuleMemory,
    ModuleRef, Result, Scope, Store, Upgrade, hylix,
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};

#[derive(Codec, HylixValue)]
struct Row1 {
    value: u64,
    bytes: Bytes,
    removed: Bytes,
}
#[derive(Codec, HylixValue)]
struct Row2 {
    value: u64,
    bonus: u64,
    bytes: Bytes,
}
#[derive(Codec, HylixValue)]
struct Row3 {
    value: u64,
    bytes: Bytes,
    flag: u8,
}
trait Payload: HylixValue {
    fn value(&self) -> u64;
    fn set(&mut self, value: u64);
    fn extra(&self) -> u64;
    fn bytes(&self) -> &Bytes;
    fn removed(&self) -> Option<&Bytes> {
        None
    }
    fn new(value: u64, bytes: Bytes) -> Result<Self>;
}
impl Payload for Row1 {
    fn value(&self) -> u64 {
        self.value
    }
    fn set(&mut self, value: u64) {
        self.value = value;
    }
    fn extra(&self) -> u64 {
        0
    }
    fn bytes(&self) -> &Bytes {
        &self.bytes
    }
    fn removed(&self) -> Option<&Bytes> {
        Some(&self.removed)
    }
    fn new(value: u64, bytes: Bytes) -> Result<Self> {
        Ok(Self {
            value,
            bytes,
            removed: Bytes::new(&[0xab, value as u8])?,
        })
    }
}
impl Payload for Row2 {
    fn value(&self) -> u64 {
        self.value
    }
    fn set(&mut self, value: u64) {
        self.value = value;
    }
    fn extra(&self) -> u64 {
        self.bonus
    }
    fn bytes(&self) -> &Bytes {
        &self.bytes
    }
    fn new(value: u64, bytes: Bytes) -> Result<Self> {
        Ok(Self {
            value,
            bonus: value.wrapping_add(9),
            bytes,
        })
    }
}
impl Payload for Row3 {
    fn value(&self) -> u64 {
        self.value
    }
    fn set(&mut self, value: u64) {
        self.value = value;
    }
    fn extra(&self) -> u64 {
        self.flag as u64
    }
    fn bytes(&self) -> &Bytes {
        &self.bytes
    }
    fn new(value: u64, bytes: Bytes) -> Result<Self> {
        Ok(Self {
            value,
            bytes,
            flag: value as u8,
        })
    }
}
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = u64, key = STABLE)]
struct Stable;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = Row1, hylix, key = LEAF1, sources = [include_str!("store_support.rs")])]
struct Leaf1;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = Row2, hylix, key = LEAF2, sources = [include_str!("store_support.rs")])]
struct Leaf2;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = Row3, hylix, key = LEAF3, sources = [include_str!("store_support.rs")])]
struct Leaf3;
struct BranchChildren<L: ModuleMemory> {
    rows: ChildMap<u8, L>,
    trash: ChildSlot<Stable>,
}
impl<L: ModuleMemory> Default for BranchChildren<L> {
    fn default() -> Self {
        Self {
            rows: ChildMap::default(),
            trash: ChildSlot::default(),
        }
    }
}
// SAFETY: this closed generic group delegates both actual owning fields and
// exposes no mutable owning projection; it is the generic form of module_children!.
unsafe impl<L: ModuleMemory> ModuleChildren for BranchChildren<L> {
    unsafe fn bind_owner(&self, owner: Identity) -> Result<()> {
        unsafe {
            self.rows.bind_owner(owner)?;
            self.trash.bind_owner(owner)
        }
    }
}
unsafe impl<L: ModuleMemory> cdk_rsx_store::__private::CatalogGroup for BranchChildren<L> {}
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = u64, children = BranchChildren<Leaf1>, key = BRANCH1)]
struct Branch1;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = u64, children = BranchChildren<Leaf2>, key = BRANCH2)]
struct Branch2;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = u64, children = BranchChildren<Leaf3>, key = BRANCH3)]
struct Branch3;
cdk_rsx_store::module_children! { struct Children1 { groups: ChildMap<u8, Branch1>, keep: ChildMap<u8, Stable> } }
cdk_rsx_store::module_children! { struct Children2 { groups: ChildMap<u8, Branch2>, keep: ChildMap<u8, Stable>, added: ChildSlot<Stable> } }
cdk_rsx_store::module_children! { struct Children3 { groups: ChildMap<u8, Branch3>, keep: ChildMap<u8, Stable> } }
trait Group<B: ModuleMemory>: ModuleChildren {
    fn groups(&self) -> &ChildMap<u8, B>;
    fn keep(&self) -> &ChildMap<u8, Stable>;
    fn added(&self) -> Option<&ChildSlot<Stable>> {
        None
    }
}
impl Group<Branch1> for Children1 {
    fn groups(&self) -> &ChildMap<u8, Branch1> {
        &self.groups
    }
    fn keep(&self) -> &ChildMap<u8, Stable> {
        &self.keep
    }
}
impl Group<Branch2> for Children2 {
    fn groups(&self) -> &ChildMap<u8, Branch2> {
        &self.groups
    }
    fn keep(&self) -> &ChildMap<u8, Stable> {
        &self.keep
    }
    fn added(&self) -> Option<&ChildSlot<Stable>> {
        Some(&self.added)
    }
}
impl Group<Branch3> for Children3 {
    fn groups(&self) -> &ChildMap<u8, Branch3> {
        &self.groups
    }
    fn keep(&self) -> &ChildMap<u8, Stable> {
        &self.keep
    }
}
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = u64, children = Children1, key = ROOT1)]
struct Root1;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = (u64, u64), children = Children2, key = ROOT2)]
struct Root2;
#[cdk_rsx_store::memory(owner = crate::targets::store_migration, data = (u64, u8), children = Children3, key = ROOT3)]
struct Root3;

enum Stale {
    L1(ModuleRef<Leaf1>),
    L2(ModuleRef<Leaf2>),
    L3(ModuleRef<Leaf3>),
    B1(ModuleRef<Branch1>),
    B2(ModuleRef<Branch2>),
    B3(ModuleRef<Branch3>),
    R1(ModuleRef<Root1>),
    R2(ModuleRef<Root2>),
    S(ModuleRef<Stable>),
}
impl Stale {
    fn check(&self, s: &impl Access) {
        macro_rules! stale {
            ($r:expr, $key:expr) => {
                assert!(matches!($r.read(s, $key), Err(Error::Stale)))
            };
        }
        match self {
            Self::L1(r) => stale!(r, &LEAF1),
            Self::L2(r) => stale!(r, &LEAF2),
            Self::L3(r) => stale!(r, &LEAF3),
            Self::B1(r) => stale!(r, &BRANCH1),
            Self::B2(r) => stale!(r, &BRANCH2),
            Self::B3(r) => stale!(r, &BRANCH3),
            Self::R1(r) => stale!(r, &ROOT1),
            Self::R2(r) => stale!(r, &ROOT2),
            Self::S(r) => stale!(r, &STABLE),
        }
    }
}
trait Version {
    type Root: ModuleMemory<Children = Self::Children>;
    type Children: Group<Self::Branch>;
    type Branch: ModuleMemory<Data = u64, Children = BranchChildren<Self::Leaf>>;
    type Leaf: hylix::ModuleMemory<HylixData = Self::Row>;
    type Row: Payload;
    fn root() -> &'static MemoryKey<Self::Root>;
    fn branch() -> &'static MemoryKey<Self::Branch>;
    fn leaf() -> &'static MemoryKey<Self::Leaf>;
    fn summary(value: &<Self::Root as ModuleMemory>::Data) -> (u64, u64);
    fn stale_leaf(reference: ModuleRef<Self::Leaf>) -> Stale;
    fn stale_branch(reference: ModuleRef<Self::Branch>) -> Stale;
}
struct V1;
struct V2;
struct V3;
macro_rules! version {
    ($v:ty,$root:ty,$kids:ty,$branch:ty,$leaf:ty,$row:ty,$rk:ident,$bk:ident,$lk:ident,$summary:expr,$sl:ident,$sb:ident) => {
        impl Version for $v {
            type Root = $root;
            type Children = $kids;
            type Branch = $branch;
            type Leaf = $leaf;
            type Row = $row;
            fn root() -> &'static MemoryKey<Self::Root> {
                &$rk
            }
            fn branch() -> &'static MemoryKey<Self::Branch> {
                &$bk
            }
            fn leaf() -> &'static MemoryKey<Self::Leaf> {
                &$lk
            }
            fn summary(value: &<Self::Root as ModuleMemory>::Data) -> (u64, u64) {
                ($summary)(value)
            }
            fn stale_leaf(r: ModuleRef<Self::Leaf>) -> Stale {
                Stale::$sl(r)
            }
            fn stale_branch(r: ModuleRef<Self::Branch>) -> Stale {
                Stale::$sb(r)
            }
        }
    };
}
version!(
    V1,
    Root1,
    Children1,
    Branch1,
    Leaf1,
    Row1,
    ROOT1,
    BRANCH1,
    LEAF1,
    |v: &u64| (*v, 0),
    L1,
    B1
);
version!(
    V2,
    Root2,
    Children2,
    Branch2,
    Leaf2,
    Row2,
    ROOT2,
    BRANCH2,
    LEAF2,
    |v: &(u64, u64)| *v,
    L2,
    B2
);
version!(
    V3,
    Root3,
    Children3,
    Branch3,
    Leaf3,
    Row3,
    ROOT3,
    BRANCH3,
    LEAF3,
    |v: &(u64, u8)| (v.0, v.1 as u64),
    L3,
    B3
);
struct RowModel {
    identity: Identity,
    value: u64,
    extra: u64,
    bytes: Vec<u8>,
    owner: Block,
    removed: Option<(Block, Vec<u8>)>,
}
struct BranchModel {
    identity: Identity,
    value: u64,
    rows: BTreeMap<u8, RowModel>,
    trash: Option<(Identity, u64)>,
}
struct Model {
    identity: Identity,
    root: (u64, u64),
    groups: BTreeMap<u8, BranchModel>,
    keep: BTreeMap<u8, (Identity, u64)>,
    added: Option<(Identity, u64)>,
    stale: Vec<Stale>,
}
impl Model {
    fn payloads(&self) -> Vec<(Block, u64)> {
        self.groups
            .values()
            .flat_map(|group| group.rows.values())
            .flat_map(|row| {
                std::iter::once((row.owner, row.bytes.len() as u64)).chain(
                    row.removed
                        .as_ref()
                        .map(|(block, bytes)| (*block, bytes.len() as u64)),
                )
            })
            .collect()
    }
    fn records(&self, ledger: &Ledger) -> Vec<Block> {
        let payloads = self.payloads();
        ledger
            .live
            .iter()
            .filter(|(block, _)| !payloads.iter().any(|entry| entry.0 == *block))
            .map(|entry| entry.0)
            .collect()
    }
    fn total_rows(&self) -> usize {
        self.groups.values().map(|group| group.rows.len()).sum()
    }
}
fn check<V: Version>(store: &Store, model: &Model, ledger: &RefCell<Ledger>) {
    ledger.borrow().closed();
    let writes = ledger.borrow().total_writes();
    let actor = store.open(V::root()).unwrap();
    assert_eq!(actor.root().identity(), model.identity);
    assert_eq!(store.root_contract().unwrap(), V::Root::CONTRACT);
    actor
        .read(|s, root| {
            assert_eq!(V::summary(&*root.read(s, V::root())?), model.root);
            let kids = root.children(s, V::root())?;
            assert_eq!(
                kids.groups().keys()?,
                model.groups.keys().copied().collect::<Vec<_>>()
            );
            assert_eq!(
                kids.keep().keys()?,
                model.keep.keys().copied().collect::<Vec<_>>()
            );
            for (key, (id, value)) in &model.keep {
                let r = kids.keep().reference(s, key)?.unwrap();
                assert_eq!(r.identity(), *id);
                assert_eq!(*r.read(s, &STABLE)?, *value);
            }
            assert_eq!(
                kids.added()
                    .map(|slot| slot.reference(s).unwrap().map(|r| r.identity()))
                    .flatten(),
                model.added.map(|v| v.0)
            );
            if let Some((_, value)) = model.added {
                assert_eq!(
                    *kids
                        .added()
                        .unwrap()
                        .reference(s)?
                        .unwrap()
                        .read(s, &STABLE)?,
                    value
                );
            }
            for (key, group) in &model.groups {
                let branch = kids.groups().reference(s, key)?.unwrap();
                assert_eq!(branch.identity(), group.identity);
                assert_eq!(*branch.read(s, V::branch())?, group.value);
                let children = branch.children(s, V::branch())?;
                assert_eq!(
                    children.rows.keys()?,
                    group.rows.keys().copied().collect::<Vec<_>>()
                );
                assert_eq!(
                    children.trash.reference(s)?.map(|r| r.identity()),
                    group.trash.map(|v| v.0)
                );
                if let Some((_, value)) = group.trash {
                    assert_eq!(
                        *children.trash.reference(s)?.unwrap().read(s, &STABLE)?,
                        value
                    );
                }
                for (key, row) in &group.rows {
                    let reference = children.rows.reference(s, key)?.unwrap();
                    assert_eq!(reference.identity(), row.identity);
                    let actual = hylix::read(reference, s, V::leaf())?;
                    assert_eq!((actual.value(), actual.extra()), (row.value, row.extra));
                    assert_eq!(actual.bytes().0, row.owner);
                    assert_eq!(actual.bytes().value()?, row.bytes);
                    assert_eq!(
                        actual.removed().map(|bytes| bytes.0),
                        row.removed.as_ref().map(|v| v.0)
                    );
                    if let Some((_, bytes)) = &row.removed {
                        assert_eq!(actual.removed().unwrap().value()?, *bytes);
                    }
                }
            }
            for stale in &model.stale {
                stale.check(s);
            }
            Ok(())
        })
        .unwrap();
    let payloads = model.payloads();
    let ledger = ledger.borrow();
    ledger.closed();
    assert_eq!(
        ledger.total_writes(),
        writes,
        "queries never write provider bytes"
    );
    for item in &payloads {
        assert!(ledger.live.contains(item), "each model payload still owned");
    }
    let records: Vec<_> = ledger
        .live
        .iter()
        .filter(|(block, _)| !payloads.iter().any(|entry| entry.0 == *block))
        .collect();
    assert_eq!(records.len(), model.total_rows());
    for (_, len) in records {
        assert_eq!(*len, V::Row::SIZE as u64);
    }
    assert_eq!(ledger.live.len(), payloads.len() + model.total_rows());
}
fn add_leaf<V: Version>(
    s: &Scope<'_>,
    branch: ModuleRef<V::Branch>,
    group: &mut BranchModel,
    key: u8,
    value: u8,
    extra: u8,
    stale: &mut Vec<Stale>,
) -> Result<()> {
    let bytes = pattern(1 + extra as usize % 65, value);
    let owned = Bytes::new(&bytes)?;
    let owner = owned.0;
    let row = V::Row::new(value as u64, owned)?;
    let scalar = row.extra();
    let removed = row.removed().map(|bytes| (bytes.0, vec![0xab, value]));
    let ticket = hylix::create(s, V::leaf(), row)?;
    let identity = ticket.reference().identity();
    if let Some(previous) = branch
        .children(s, V::branch())?
        .rows
        .attach(s, key, ticket)?
    {
        stale.push(V::stale_leaf(previous.reference()));
    }
    group.rows.insert(
        key,
        RowModel {
            identity,
            value: value as u64,
            extra: scalar,
            bytes,
            owner,
            removed,
        },
    );
    Ok(())
}
fn ordinary<V: Version>(
    store: &Store,
    model: &mut Model,
    raw: u8,
    a: u8,
    b: u8,
    value: u8,
    extra: u8,
) {
    let actor = store.open(V::root()).unwrap();
    let result: Result<()> = actor.with(|s, root| {
        let kids = root.children(s, V::root())?;
        let keys: Vec<_> = model.groups.keys().copied().collect();
        let selected = index(a, keys.len()).map(|i| keys[i]);
        match (raw & 127) % 10 {
            0 if model.groups.len() < 4 && model.total_rows() < 16 => {
                let key = a % 8;
                let ticket = s.create(V::branch(), value as u64)?;
                let branch = ticket.reference();
                let trash = s.create(&STABLE, extra as u64)?;
                let trash_id = trash.reference().identity();
                branch.children(s, V::branch())?.trash.attach(s, trash)?;
                let mut group = BranchModel {
                    identity: branch.identity(),
                    value: value as u64,
                    rows: BTreeMap::new(),
                    trash: Some((trash_id, extra as u64)),
                };
                add_leaf::<V>(s, branch, &mut group, b % 8, value, extra, &mut model.stale)?;
                if let Some(old) = kids.groups().attach(s, key, ticket)? {
                    save_branch::<V>(s, old.reference(), &mut model.stale)?;
                }
                model.groups.insert(key, group);
            }
            1 if model.total_rows() < 16 => {
                if let Some(key) = selected {
                    let branch = kids.groups().reference(s, &key)?.unwrap();
                    add_leaf::<V>(
                        s,
                        branch,
                        model.groups.get_mut(&key).unwrap(),
                        b % 8,
                        value,
                        extra,
                        &mut model.stale,
                    )?;
                }
            }
            2 | 8 => {
                if let Some(key) = selected {
                    let group = model.groups.get_mut(&key).unwrap();
                    let rowkeys: Vec<_> = group.rows.keys().copied().collect();
                    if let Some(i) = index(b, rowkeys.len()) {
                        let row = group.rows.get_mut(&rowkeys[i]).unwrap();
                        let branch = kids.groups().reference(s, &key)?.unwrap();
                        let reference = branch
                            .children(s, V::branch())?
                            .rows
                            .reference(s, &rowkeys[i])?
                            .unwrap();
                        if (raw & 127) % 10 == 2 {
                            hylix::write(reference, s, V::leaf())?.set(value as u64);
                            row.value = value as u64;
                        } else {
                            let held = hylix::read(reference, s, V::leaf())?;
                            assert_eq!(held.value(), row.value);
                            assert!(matches!(
                                hylix::write(reference, s, V::leaf()),
                                Err(Error::Borrowed)
                            ));
                        }
                    }
                }
            }
            3 => {
                if let Some(key) = selected {
                    let branch = kids.groups().reference(s, &key)?.unwrap();
                    if let Some(ticket) = branch.children(s, V::branch())?.rows.take(s, &(b % 8))? {
                        model.stale.push(V::stale_leaf(ticket.reference()));
                        model.groups.get_mut(&key).unwrap().rows.remove(&(b % 8));
                    }
                }
            }
            4 => {
                let key = a % 8;
                let ticket = s.create(&STABLE, value as u64)?;
                let identity = ticket.reference().identity();
                if let Some(old) = kids.keep().attach(s, key, ticket)? {
                    model.stale.push(Stale::S(old.reference()));
                }
                model.keep.insert(key, (identity, value as u64));
            }
            5 => {
                if let Some(key) = selected {
                    let branch = kids.groups().reference(s, &key)?.unwrap();
                    *branch.write(s, V::branch())? = value as u64;
                    model.groups.get_mut(&key).unwrap().value = value as u64;
                }
            }
            7 => {
                assert_eq!(actor.root().identity(), model.identity);
                assert_eq!(store.with(|_| Ok(())), Err(Error::Borrowed));
                let called = Cell::new(false);
                let attempt = store.open(V::root())?.upgrade(
                    V::root(),
                    V::root(),
                    |_, value| {
                        called.set(true);
                        Ok(value)
                    },
                    |_, _, _| {
                        called.set(true);
                        Ok(())
                    },
                );
                assert!(
                    matches!(attempt, Err(Error::Borrowed)),
                    "nested upgrade rejects before consuming source"
                );
                assert!(!called.get());
                if V::Root::CONTRACT == Root1::CONTRACT {
                    assert!(matches!(store.open(&ROOT2), Err(Error::WrongContract)));
                } else {
                    assert!(matches!(store.open(&ROOT1), Err(Error::WrongContract)));
                }
            }
            9 => {
                if let Some(key) = selected {
                    let ticket = kids.groups().take(s, &key)?.unwrap();
                    save_branch::<V>(s, ticket.reference(), &mut model.stale)?;
                    model.groups.remove(&key);
                }
            }
            _ => {}
        }
        if raw & 128 != 0 {
            Err(Error::WrongOwner)
        } else {
            Ok(())
        }
    });
    assert_eq!(
        result,
        if raw & 128 != 0 {
            Err(Error::WrongOwner)
        } else {
            Ok(())
        }
    );
}
fn save_branch<V: Version>(
    s: &impl Access,
    branch: ModuleRef<V::Branch>,
    stale: &mut Vec<Stale>,
) -> Result<()> {
    stale.push(V::stale_branch(branch));
    let children = branch.children(s, V::branch())?;
    for key in children.rows.keys()? {
        stale.push(V::stale_leaf(children.rows.reference(s, &key)?.unwrap()));
    }
    if let Some(trash) = children.trash.reference(s)? {
        stale.push(Stale::S(trash));
    }
    Ok(())
}
fn save_source<V: Version>(store: &Store, model: &mut Model) {
    store
        .open(V::root())
        .unwrap()
        .read(|s, root| {
            let kids = root.children(s, V::root())?;
            for key in kids.groups().keys()? {
                save_branch::<V>(
                    s,
                    kids.groups().reference(s, &key)?.unwrap(),
                    &mut model.stale,
                )?;
            }
            if let Some(slot) = kids.added() {
                if let Some(reference) = slot.reference(s)? {
                    model.stale.push(Stale::S(reference));
                }
            }
            Ok(())
        })
        .unwrap();
}
fn convert12(up: &Upgrade<'_>, old: &Children1, new: &Children2) -> Result<()> {
    new.keep.adopt_from(up.scope(), &old.keep)?;
    new.added
        .attach(up.scope(), up.scope().create(&STABLE, 77)?)?;
    while let Some((key, ticket)) = old.groups.take_first(up.scope())? {
        if key % 4 == 0 {
            continue;
        }
        let converted = up.convert(
            ticket,
            &BRANCH1,
            &BRANCH2,
            |_, value| Ok(value.wrapping_add(1000)),
            |up, old, new| {
                while let Some((key, ticket)) = old.rows.take_first(up.scope())? {
                    if key % 3 == 0 {
                        continue;
                    }
                    hylix::write(ticket.reference(), up.scope(), &LEAF1)?.value += 1;
                    let converted = up.convert(
                        ticket,
                        &LEAF1,
                        &LEAF2,
                        |_, record| {
                            let old = record.into_value()?;
                            old.removed.retire()?;
                            hylix::Record::new(Row2 {
                                value: old.value,
                                bonus: old.value.wrapping_add(9),
                                bytes: old.bytes,
                            })
                        },
                        |_, (), ()| Ok(()),
                    )?;
                    new.rows.attach(up.scope(), key, converted)?;
                }
                Ok(())
            },
        )?;
        new.groups.attach(up.scope(), key, converted)?;
    }
    Ok(())
}
fn convert23(up: &Upgrade<'_>, old: &Children2, new: &Children3) -> Result<()> {
    new.keep.adopt_from(up.scope(), &old.keep)?;
    while let Some((key, ticket)) = old.groups.take_first(up.scope())? {
        if key % 4 == 1 {
            continue;
        }
        let converted = up.convert(
            ticket,
            &BRANCH2,
            &BRANCH3,
            |_, value| Ok(value.wrapping_add(2000)),
            |up, old, new| {
                while let Some((key, ticket)) = old.rows.take_first(up.scope())? {
                    if key % 3 == 1 {
                        continue;
                    }
                    hylix::write(ticket.reference(), up.scope(), &LEAF2)?.value += 2;
                    let converted = up.convert(
                        ticket,
                        &LEAF2,
                        &LEAF3,
                        |_, record| {
                            let old = record.into_value()?;
                            hylix::Record::new(Row3 {
                                value: old.value.wrapping_mul(3),
                                bytes: old.bytes,
                                flag: old.bonus as u8,
                            })
                        },
                        |_, (), ()| Ok(()),
                    )?;
                    new.rows.attach(up.scope(), key, converted)?;
                }
                Ok(())
            },
        )?;
        new.groups.attach(up.scope(), key, converted)?;
    }
    Ok(())
}
fn migrate(store: &Store, model: &mut Model, version: &mut u8, ledger: &RefCell<Ledger>) {
    let old_records = model.records(&ledger.borrow());
    if *version == 1 {
        let actor = store.open(&ROOT1).unwrap();
        model.stale.push(Stale::R1(actor.root()));
        save_source::<V1>(store, model);
        let actor = actor
            .upgrade(
                &ROOT1,
                &ROOT2,
                |_, value| Ok((value.wrapping_add(10), value.wrapping_add(100))),
                convert12,
            )
            .unwrap();
        model.root = (
            model.root.0.wrapping_add(10),
            model.root.0.wrapping_add(100),
        );
        model.groups.retain(|key, group| {
            if key % 4 == 0 {
                return false;
            }
            group.value = group.value.wrapping_add(1000);
            group.trash = None;
            group.rows.retain(|key, row| {
                if key % 3 == 0 {
                    return false;
                }
                row.value = row.value.wrapping_add(1);
                row.extra = row.value.wrapping_add(9);
                row.removed = None;
                true
            });
            true
        });
        let added = actor
            .read(|s, root| {
                Ok(root
                    .children(s, &ROOT2)?
                    .added
                    .reference(s)?
                    .expect("v2 adds its table")
                    .identity())
            })
            .unwrap();
        model.added = Some((added, 77));
        *version = 2;
    } else if *version == 2 {
        let actor = store.open(&ROOT2).unwrap();
        model.stale.push(Stale::R2(actor.root()));
        save_source::<V2>(store, model);
        actor
            .upgrade(
                &ROOT2,
                &ROOT3,
                |_, value| Ok((value.0.wrapping_add(20), value.1 as u8)),
                convert23,
            )
            .unwrap();
        model.root = (model.root.0.wrapping_add(20), model.root.1 as u8 as u64);
        model.groups.retain(|key, group| {
            if key % 4 == 1 {
                return false;
            }
            group.value = group.value.wrapping_add(2000);
            group.trash = None;
            group.rows.retain(|key, row| {
                if key % 3 == 1 {
                    return false;
                }
                row.value = row.value.wrapping_add(2).wrapping_mul(3);
                row.extra = row.extra as u8 as u64;
                true
            });
            true
        });
        model.added = None;
        *version = 3;
    }
    if *version != 1 {
        for block in old_records {
            assert!(
                ledger.borrow().live.iter().all(|entry| entry.0 != block),
                "every consumed source record retires"
            );
        }
    }
}
fn cleanup<V: Version>(store: &Store, model: &mut Model, ledger: &RefCell<Ledger>) {
    while let Some((&key, _)) = model.groups.first_key_value() {
        // Expose each payload retirement to the complete survivor oracle before
        // deleting its enclosing branch and the other children later on.
        while let Some((&rowkey, _)) = model.groups[&key].rows.first_key_value() {
            store
                .open(V::root())
                .unwrap()
                .with(|s, root| {
                    let branch = root
                        .children(s, V::root())?
                        .groups()
                        .reference(s, &key)?
                        .unwrap();
                    let ticket = branch
                        .children(s, V::branch())?
                        .rows
                        .take(s, &rowkey)?
                        .unwrap();
                    model.stale.push(V::stale_leaf(ticket.reference()));
                    Ok(())
                })
                .unwrap();
            model.groups.get_mut(&key).unwrap().rows.remove(&rowkey);
            check::<V>(store, model, ledger);
        }
        if model.groups[&key].trash.is_some() {
            store
                .open(V::root())
                .unwrap()
                .with(|s, root| {
                    let branch = root
                        .children(s, V::root())?
                        .groups()
                        .reference(s, &key)?
                        .unwrap();
                    let ticket = branch.children(s, V::branch())?.trash.take(s)?.unwrap();
                    model.stale.push(Stale::S(ticket.reference()));
                    Ok(())
                })
                .unwrap();
            model.groups.get_mut(&key).unwrap().trash = None;
            check::<V>(store, model, ledger);
        }
        store
            .open(V::root())
            .unwrap()
            .with(|s, root| {
                let ticket = root
                    .children(s, V::root())?
                    .groups()
                    .take(s, &key)?
                    .unwrap();
                save_branch::<V>(s, ticket.reference(), &mut model.stale)?;
                Ok(())
            })
            .unwrap();
        model.groups.remove(&key);
        check::<V>(store, model, ledger);
    }
    while let Some((&key, _)) = model.keep.first_key_value() {
        store
            .open(V::root())
            .unwrap()
            .with(|s, root| {
                let ticket = root.children(s, V::root())?.keep().take(s, &key)?.unwrap();
                model.stale.push(Stale::S(ticket.reference()));
                Ok(())
            })
            .unwrap();
        model.keep.remove(&key);
        check::<V>(store, model, ledger);
    }
    if model.added.is_some() {
        store
            .open(V::root())
            .unwrap()
            .with(|s, root| root.children(s, V::root())?.added().unwrap().clear(s))
            .unwrap();
        model.added = None;
        check::<V>(store, model, ledger);
    }
}
pub fn run(data: &[u8]) {
    quiescent();
    let mut input = Input::new(data);
    let config = input.byte();
    let (store, ledger) = store(config);
    let actor = store
        .install(&ROOT1, |s| s.create(&ROOT1, config as u64))
        .unwrap();
    let mut model = Model {
        identity: actor.root().identity(),
        root: (config as u64, 0),
        groups: BTreeMap::new(),
        keep: BTreeMap::new(),
        added: None,
        stale: Vec::new(),
    };
    drop(actor);
    let mut version = 1;
    for _ in 0..MAX_STEPS {
        let Some(raw) = input.next() else { break };
        let a = input.byte();
        let b = input.byte();
        let value = input.byte();
        let extra = input.byte();
        if (raw & 127) % 10 == 6 {
            if version < 3 {
                migrate(&store, &mut model, &mut version, &ledger);
            }
        } else {
            match version {
                1 => ordinary::<V1>(&store, &mut model, raw, a, b, value, extra),
                2 => ordinary::<V2>(&store, &mut model, raw, a, b, value, extra),
                _ => ordinary::<V3>(&store, &mut model, raw, a, b, value, extra),
            }
        }
        match version {
            1 => check::<V1>(&store, &model, &ledger),
            2 => check::<V2>(&store, &model, &ledger),
            _ => check::<V3>(&store, &model, &ledger),
        }
    }
    // Even short/random programs exercise both actual synchronous conversions.
    while version < 3 {
        migrate(&store, &mut model, &mut version, &ledger);
        if version == 2 {
            check::<V2>(&store, &model, &ledger);
        } else {
            check::<V3>(&store, &model, &ledger);
        }
    }
    cleanup::<V3>(&store, &mut model, &ledger);
    drop(store);
    ledger.borrow().check(&[]);
    quiescent();
}
