#[cdk_rsx::root(init=crate::initialize,restore=crate::restore,check=crate::check,shutdown=crate::runtime::shutdown,arguments=(u64,))]
pub mod memory;
use crate::{
    branch::{self, Version as BranchVersion},
    leaf::{self, Version as LeafVersion},
};
use cdk_rsx_collections::nyxus::{Rc, Vec};
use cdk_rsx_store::{
    Access, Actor, ChildMap, ChildSlot, Detached, MemoryKey, ModuleMemory, ModuleRef, Result,
    Scope, Store,
};
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, cdk_rsx::WireType)]
pub struct Snapshot {
    pub schema: u32,
    pub business: u32,
    pub value: u64,
    pub len: u64,
    pub checksum: u64,
    pub buffer: u64,
    pub leaf: leaf::Snapshot,
    pub branch: u64,
    pub added: u64,
    pub fail_upgrade: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, cdk_rsx::WireType)]
pub struct TreeProbe {
    pub moved: bool,
    pub cycle_rejected: bool,
    pub forgotten_retired: bool,
    pub stale_rejected: bool,
}
trait Version: ModuleMemory {
    type Leaf: LeafVersion;
    type Branch: BranchVersion;
    fn key() -> &'static MemoryKey<Self>;
    fn create<'s>(cx: &Scope<'s>, seed: u64) -> Result<Detached<'s, Self>>;
    fn items(children: &Self::Children) -> &ChildMap<u64, Self::Leaf>;
    fn branch(children: &Self::Children) -> &ChildSlot<Self::Branch>;
    fn scratch(children: &Self::Children) -> &ChildSlot<Self::Branch>;
    fn fields(data: &Self::Data) -> (u64, &Vec<u64>, u64, bool);
    fn update(data: &mut Self::Data, count: u32, seed: u64);
    fn fail(data: &mut Self::Data, value: bool);
    const SCHEMA: u32;
}
macro_rules! operations {
    ($v:ident,$schema:expr,$added:expr $(,$extra:ident=$initial:expr)?) => {
        impl Version for memory::$v::Memory {
            type Leaf=leaf::memory::$v::Memory;
            type Branch=branch::memory::$v::Memory;
            fn key()->&'static MemoryKey<Self>{&memory::$v::KEY}
            fn create<'s>(cx:&Scope<'s>,seed:u64)->Result<Detached<'s,Self>> {
                let root=cx.create(Self::key(),memory::$v::State {value:seed,values:Vec::from([seed,seed+1]),fail_upgrade:false,
                    #[cfg(feature="incompatible-layout")] incompatible:17,
                    $($extra:$initial)?})?;
                let children=root.reference().children(cx,Self::key())?;
                children.items.attach(cx,7,Self::Leaf::create(cx,seed+10)?)?;
                children.branch.attach(cx,Self::Branch::create(cx,seed+20)?)?;
                drop(children); Ok(root)
            }
            fn items(c:&Self::Children)->&ChildMap<u64,Self::Leaf>{&c.items}
            fn branch(c:&Self::Children)->&ChildSlot<Self::Branch>{&c.branch}
            fn scratch(c:&Self::Children)->&ChildSlot<Self::Branch>{&c.scratch}
            fn fields(data:&Self::Data)->(u64,&Vec<u64>,u64,bool){(data.value,&data.values,($added)(data),data.fail_upgrade)}
            fn update(data:&mut Self::Data,count:u32,seed:u64){
                for n in 0..count {data.values.push(seed+u64::from(n));}
                data.value+=u64::from(count);
            }
            fn fail(data:&mut Self::Data,value:bool){data.fail_upgrade=value;}
            const SCHEMA:u32=$schema;
        }
    };
}
operations!(v1, 1, |_: &memory::v1::State| 0);
operations!(v2, 2, |s: &memory::v2::State| s.added, added = 900);
#[cfg(not(feature = "revision-two"))]
pub type Current = memory::v1::Memory;
#[cfg(feature = "revision-two")]
pub type Current = memory::v2::Memory;

