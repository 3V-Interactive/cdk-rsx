//! Frame-buffering probes kept within the owner of the private record fields.
use super::{Mem, Records, View, memory};
use cdk_rsx_collections::hylix::{self, Cell, Shared};
use cdk_rsx_store::{Result, Scope};

impl View<'_, Scope<'_>> {
    pub(crate) fn projected_edits(&self, count: u64) -> Result<u64> {
        assert!(count <= 10_000);
        let before = *self.memory.field(Mem::Data::FIELDS.edits).read()?;
        for step in 0..count {
            *self.memory.field(Mem::Data::FIELDS.edits).write()? += 1;
            assert_eq!(self.memory.read()?.edits, before + step + 1);
        }
        Ok(*self.memory.field(Mem::Data::FIELDS.edits).read()?)
    }

    pub(crate) fn forget_module_guard(&self) -> Result<()> {
        let mut edit = self.memory.field(Mem::Data::FIELDS.edits).write()?;
        *edit += 999;
        core::mem::forget(edit);
        Ok(())
    }

    /// The two returned actual sharing edges live only on the endpoint stack,
    /// until the next synchronous frame checks and retires them. No guard or
    /// reference leaves this frame and no owner survives the endpoint.
    pub(crate) fn retire_buffered_temporary(
        &self,
    ) -> Result<(Shared<Cell<u64>>, Shared<Cell<u64>>)> {
        let scope = self.memory.scope();
        let temporary = memory::new(scope)?;
        let records = Records::bind(temporary.reference());
        let mut data = records.view(scope).memory.write()?;
        let original = data.watch.share();
        let next = Shared::new(Cell::new(73));
        let replacement = next.share();
        hylix::replace(&mut data.watch, next);
        drop(data);
        // The unconsumed ticket retires the current buffered owner at frame
        // finalization. Reloading its old stable bytes would retire original
        // twice and leak replacement, which the next frame detects.
        Ok((original, replacement))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projected_work_and_current_owner_retirement_are_observable_after_frame_end() -> Result<()> {
        let arena = cdk_rsx_engine_hylix::Arena::format(
            cdk_rsx_platform::memory::VecMemory::new(),
            [53; 32],
        )
        .unwrap();
        let store = cdk_rsx_store::Store::default().with_hylix(arena)?;
        let actor = store.install(&Mem::KEY, memory::new)?;
        let records = Records::bind(actor.root());
        assert_eq!(
            actor.with(|scope, _| records.view(scope).projected_edits(1_000))?,
            1_000
        );
        let (original, replacement) =
            actor.with(|scope, _| records.view(scope).retire_buffered_temporary())?;
        actor.with(|_, _| {
            assert_eq!(
                (original.strong_count(), replacement.strong_count()),
                (1, 1)
            );
            assert_eq!(*original.read().read(), 0);
            assert_eq!(*replacement.read().read(), 73);
            hylix::retire(original);
            hylix::retire(replacement);
            Ok(())
        })?;
        assert_eq!(
            actor.read(|scope, _| records.view(scope).summary())?.edits,
            1_000
        );
        Ok(())
    }
}
