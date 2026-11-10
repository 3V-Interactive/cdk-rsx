//! Persisted benchmark controls, exact retry evidence and admission counters.
pub mod memory;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use memory::v1::Faults;
pub struct Config {
    memory: Binding<memory::Memory>,
}
pub struct View<'a, A: Access> {
    memory: MemoryView<'a, A, memory::Memory>,
}
impl Config {
    pub fn bind(access: &impl Access, reference: ModuleRef<memory::Memory>) -> Result<Self> {
        let memory = memory::bind(reference);
        {
            let view = memory.view(access);
            drop(view.read()?);
        }
        Ok(Self { memory })
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            memory: self.memory.view(access),
        }
    }
}
impl<A: Access> View<'_, A> {
    pub fn telemetry(&self) -> Result<bool> {
        Ok(self.memory.read()?.endpoint_telemetry)
    }
    pub fn admissions(&self) -> Result<(u64, u64)> {
        Ok(self.memory.read()?.counters)
    }
    pub fn retry_bytes_match(&self) -> Result<bool> {
        Ok(!self.memory.read()?.faults.mismatch)
    }
}
impl View<'_, Scope<'_>> {
    pub fn set_telemetry(&self, enabled: bool) -> Result<()> {
        self.memory.write()?.endpoint_telemetry = enabled;
        Ok(())
    }
    pub fn record_admission(&self, accepted: bool) -> Result<()> {
        let mut data = self.memory.write()?;
        if accepted {
            data.counters.0 += 1
        } else {
            data.counters.1 += 1
        }
        Ok(())
    }
    pub fn reject_next(&self, count: u8) -> Result<()> {
        self.memory.write()?.faults = Faults {
            remaining: count,
            ..Default::default()
        };
        Ok(())
    }
    pub fn should_reject(&self, command: crate::wire::CommandRef<'_>) -> Result<bool> {
        let mut data = self.memory.write()?;
        let faults = &mut data.faults;
        if faults.remaining == 0 && !faults.has_rejected {
            return Ok(false);
        }
        let bytes = cdk_rsx_takt::encode_message(&command).expect("typed fault probe");
        if faults.has_rejected {
            faults.mismatch |= faults.rejected.as_slice() != bytes.as_slice();
            if faults.remaining == 0 {
                faults.has_rejected = false;
                faults.rejected = cdk_rsx_collections::nyxus::Vec::new();
            }
        }
        if faults.remaining == 0 {
            return Ok(false);
        }
        faults.remaining -= 1;
        faults.has_rejected = true;
        faults.rejected = cdk_rsx_collections::nyxus::Vec::from_transient(bytes);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{MemoryKey, Store};
    const KEY: MemoryKey<memory::Memory> = unsafe { MemoryKey::new() };
    fn command(job: u64) -> crate::wire::Command {
        crate::wire::Command {
            kind: crate::wire::Kind::Open,
            run: 1u64.into(),
            job: job.into(),
            units: 5u64.into(),
            topic: vec![],
            metadata: cdk_rsx_rechain::idempotency::Metadata {
                memo: Some(vec![0, 255]),
                created_at_time: Some(10),
                expire_at: Some(20),
            },
        }
    }
    #[test]
    fn reopening_keeps_controls_admission_counts_and_exact_retry_evidence() -> Result<()> {
        let store = Store::default();
        let actor = store.install(&KEY, |cx| Ok(memory::new(cx).unwrap()))?;
        let config = actor.read(|cx, root| Ok(Config::bind(cx, root).unwrap()))?;
        actor.with(|cx, _| {
            let view = config.view(cx);
            view.set_telemetry(true).unwrap();
            view.record_admission(true).unwrap();
            view.record_admission(false).unwrap();
            view.reject_next(2).unwrap();
            assert!(view.should_reject(command(7).as_ref()).unwrap());
            assert!(view.should_reject(command(7).as_ref()).unwrap());
            let data = view.memory.read()?;
            let bytes = &data.faults.rejected;
            let start = bytes.as_ptr() as usize;
            assert!(cdk_rsx_engine_nyxus::contains(start..start + bytes.len()));
            Ok(())
        })?;
        drop(config);
        drop(actor);
        let actor = store.open(&KEY)?;
        let config = actor.read(|cx, root| Ok(Config::bind(cx, root).unwrap()))?;
        actor.read(|cx, _| {
            let view = config.view(cx);
            assert!(view.telemetry().unwrap());
            assert_eq!(view.admissions().unwrap(), (1, 1));
            assert!(view.retry_bytes_match().unwrap());
            Ok(())
        })?;
        actor.with(|cx, _| {
            let view = config.view(cx);
            assert!(!view.should_reject(command(7).as_ref()).unwrap());
            assert!(view.retry_bytes_match().unwrap());
            view.reject_next(1).unwrap();
            assert!(view.should_reject(command(7).as_ref()).unwrap());
            assert!(!view.should_reject(command(8).as_ref()).unwrap());
            assert!(!view.retry_bytes_match().unwrap());
            Ok(())
        })?;
        Ok(())
    }
}
