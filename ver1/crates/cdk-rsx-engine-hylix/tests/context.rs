use cdk_rsx_engine_hylix::{
    Arena, Block, ContextLoan, Error, Result, Storage, context_id, reset_context_after_rollback,
    using, using_read, with_storage, with_storage_read,
};
use cdk_rsx_platform::memory::VecMemory;

struct RejectingFrame {
    reject_begin: bool,
    finished: usize,
    discarded: std::cell::Cell<usize>,
}
impl Storage for RejectingFrame {
    fn frame_begin(&self, _: bool) -> Result<()> {
        if self.reject_begin {
            Err(Error::InvalidInput("injected entry rejection"))
        } else {
            Ok(())
        }
    }
    fn frame_finish(&mut self) -> Result<()> {
        self.finished += 1;
        Err(Error::InvalidInput("injected finalization failure"))
    }
    fn frame_discard(&self) {
        self.discarded.set(self.discarded.get() + 1);
    }
    fn allocate(&mut self, _: u64) -> Result<Block> {
        Err(Error::Bounds)
    }
    fn deallocate(&mut self, _: Block) -> Result<()> {
        Err(Error::Bounds)
    }
    fn resize(&mut self, _: Block, _: u64) -> Result<Block> {
        Err(Error::Bounds)
    }
    fn len(&self, _: Block) -> Result<u64> {
        Err(Error::Bounds)
    }
    fn read(&self, _: Block, _: u64, _: &mut [u8]) -> Result<()> {
        Err(Error::Bounds)
    }
    fn write(&mut self, _: Block, _: u64, _: &[u8]) -> Result<()> {
        Err(Error::Bounds)
    }
}

#[test]
fn entry_rejection_returns_but_failed_publication_never_returns_to_the_caller() {
    let mut storage = RejectingFrame {
        reject_begin: true,
        finished: 0,
        discarded: std::cell::Cell::new(0),
    };
    let mut entered = false;
    let result = using(&mut storage, || {
        entered = true;
        Ok(17)
    });
    assert_eq!(result, Err(Error::InvalidInput("injected entry rejection")));
    assert!(!entered);
    assert_eq!(storage.finished, 0);
    assert_eq!(storage.discarded.get(), 0);

    storage.reject_begin = false;
    let mut returned = false;
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _result = using(&mut storage, || {
            entered = true;
            Ok(17)
        });
        returned = true;
    }));
    assert!(failure.is_err());
    assert!(entered);
    assert!(!returned);
    assert_eq!(storage.finished, 1);
    assert_eq!(storage.discarded.get(), 1);
    assert!(context_id().is_err());
}

#[test]
fn scoped_context_enforces_read_only_and_short_nonreentrant_loans() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    assert!(with_storage(|_| Ok(())).is_err());
    let block = using(&mut arena, || {
        let block = with_storage(|storage| storage.allocate(8))?;
        with_storage(|storage| storage.write(block, 0, &17u64.to_le_bytes()))?;
        assert!(with_storage(|_| with_storage(|_| Ok(()))).is_err());
        assert!(with_storage(|_| with_storage_read(|_| Ok(()))).is_err());
        with_storage_read(|_| {
            assert!(with_storage(|_| Ok(())).is_err());
            with_storage_read(|_| Ok(()))
        })?;
        Ok(block)
    })
    .unwrap();
    assert!(with_storage_read(|_| Ok(())).is_err());
    using_read(&arena, || {
        assert!(with_storage(|_| Ok(())).is_err());
        with_storage_read(|storage| {
            let mut bytes = [0; 8];
            storage.read(block, 0, &mut bytes)?;
            assert_eq!(u64::from_le_bytes(bytes), 17);
            Ok(())
        })
    })
    .unwrap();
}

#[test]
fn context_is_removed_after_error_and_unwinding() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    let result: Result<()> = using(&mut arena, || Err(cdk_rsx_engine_hylix::Error::Bounds));
    assert!(result.is_err());
    assert!(with_storage(|_| Ok(())).is_err());
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _: Result<()> = using(&mut arena, || panic!("host rollback boundary"));
        }))
        .is_err()
    );
    assert!(with_storage(|_| Ok(())).is_err());
    using(&mut arena, || {
        with_storage(|storage| storage.deallocate(Block::NULL))
    })
    .unwrap();
}

