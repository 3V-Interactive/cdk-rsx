//! Includes the actual scheduler, priorities, settings and profiler sources.
#![allow(unused_imports)]
#[path = "../../../2026-10-20-minimal-runtime/prototype/crates/srrt-reactor/src/settings.rs"]
mod settings;
pub use settings::{Address, CompletionKind, SchedulerSettings};
pub mod wire;
#[path = "../../../2026-10-20-minimal-runtime/prototype/crates/srrt-reactor/src/profile.rs"]
pub mod profile;
#[path = "../../../2026-10-20-minimal-runtime/prototype/crates/srrt-reactor/src/scheduler.rs"]
pub mod scheduler;

#[cfg(test)]
mod scoped_turn {
    use super::{scheduler::*, wire::*, *};
    use srrt_store::{binding::Memory, *};
    use std::{cell::Cell, rc::Rc};
    struct Counter;
    const KEY: MemoryKey<Counter> = unsafe { MemoryKey::new() };
    // Symbolic ABI tags isolate frame behavior, not target representation.
    unsafe impl ModuleMemory for Counter {
        type Data = u64;
        type Children = ();
        const CONTRACT: [u8; 32] = [1; 32];
        fn physical_contract() -> [u8; 32] { [2; 32] }
    }
    struct SavedCounter { memory: Memory<Counter>, seen: Cell<usize> }
    impl Driver for SavedCounter {
        fn readiness(&self, scope: &ReadScope<'_>, _: u64) -> Readiness {
            let view = self.memory.view(scope);
            let value = *view.read().unwrap();
            Readiness {
                priority: (value < 97).then_some(Priority::Interactive),
                deadline: None,
                backlog: 97 - value,
            }
        }
        fn step(&self, scope: &Scope<'_>, _: Priority, now: u64) -> srrt_common::Result<Step> {
            *self.memory.view(scope).write()? += 1;
            self.seen.set(self.seen.get() + 1);
            Ok(Step::done(self.readiness(&scope.read_only(), now)))
        }
    }
    #[test]
    fn complete_turn_reuses_one_frame_and_preserves_native_updates() {
        let actor = Image::default().install(&KEY, |scope| scope.create(&KEY, 0)).unwrap();
        let scheduler = Scheduler::new(SchedulerSettings::default()).unwrap();
        let driver = Rc::new(SavedCounter { memory: Memory::bind(actor.root(), &KEY), seen: Cell::new(0) });
        let _lease = scheduler.register(driver.clone(), false);
        actor.with(|scope, _| {
            let plan = scheduler.run(scope, || 0, || 0).unwrap();
            assert!(!plan.immediate);
            Ok(())
        }).unwrap();
        assert_eq!(driver.seen.get(), 97);
        assert_eq!(scheduler.stats().steps, 97);
        actor.read(|scope, root| { assert_eq!(*root.read(scope, &KEY)?, 97); Ok(()) }).unwrap();
        // A later message can use a new frame after the complete turn releases it.
        actor.with(|scope, root| { *root.write(scope, &KEY)? += 1; Ok(()) }).unwrap();
    }
}
