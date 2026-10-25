
use super::*;
use std::cell::Cell;

struct DueHost {
    due: Cell<u32>,
    seen: RefCell<Vec<Target>>,
}
impl Host for DueHost {
    fn namespace(&self) -> u64 {
        1
    }
    fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness<WorkPriority> {
        Readiness::default()
    }
    fn step(
        &self,
        _: &Scope<'_>,
        _: u64,
        _: Wake,
    ) -> Result<(Readiness<WorkPriority>, Option<Launch>)> {
        panic!("queued completions must precede ordinary interpreter work")
    }
    fn receive(&self, _: &Scope<'_>, target: Target, _: u64) -> Result<bool> {
        self.seen.borrow_mut().push(target);
        let due = self.due.get();
        self.due.set(due.saturating_sub(1));
        Ok(due == 0)
    }
    fn native_reply(
        &self,
        _: &Scope<'_>,
        _: &CallTicket,
        _: Option<Vec<u8>>,
        _: u64,
    ) -> Result<()> {
        panic!("no physical launch in this test")
    }
}
#[test]
fn due_visits_retain_completion_order_and_dedup_until_consumed() -> Result<()> {
    let host = Rc::new(DueHost {
        due: Cell::new(2),
        seen: RefCell::new(Vec::new()),
    });
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    let driver = Rc::new(Driver {
        store: store.clone(),
        host: host.clone(),
        incoming: RefCell::new((VecDeque::new(), BTreeSet::new())),
        lease: RefCell::new(None),
        weak: RefCell::new(Weak::new()),
    });
    *driver.weak.borrow_mut() = Rc::downgrade(&driver);
    let first = Target {
        key: Key {
            namespace: 1,
            execution: 2,
            node: 3,
            visit: 4,
            version: 1,
        },
        attempt: 1,
        address: Address {
            canister: cdk_rsx::Principal::anonymous(),
            id: 5,
        },
    };
    let second = Target {
        address: Address {
            id: 6,
            ..first.address
        },
        ..first
    };
    let wake = driver.wake();
    wake(first);
    wake(second);
    for _ in 0..2 {
        let step = callback(&store, |scope| driver.step(scope, 10))?;
        assert_eq!(step.readiness.priority, Some(WorkPriority::Interactive));
        assert!(!step.launched);
        wake(first); // repeated watchers cannot append another copy
        assert_eq!(driver.incoming.borrow().0.len(), 2);
        assert_eq!(driver.incoming.borrow().1.len(), 2);
    }
    callback(&store, |scope| driver.step(scope, 10))?;
    assert_eq!(driver.incoming.borrow().0.front(), Some(&second));
    let step = callback(&store, |scope| driver.step(scope, 10))?;
    assert_eq!(step.readiness, Readiness::default());
    assert!(!step.launched);
    assert_eq!(*host.seen.borrow(), vec![first, first, first, second]);
    assert!(driver.incoming.borrow().1.is_empty());
    wake(first); // consumption also releases the transient dedup entry
    assert_eq!(driver.incoming.borrow().0.len(), 1);
    Ok(())
}