pub fn install(store: &Store, seed: u64) -> Result<Actor<Current>> {
    store.install(Current::key(), |cx| Current::create(cx, seed))
}
pub fn restore(store: &Store) -> Result<Actor<Current>> {
    #[cfg(not(feature = "revision-two"))]
    {
        store.open(Current::key())
    }
    #[cfg(feature = "revision-two")]
    {
        if store.root_contract()? == memory::v2::Memory::CONTRACT {
            return store.open(Current::key());
        }
        let old = store.open(&memory::v1::KEY)?;
        upgrade(old)
    }
}
pub fn upgrade(old: Actor<memory::v1::Memory>) -> Result<Actor<memory::v2::Memory>> {
    let fail = std::cell::Cell::new(false);
    old.upgrade(
        &memory::v1::KEY,
        &memory::v2::KEY,
        |_, old| {
            fail.set(old.fail_upgrade);
            Ok(memory::v2::State {
                value: old.value,
                values: old.values,
                fail_upgrade: old.fail_upgrade,
                added: 900,
                #[cfg(feature = "incompatible-layout")]
                incompatible: 17,
            })
        },
        |up, old, new| {
            while let Some((key, child)) = old.items.take_first(up.scope())? {
                new.items
                    .attach(up.scope(), key, leaf::upgrade(up, child)?)?;
            }
            if let Some(child) = old.branch.take(up.scope())? {
                new.branch.attach(up.scope(), branch::upgrade(up, child)?)?;
            }
            if let Some(child) = old.scratch.take(up.scope())? {
                new.scratch
                    .attach(up.scope(), branch::upgrade(up, child)?)?;
            }
            if fail.get() {
                #[cfg(target_family = "wasm")]
                cdk_rsx::trap("intentional nested root conversion rollback");
                #[cfg(not(target_family = "wasm"))]
                panic!("intentional nested root conversion rollback");
            }
            Ok(())
        },
    )
}
fn snapshot<V: Version>(cx: &impl Access, root: ModuleRef<V>) -> Result<Snapshot> {
    let data = root.read(cx, V::key())?;
    let (value, values, added, fail_upgrade) = V::fields(&data);
    let children = root.children(cx, V::key())?;
    let leaf = V::items(&children).reference(cx, &7)?.unwrap();
    let branch = V::branch(&children).reference(cx)?.unwrap();
    Ok(Snapshot {
        schema: V::SCHEMA,
        business: crate::business::revision(),
        value,
        len: values.len() as u64,
        checksum: values
            .iter()
            .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(*b)),
        buffer: values.as_ptr().addr() as u64,
        leaf: V::Leaf::snapshot(cx, leaf)?,
        branch: V::Branch::value(cx, branch)?,
        added,
        fail_upgrade,
    })
}
pub fn state(actor: &Actor<Current>) -> Result<Snapshot> {
    actor.read(|cx, root| snapshot::<Current>(cx, root))
}
pub fn append(actor: &Actor<Current>, count: u32, seed: u64) -> Result<Snapshot> {
    assert!(count <= 8192, "fixture size bound");
    actor.with(|cx, root| {
        Current::update(&mut *root.write(cx, Current::key())?, count, seed);
        let leaf = Current::items(&*root.children(cx, Current::key())?)
            .reference(cx, &7)?
            .unwrap();
        <Current as Version>::Leaf::add(cx, leaf, u64::from(count))?;
        snapshot::<Current>(cx, root)
    })
}
pub fn alias(actor: &Actor<Current>) -> Result<Rc<Vec<u8>>> {
    actor.read(|cx, root| {
        let leaf = Current::items(&*root.children(cx, Current::key())?)
            .reference(cx, &7)?
            .unwrap();
        <Current as Version>::Leaf::alias(cx, leaf)
    })
}
pub fn set_fail(actor: &Actor<Current>, value: bool) -> Result<()> {
    actor.with(|cx, root| {
        Current::fail(&mut *root.write(cx, Current::key())?, value);
        Ok(())
    })
}
pub fn tree_probe(actor: &Actor<Current>) -> Result<TreeProbe> {
    let (moved, cycle_rejected, orphan, stale) = actor.with(|cx, root| {
        let children = root.children(cx, Current::key())?;
        let first = Current::items(&children).reference(cx, &7)?.unwrap();
        let ticket = Current::items(&children).take(cx, &7)?.unwrap();
        Current::items(&children).attach(cx, 8, ticket)?;
        let ticket = Current::items(&children).take(cx, &8)?.unwrap();
        Current::items(&children).attach(cx, 7, ticket)?;
        let moved = first.identity()
            == Current::items(&children)
                .reference(cx, &7)?
                .unwrap()
                .identity();
        let orphan = <Current as Version>::Leaf::create(cx, 1234)?;
        let orphan_ref = orphan.reference();
        std::mem::forget(orphan);
        let a = <Current as Version>::Branch::create(cx, 1)?;
        let ar = a.reference();
        let b = <Current as Version>::Branch::create(cx, 2)?;
        let br = b.reference();
        <Current as Version>::Branch::attach_nested(cx, ar, b)?;
        Current::scratch(&children).attach(cx, a)?;
        let a = Current::scratch(&children).take(cx)?.unwrap();
        let cycle_rejected = matches!(
            <Current as Version>::Branch::attach_nested(cx, br, a),
            Err(cdk_rsx_store::Error::Cycle)
        );
        Ok((moved, cycle_rejected, orphan_ref, br))
    })?;
    actor.read(|cx, _| {
        Ok(TreeProbe {
            moved,
            cycle_rejected,
            forgotten_retired: matches!(
                <Current as Version>::Leaf::snapshot(cx, orphan),
                Err(cdk_rsx_store::Error::Stale)
            ),
            stale_rejected: matches!(
                <Current as Version>::Branch::value(cx, stale),
                Err(cdk_rsx_store::Error::Stale)
            ),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_conversion_reuses_native_payloads_and_invalidates_old_bindings() {
        let store = Store::default();
        let actor = store
            .install(&memory::v1::KEY, |cx| memory::v1::Memory::create(cx, 41))
            .unwrap();
        let before = actor
            .read(|cx, root| snapshot::<memory::v1::Memory>(cx, root))
            .unwrap();
        let stale = actor.root();
        let old_id = stale.identity();
        assert!(matches!(
            store.open(&memory::v2::KEY),
            Err(cdk_rsx_store::Error::WrongContract)
        ));
        let actor = upgrade(actor).unwrap();
        let after = actor
            .read(|cx, root| snapshot::<memory::v2::Memory>(cx, root))
            .unwrap();
        assert_eq!(old_id, actor.root().identity());
        assert_eq!(
            (
                before.value,
                before.len,
                before.checksum,
                before.buffer,
                before.branch
            ),
            (
                after.value,
                after.len,
                after.checksum,
                after.buffer,
                after.branch
            )
        );
        assert_eq!(
            (
                before.leaf.value,
                before.leaf.len,
                before.leaf.checksum,
                before.leaf.buffer
            ),
            (
                after.leaf.value,
                after.leaf.len,
                after.leaf.checksum,
                after.leaf.buffer
            )
        );
        assert_eq!((after.schema, after.added, after.leaf.added), (2, 900, 700));
        actor
            .read(|cx, _| {
                assert!(matches!(
                    stale.read(cx, &memory::v1::KEY),
                    Err(cdk_rsx_store::Error::Stale)
                ));
                Ok(())
            })
            .unwrap();
    }
    #[test]
    fn forgotten_tickets_cycles_and_stale_child_services_are_accounted() {
        let store = Store::default();
        let actor = install(&store, 12).unwrap();
        let result = tree_probe(&actor).unwrap();
        assert_eq!(
            result,
            TreeProbe {
                moved: true,
                cycle_rejected: true,
                forgotten_retired: true,
                stale_rejected: true
            }
        );
        assert_eq!(append(&actor, 3, 50).unwrap().len, 5);
    }
    #[test]
    fn old_code_inventory_drops_nyxus_aliases_and_transient_cycles() {
        let store = Store::default();
        for _ in 0..4 {
            cdk_rsx::transient::mark_running();
            let actor = if store.root_contract() == Err(cdk_rsx_store::Error::NotInstalled) {
                install(&store, 9).unwrap()
            } else {
                store.open(Current::key()).unwrap()
            };
            crate::runtime::install(actor).unwrap();
            assert_eq!(crate::runtime::with(state).unwrap().leaf.strong, 2);
            crate::runtime::shutdown().unwrap();
            let actor = store.open(Current::key()).unwrap();
            assert_eq!(state(&actor).unwrap().leaf.strong, 1);
        }
    }
}
