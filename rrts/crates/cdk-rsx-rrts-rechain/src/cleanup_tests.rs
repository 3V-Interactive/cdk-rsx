
    use super::*;
    #[test]
    fn rejection_backs_off_then_success_drains_through_control_driver() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            let next = Rc::new(Cell::new(Some(0)));
            let attempts = Rc::new(Cell::new(0));
            let ready = next.clone();
            let pending = next.clone();
            let calls = attempts.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| Ok(ready.get()),
                move |_, _| {
                    calls.set(calls.get() + 1);
                    if calls.get() < 3 {
                        Ok(Err(()))
                    } else {
                        pending.set(None);
                        Ok(Ok(()))
                    }
                },
            );
            scheduler.run(scope, || 0, || 0)?;
            assert_eq!(attempts.get(), 1);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(SECOND)
            );
            scheduler.run(scope, || SECOND - 1, || 0)?;
            assert_eq!(attempts.get(), 1);
            scheduler.run(scope, || SECOND, || 0)?;
            assert_eq!(attempts.get(), 2);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), SECOND).deadline,
                Some(3 * SECOND)
            );
            scheduler.run(scope, || 3 * SECOND, || 0)?;
            assert_eq!(attempts.get(), 3);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 3 * SECOND).deadline,
                None
            );
            assert_eq!(scheduler.stats().ready, 0);
            assert!(!cleanup.is_scheduled(&scope.read_only())?);
            Ok(())
        })
    }
    #[test]
    fn changed_is_deferred_and_nonempty_updates_preserve_existing_backoff() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            let scope_active = Rc::new(Cell::new(false));
            let reads = Rc::new(Cell::new(0));
            let check = scope_active.clone();
            let observed = reads.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| {
                    assert!(
                        !check.get(),
                        "expiry selector must not reenter caller scope"
                    );
                    observed.set(observed.get() + 1);
                    Ok(Some(0))
                },
                |_, _| Ok(Err::<(), _>(())),
            );
            scheduler.run(scope, || 0, || 0)?;
            assert!(cleanup.is_scheduled(&scope.read_only())?);
            let reads_before = reads.get();
            scope_active.set(true);
            cleanup.changed(Some(0));
            cleanup.changed(Some(1));
            assert_eq!(reads.get(), reads_before);
            assert_eq!(cleanup.retry.at.get(), Some(SECOND));
            assert_eq!(cleanup.retry.delay.get(), 2 * SECOND);
            scope_active.set(false);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(SECOND)
            );
            Ok(())
        })
    }
    #[test]
    fn unchanged_expiry_does_not_dirty_control_or_block_inline_work() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            cleanup.start(scheduler.clone(), |_| Ok(None), |_, _| Ok(Ok::<(), ()>(())));
            scheduler.refresh(&scope.read_only(), 0);
            cleanup.changed(None);
            let ran = Cell::new(false);
            scheduler.run_inline(
                scope,
                Priority::Interactive,
                || 0,
                || 0,
                || !ran.get(),
                || {
                    ran.set(true);
                    Ok(())
                },
            )?;
            assert!(
                ran.get(),
                "empty cleanup must not interrupt unrelated inline work"
            );
            Ok(())
        })
    }
    #[test]
    fn earlier_later_empty_and_retry_deadlines_remain_exact() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            let expiry = Rc::new(Cell::new(Some(30 * SECOND)));
            let current = expiry.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| Ok(current.get()),
                |_, _| Ok(Err::<(), _>(())),
            );
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(30 * SECOND)
            );
            expiry.set(Some(10 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(10 * SECOND)
            );
            expiry.set(Some(20 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(20 * SECOND)
            );
            scheduler.run(scope, || 20 * SECOND, || 0)?;
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(21 * SECOND)
            );
            expiry.set(Some(5 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(21 * SECOND)
            );
            expiry.set(Some(100 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(100 * SECOND)
            );
            expiry.set(None);
            cleanup.changed(None);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                None
            );
            assert_eq!(cleanup.retry.at.get(), None);
            assert_eq!(cleanup.retry.delay.get(), SECOND);
            expiry.set(Some(20 * SECOND));
            cleanup.changed(expiry.get());
            scheduler.run(scope, || 20 * SECOND, || 0)?;
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(21 * SECOND)
            );
            Ok(())
        })
    }
    #[test]
    fn source_backoff_caps_and_empty_owner_resets_it() {
        let cleanup = Cleanup::default();
        for _ in 0..20 {
            cleanup.retry.rejected(100);
        }
        assert_eq!(cleanup.retry.at.get(), Some(100 + 60 * SECOND));
        assert_eq!(cleanup.retry.delay.get(), 60 * SECOND);
        cleanup.changed(None);
        assert_eq!(cleanup.retry.at.get(), None);
        assert_eq!(cleanup.retry.delay.get(), SECOND);
        cleanup.retry.rejected(100);
        assert_eq!(cleanup.retry.at.get(), Some(100 + SECOND));
    }
    #[test]
    fn due_cleanup_precedes_interactive_work_and_does_not_hide_invariant_failure() -> Result<()> {
        with_frame(|scope| {
            let retry = Rc::new(Retry::default());
            let driver = Pruner {
                next: Box::new(|_| Ok(Some(0))),
                collect: Box::new(|_, _| Err(cdk_rsx_common::Error::Capacity)),
                retry,
            };
            assert_eq!(
                driver.readiness(&scope.read_only(), 0).priority,
                Some(Priority::Control)
            );
            assert_eq!(
                driver.step(scope, Priority::Control, 0),
                Err(cdk_rsx_common::Error::Capacity)
            );
            assert_eq!(driver.retry.at.get(), None);
            Ok(())
        })
    }
