
    use super::*;
    use std::cell::Cell;
    struct UnpolledWork;
    impl WorkDriver for UnpolledWork {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness<WorkPriority> {
            panic!("inline must not open a driver scope")
        }
        fn step(&self, _: &Scope<'_>, _: WorkPriority, _: u64) -> Result<Step<WorkPriority>> {
            unreachable!()
        }
    }
    struct UnpolledControl;
    impl Driver for UnpolledControl {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
            panic!("inline must not open a driver scope")
        }
        fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
            unreachable!()
        }
    }
    fn inline(s: &Scheduler, now: u64) -> Result<u32> {
        let count = Cell::new(0);
        cdk_rsx_store::Store::default()
            .with(|scope| {
                Ok(s.run_inline(
                    scope,
                    Priority::Interactive,
                    || now,
                    || 0,
                    || count.get() < 100,
                    || {
                        count.set(count.get() + 1);
                        Ok(())
                    },
                ))
            })
            .expect("native actor scope")?;
        Ok(count.get())
    }
    fn refresh(s: &Scheduler, now: u64) -> WakePlan {
        cdk_rsx_store::Store::default()
            .read(|scope| Ok(s.refresh(scope, now)))
            .expect("native read scope")
    }
    #[test]
    fn typed_work_dirtiness_and_due_deadline_do_not_block_same_priority() -> Result<()> {
        let s = Scheduler::new(SchedulerSettings::default())?;
        let work = s.register_work(Rc::new(UnpolledWork), false);
        assert_eq!(inline(&s, 0)?, 100);
        work.publish(
            Readiness {
                priority: None,
                deadline: Some(5),
                backlog: 0,
            },
            0,
        );
        assert_eq!(inline(&s, 5)?, 100);
        let control = s.register(Rc::new(UnpolledControl), false);
        assert_eq!(inline(&s, 5)?, 0);
        control.publish(
            Readiness {
                priority: None,
                deadline: Some(10),
                backlog: 0,
            },
            5,
        );
        assert_eq!(inline(&s, 9)?, 100);
        assert_eq!(inline(&s, 10)?, 0);
        control.remove();
        assert_eq!(inline(&s, 10)?, 100);
        Ok(())
    }
    #[test]
    fn publication_churn_keeps_one_dirty_ticket_and_balanced_counts() -> Result<()> {
        let s = Scheduler::new(SchedulerSettings::default())?;
        let work = s.register_work(Rc::new(UnpolledWork), false);
        for _ in 0..10_000 {
            work.publish(Readiness::default(), 0);
            work.changed();
        }
        assert_eq!(s.0.borrow().dirty.len(), 1);
        assert_eq!(s.0.borrow().dirty_counts, [0, 1, 0]);
        work.publish(Readiness::default(), 0);
        refresh(&s, 0);
        assert_eq!(s.0.borrow().dirty.len(), 0);
        work.changed();
        work.remove();
        assert_eq!(s.0.borrow().dirty_counts, [0; 3]);
        assert_eq!(refresh(&s, 0), WakePlan::default());
        Ok(())
    }
    #[test]
    fn capacity_changes_coalesce_and_known_publication_clears_only_its_owner() -> Result<()> {
        struct Probe(Rc<Cell<u32>>);
        impl Driver for Probe {
            fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
                self.0.set(self.0.get() + 1);
                Readiness::default()
            }
            fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
                unreachable!()
            }
        }
        let s = Scheduler::new(SchedulerSettings::default())?;
        let polls = Rc::new(Cell::new(0));
        let a = s.register(Rc::new(Probe(polls.clone())), true);
        let b = s.register(Rc::new(Probe(polls.clone())), true);
        refresh(&s, 0);
        assert_eq!(polls.get(), 2);
        let permits: Vec<_> = (0..4)
            .map(|_| s.acquire(Priority::Interactive, 1).unwrap())
            .collect();
        assert!(s.0.borrow().capacity_dirty);
        assert!(s.0.borrow().dirty.is_empty());
        // Inline work must still defer to unknown Control capacity state.
        assert_eq!(inline(&s, 0)?, 0);
        a.publish(Readiness::default(), 0);
        assert_eq!(s.0.borrow().dirty_counts, [1, 0, 0]);
        assert_eq!(inline(&s, 0)?, 0);
        b.publish(Readiness::default(), 0);
        assert_eq!(inline(&s, 0)?, 100);
        drop(permits);
        refresh(&s, 0);
        assert_eq!(polls.get(), 4);
        assert_eq!(s.stats().callback_units, 0);
        assert_eq!(inline(&s, 0)?, 100);
        Ok(())
    }
