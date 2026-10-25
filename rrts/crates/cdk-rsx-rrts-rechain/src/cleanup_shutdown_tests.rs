
    use super::*;
    struct Commands {
        cleanup: Rc<Cleanup>,
    }
    #[test]
    fn explicit_cleanup_and_scheduler_shutdown_release_the_command_cycle() -> Result<()> {
        with_frame(|_scope| {
            let cleanup = Rc::new(Cleanup::default());
            let scheduler = Scheduler::new(Default::default())?;
            let commands = Rc::new(Commands {
                cleanup: cleanup.clone(),
            });
            let weak = Rc::downgrade(&commands);
            let selector = commands.clone();
            let dispatch = commands.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| {
                    let _ = &selector.cleanup;
                    Ok(None)
                },
                move |_, _| {
                    let _ = &dispatch.cleanup;
                    Ok(Ok::<_, ()>(()))
                },
            );
            drop(commands);
            assert!(weak.upgrade().is_some());
            cleanup.shutdown();
            assert!(
                weak.upgrade().is_some(),
                "scheduler still owns the detached callbacks"
            );
            scheduler.shutdown()?;
            assert!(weak.upgrade().is_none());
            Ok(())
        })
    }
