#![feature(allocator_api)]
use cdk_rsx_store::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::panic::{catch_unwind, AssertUnwindSafe};

// Concrete native owning fixtures with symbolic contracts. The manual proofs
// isolate lifecycle behavior; they do not certify a saved ABI or policy catalog.
static DROPS: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
struct Token(usize);
impl Drop for Token { fn drop(&mut self) { DROPS[self.0].fetch_add(1, Ordering::SeqCst); } }
unsafe impl NyxusData for Token { const __NYXUS_POLICY: [u8;32] = [1;32]; }
struct BeforeData { value: u64, values: std::vec::Vec<u64, Nyxus>, token: Token }
struct AfterData { value: u64, values: std::vec::Vec<u64, Nyxus>, _token: Token }
struct LeafData { value: u64, _token: Token }
struct LeafNextData { value: u64, _token: Token, stamp: [u64; 2] }
impl Drop for AfterData { fn drop(&mut self) { DROPS[10].fetch_add(1, Ordering::SeqCst); } }
impl Drop for LeafNextData { fn drop(&mut self) { DROPS[11].fetch_add(1, Ordering::SeqCst); } }
unsafe impl NyxusData for BeforeData { const __NYXUS_POLICY: [u8;32] = [2;32]; }
unsafe impl NyxusData for AfterData { const __NYXUS_POLICY: [u8;32] = [3;32]; }
unsafe impl NyxusData for LeafData { const __NYXUS_POLICY: [u8;32] = [4;32]; }
unsafe impl NyxusData for LeafNextData { const __NYXUS_POLICY: [u8;32] = [5;32]; }
struct Before; struct After; struct Leaf; struct LeafNext; struct Branch;
module_children! { struct BeforeKids {
    keep: ChildSlot<Leaf>, converted: ChildSlot<Leaf>,
    discard: ChildSlot<Branch>, forgotten: ChildSlot<Branch>
} }
module_children! { struct AfterKids { keep: ChildSlot<Leaf>, converted: ChildSlot<LeafNext> } }
module_children! { struct BranchKids { child: ChildSlot<Leaf> } }
macro_rules! memory {
    ($ty:ty, $data:ty, $kids:ty, $tag:expr) => {
        unsafe impl ModuleMemory for $ty {
            type Data = $data; type Children = $kids;
            const CONTRACT: [u8;32] = [$tag;32];
            fn physical_contract() -> [u8;32] { [$tag+16;32] }
        }
    };
}
memory!(Before, BeforeData, BeforeKids, 1);
memory!(After, AfterData, AfterKids, 2);
memory!(Leaf, LeafData, (), 3);
memory!(LeafNext, LeafNextData, (), 4);
memory!(Branch, LeafData, BranchKids, 5);
const BEFORE: MemoryKey<Before> = unsafe { MemoryKey::new() };
const AFTER: MemoryKey<After> = unsafe { MemoryKey::new() };
const LEAF: MemoryKey<Leaf> = unsafe { MemoryKey::new() };
const LEAF_NEXT: MemoryKey<LeafNext> = unsafe { MemoryKey::new() };
const BRANCH: MemoryKey<Branch> = unsafe { MemoryKey::new() };
fn count(id: usize) -> usize { DROPS[id].load(Ordering::SeqCst) }
fn install() -> (Store, Actor<Before>) {
    let store = Store::default();
    let actor = store.install(&BEFORE, |scope| {
        let mut values = std::vec::Vec::new_in(Nyxus);
        values.extend([3, 5, 8, 13]);
        let root = scope.create(&BEFORE, BeforeData { value: 41, values, token: Token(0) })?;
        let kids = root.reference().children(scope, &BEFORE)?;
        kids.keep.attach(scope, scope.create(&LEAF, LeafData { value: 73, _token: Token(2) })?)?;
        kids.converted.attach(scope, scope.create(&LEAF, LeafData { value: 17, _token: Token(3) })?)?;
        for (slot, token, child_token) in [(&kids.discard, 4, 5), (&kids.forgotten, 6, 7)] {
            let branch = scope.create(&BRANCH, LeafData { value: 99, _token: Token(token) })?;
            branch.reference().children(scope, &BRANCH)?.child.attach(scope,
                scope.create(&LEAF, LeafData { value: 101, _token: Token(child_token) })?)?;
            slot.attach(scope, branch)?;
        }
        drop(kids);
        Ok(root)
    }).unwrap();
    (store, actor)
}
fn data(_: &Upgrade<'_>, old: BeforeData) -> Result<AfterData> {
    let BeforeData { value, values, token } = old;
    drop(token);
    Ok(AfterData { value: value + 1, values, _token: Token(1) })
}
fn children(upgrade: &Upgrade<'_>, old: &BeforeKids, new: &AfterKids) -> Result<()> {
    let scope = upgrade.scope();
    new.keep.attach(scope, old.keep.take(scope)?.unwrap())?;
    assert!(old.keep.take(scope)?.is_none());
    let changed = upgrade.convert(old.converted.take(scope)?.unwrap(), &LEAF, &LEAF_NEXT,
        |_, old| { let LeafData { value, _token } = old; drop(_token);
            Ok(LeafNextData { value: value + 100, _token: Token(8), stamp: [19, 23] }) }, |_, _, _| Ok(()))?;
    new.converted.attach(scope, changed)?;
    std::mem::forget(old.forgotten.take(scope)?.unwrap());
    assert!(old.forgotten.take(scope)?.is_none());
    // old.discard remains attached: dropping the old closed group enqueues it.
    Ok(())
}
fn positive(negative: bool) {
    let (store, actor) = install();
    let old_root = actor.root();
    let (keep, changed, retired, forgotten, pointer) = actor.read(|scope, root| {
        let kids = root.children(scope, &BEFORE)?;
        Ok((kids.keep.reference(scope)?.unwrap(), kids.converted.reference(scope)?.unwrap(),
            kids.discard.reference(scope)?.unwrap(), kids.forgotten.reference(scope)?.unwrap(),
            root.read(scope, &BEFORE)?.values.as_ptr()))
    }).unwrap();
    let next = actor.upgrade(&BEFORE, &AFTER, data, children).unwrap();
    assert_eq!(next.root().identity(), old_root.identity());
    assert_eq!(store.root_contract().unwrap(), After::CONTRACT);
    assert!(matches!(store.open(&BEFORE), Err(Error::WrongContract)));
    next.read(|scope, root| {
        assert!(matches!(old_root.read(scope, &BEFORE), Err(Error::Stale)));
        assert!(matches!(changed.read(scope, &LEAF), Err(Error::Stale)));
        assert!(matches!(retired.read(scope, &BRANCH), Err(Error::Stale)));
        assert!(matches!(forgotten.read(scope, &BRANCH), Err(Error::Stale)));
        let target = root.read(scope, &AFTER)?;
        assert_eq!((target.value, target.values.as_slice()), (42, &[3, 5, 8, 13][..]));
        assert_eq!(target.values.as_ptr(), pointer);
        let kids = root.children(scope, &AFTER)?;
        assert_eq!(kids.keep.reference(scope)?.unwrap().identity(), keep.identity());
        assert_eq!(keep.read(scope, &LEAF)?.value, 73);
        let converted = kids.converted.reference(scope)?.unwrap();
        assert_eq!(converted.identity(), changed.identity());
        assert_eq!(converted.read(scope, &LEAF_NEXT)?.value, 117);
        assert_eq!(converted.read(scope, &LEAF_NEXT)?.stamp, [19, 23]);
        Ok(())
    }).unwrap();
    for id in [0, 3, 4, 5, 6, 7] { assert_eq!(count(id), 1); }
    for id in [1, 2, 8, 10, 11] { assert_eq!(count(id), 0); }
    // Full native Core::drop dispatches the newly registered target destructors.
    drop(next);
    drop(store);
    for id in 0..=8 { assert_eq!(count(id), 1, "exact final native destruction of token {id}"); }
    assert_eq!(count(10), 1, "root target-specific destructor dispatch");
    assert_eq!(count(11), 1, "child target-specific destructor dispatch");
    if negative {
        assert!(count(10) == 0, "NEGATIVE_CONTROL_NATIVE_TARGET_DESTRUCTOR");
    }
    assert_quiescent();
    println!("STORE_CONVERSION_NATIVE_POSITIVE");
}
fn ordinary_error() {
    let (store, actor) = install();
    let result: Result<()> = actor.with(|scope, root| {
        root.write(scope, &BEFORE)?.value = 900;
        std::mem::forget(scope.create(&LEAF, LeafData { value: 1, _token: Token(9) })?);
        Err(Error::Conversion)
    });
    assert_eq!(result, Err(Error::Conversion));
    assert_eq!(actor.read(|scope, root| Ok(root.read(scope, &BEFORE)?.value)).unwrap(), 900);
    assert_eq!(count(9), 1);
    drop(actor); drop(store);
    assert_quiescent();
    println!("STORE_CONVERSION_NATIVE_ORDINARY_ERROR");
}
fn fatal_failure(late: bool) {
    let (store, actor) = install();
    let data_calls = AtomicUsize::new(0);
    let child_calls = AtomicUsize::new(0);
    // Suppress only the expected panic hook. The exact caught payload is checked.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = actor.upgrade(&BEFORE, &AFTER, |upgrade, old| {
            data_calls.fetch_add(1, Ordering::SeqCst);
            if !late { return Err(Error::WrongPhysical); }
            data(upgrade, old)
        }, |upgrade, old, new| {
            child_calls.fetch_add(1, Ordering::SeqCst);
            children(upgrade, old, new)?;
            Err(Error::NotInstalled)
        });
        panic!("conversion returned after fatal error");
    }));
    std::panic::set_hook(hook);
    let payload = result.err().expect("partial conversion must trap");
    let text = payload.downcast_ref::<String>().map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap();
    assert_eq!(text, if late { "Store invariant: NotInstalled" } else { "Store invariant: WrongPhysical" });
    assert_eq!(data_calls.load(Ordering::SeqCst), 1);
    assert_eq!(child_calls.load(Ordering::SeqCst), usize::from(late));
    assert!(matches!(store.open(&BEFORE), Err(Error::Poisoned)));
    assert!(matches!(store.open(&AFTER), Err(Error::Poisoned)));
    assert!(matches!(store.with(|_| Ok(())), Err(Error::Poisoned)));
    let before: Vec<_> = (0..16).map(count).collect();
    drop(store); // quarantine does not guess raw cell types or restore old data
    assert_eq!((0..16).map(count).collect::<Vec<_>>(), before);
    assert_quiescent();
    println!("STORE_CONVERSION_NATIVE_FATAL_{}", if late { "CHILD" } else { "DATA" });
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("positive") => positive(false),
        Some("destructor-negative") => positive(true),
        Some("ordinary-error") => ordinary_error(),
        Some("fatal-data") => fatal_failure(false),
        Some("fatal-child") => fatal_failure(true),
        _ => panic!("select a named native witness"),
    }
}