#[test]
fn collection_loans_use_distinct_frames_and_can_join_an_explicit_storage_loan() {
    let mut first = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    let mut second = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    let first_epoch = using(&mut first, || {
        let epoch = context_id()?;
        with_storage(|_| {
            let loan = ContextLoan::new()?;
            assert_eq!(loan.context_id(), epoch);
            loan.check()?;
            drop(loan);
            Ok(())
        })?;
        Ok(epoch)
    })
    .unwrap();
    let second_epoch = using(&mut second, context_id).unwrap();
    assert_ne!(first_epoch, second_epoch);
    let reopened_epoch = using_read(&first, || {
        let loan = ContextLoan::new()?;
        let epoch = loan.context_id();
        drop(loan);
        Ok(epoch)
    })
    .unwrap();
    assert_ne!(first_epoch, reopened_epoch);
    assert_ne!(second_epoch, reopened_epoch);
    assert!(context_id().is_err());
    assert!(ContextLoan::new().is_err());
}

#[test]
fn publication_boundary_rejects_live_collection_loans_without_granting_storage_access() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    using(&mut arena, || {
        cdk_rsx_engine_hylix::check_no_loans()?;
        let loan = ContextLoan::new()?;
        assert!(cdk_rsx_engine_hylix::check_no_loans().is_err());
        drop(loan);
        cdk_rsx_engine_hylix::check_no_loans()
    })
    .unwrap();
}

#[test]
fn escaped_loan_never_reaches_caller_and_requires_explicit_host_rollback() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    let mut delivered = false;
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _escaped = using(&mut arena, ContextLoan::new).unwrap();
        delivered = true;
    }));
    assert!(!delivered);
    assert_eq!(
        failure.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::InvalidInput(
            "Hylix context has live collection guards"
        ))
    );
    assert_eq!(
        using(&mut arena, || Ok(())),
        Err(Error::InvalidInput("Hylix context requires host rollback"))
    );
    // No bytes changed in this fixture. Restoring the complete independent
    // provider image still makes the required host boundary explicit.
    arena = Arena::open(arena.into_memory().clone(), [3; 32]).unwrap();
    unsafe { reset_context_after_rollback() }.unwrap();
    using(&mut arena, || Ok(())).unwrap();
}

#[test]
fn forgotten_loan_aborts_and_an_unwind_does_not_raise_a_second_panic() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    for panic_first in [false, true] {
        let snapshot = arena.into_memory();
        arena = Arena::open(snapshot.clone(), [3; 32]).unwrap();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _: Result<()> = using(&mut arena, || {
                std::mem::forget(ContextLoan::new()?);
                if panic_first {
                    panic!("original application panic");
                }
                Ok(())
            });
        }));
        assert!(failure.is_err());
        assert!(using_read(&arena, || Ok(())).is_err());
        arena = Arena::open(snapshot, [3; 32]).unwrap();
        unsafe { reset_context_after_rollback() }.unwrap();
    }
    using(&mut arena, || Ok(())).unwrap();
}

#[test]
fn abandoned_guard_cannot_publish_into_a_later_frame() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    let snapshot = arena.into_memory();
    arena = Arena::open(snapshot.clone(), [3; 32]).unwrap();
    let mut abandoned = None;
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _: Result<()> = using(&mut arena, || {
            abandoned = Some(ContextLoan::new()?);
            Ok(())
        });
    }));
    assert!(failure.is_err());
    let abandoned = abandoned.unwrap();
    assert!(abandoned.check().is_err());
    arena = Arena::open(snapshot, [3; 32]).unwrap();
    unsafe { reset_context_after_rollback() }.unwrap();
    using(&mut arena, || {
        assert!(abandoned.check().is_err());
        let current = ContextLoan::new()?;
        drop(abandoned);
        current.check()?;
        drop(current);
        Ok(())
    })
    .unwrap();
}
