use cdk_rsx_store::*;
struct Root;
struct Next;
struct Leaf;
const ROOT: MemoryKey<Root> = unsafe { MemoryKey::new() };
const NEXT: MemoryKey<Next> = unsafe { MemoryKey::new() };
const LEAF: MemoryKey<Leaf> = unsafe { MemoryKey::new() };
module_children! { struct Kids { a: ChildSlot<Leaf>, b: ChildSlot<Leaf> } }
macro_rules! memory {
    ($ty:ty, $kids:ty, $tag:expr) => {
        unsafe impl ModuleMemory for $ty {
            type Data = u64; type Children = $kids;
            const CONTRACT: [u8;32] = [$tag;32];
            fn physical_contract() -> [u8;32] { [$tag+16;32] }
        }
    };
}
// Symbolic contract tags isolate lifetime behavior, not upgrade ABI certification.
memory!(Root, Kids, 1);
memory!(Next, (), 2);
memory!(Leaf, (), 3);

fn main() {
    let actor = Store::default().install(&ROOT, |scope| {
        let root = scope.create(&ROOT, 7)?;
        let a = scope.create(&LEAF, 11)?;
        let b = scope.create(&LEAF, 23)?;
        let kids = root.reference().children(scope, &ROOT)?;
        kids.a.attach(scope, a)?;
        kids.b.attach(scope, b)?;
        drop(kids);
        Ok(root)
    }).unwrap();
    if std::env::args().nth(1).as_deref() == Some("forgotten-guard") {
        actor.with(|scope, root| {
            std::mem::forget(root.read(scope, &ROOT)?);
            Ok(())
        }).unwrap();
        unreachable!("forgotten guard must refuse frame completion");
    }
    let (a,b) = actor.read(|scope, root| {
        let kids = root.children(scope, &ROOT)?;
        Ok((kids.a.reference(scope)?.unwrap(), kids.b.reference(scope)?.unwrap()))
    }).unwrap();
    actor.with(|scope, _| {
        let neighbor = b.read(scope, &LEAF)?;
        let reader = a.read(scope, &LEAF)?;
        assert!(matches!(a.write(scope, &LEAF), Err(Error::Borrowed)));
        drop(reader);
        let mut writer = a.write(scope, &LEAF)?;
        assert!(matches!(a.read(scope, &LEAF), Err(Error::Borrowed)));
        assert!(matches!(a.write(scope, &LEAF), Err(Error::Borrowed)));
        *writer = 37;
        assert_eq!(*neighbor, 23);
        drop(writer);
        assert_eq!(*a.read(scope, &LEAF)?,37);
        Ok(())
    }).unwrap();
    actor.read(|scope, _| {
        let first = a.read(scope, &LEAF)?;
        let second = a.read(scope, &LEAF)?;
        assert_eq!((*first,*second,*b.read(scope,&LEAF)?),(37,37,23));
        Ok(())
    }).unwrap();
    let old = actor.root();
    let successor = actor.upgrade(&ROOT, &NEXT, |upgrade, data| {
        let ticket = upgrade.scope().create(&LEAF, 41)?;
        let guard = ticket.reference().read(upgrade.scope(), &LEAF)?;
        assert!(matches!(upgrade.convert(ticket, &LEAF, &LEAF,
            |_, value| Ok(value), |_, _, _| Ok(())), Err(Error::Borrowed)));
        drop(guard);
        Ok(data + 1)
    }, |_, _, _| Ok(())).unwrap();
    successor.read(|scope, root| {
        assert!(matches!(old.read(scope, &ROOT), Err(Error::Stale)));
        assert_eq!(*root.read(scope, &NEXT)?,8);
        Ok(())
    }).unwrap();
    assert_quiescent();
    println!("STORE_LOANS_NATIVE_OK");
}
