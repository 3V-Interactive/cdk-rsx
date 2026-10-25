
    use super::*;
    use std::cell::Cell;
    struct Cyclic {
        scheduler: Scheduler,
        dropped: Rc<Cell<u32>>,
    }
    impl Driver for Cyclic {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
            Readiness::default()
        }
        fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
            unreachable!()
        }
    }
    impl Drop for Cyclic {
        fn drop(&mut self) {
            assert_eq!(
                self.scheduler.stats().drivers,
                0,
                "Drop must run outside the scheduler borrow"
            );
            self.dropped.set(self.dropped.get() + 1);
        }
    }
    #[test]
    fn shutdown_breaks_a_real_driver_scheduler_rc_cycle_after_physical_drain() -> Result<()> {
        let scheduler = Scheduler::new(Default::default())?;
        let dropped = Rc::new(Cell::new(0));
        let driver = Rc::new(Cyclic {
            scheduler: scheduler.clone(),
            dropped: dropped.clone(),
        });
        let weak = Rc::downgrade(&driver);
        let _lease = scheduler.register(driver.clone(), false);
        drop(driver);
        assert!(weak.upgrade().is_some());
        let permit = scheduler
            .acquire(Priority::Interactive, 1)
            .expect("available permit");
        assert!(scheduler.shutdown().is_err());
        assert!(weak.upgrade().is_some());
        assert_eq!(dropped.get(), 0);
        drop(permit);
        scheduler.shutdown()?;
        assert!(weak.upgrade().is_none());
        assert_eq!(dropped.get(), 1);
        scheduler.shutdown()?;
        Ok(())
    }
