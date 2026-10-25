//! Persisted benchmark controls, exact retry evidence and admission counters.
pub mod memory;
use memory::v1::Faults;
use cdk_rsx_common::Result;
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    hylix::binding::{Memory as Binding, MemoryView},
};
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
        cdk_rsx_common::hylix::replace(&mut self.memory.write()?.faults, Faults {
            remaining: count,
            ..Default::default()
        });
        Ok(())
    }
    pub fn should_reject(&self, command: &crate::wire::Command) -> Result<bool> {
        let mut data = self.memory.write()?;
        let faults = &mut data.faults;
        if faults.remaining == 0 && !faults.has_rejected {
            return Ok(false);
        }
        let bytes = cdk_rsx_takt::encode_message(command).expect("typed fault probe");
        if faults.has_rejected {
            faults.mismatch |= faults.rejected.to_transient().as_slice() != bytes.as_slice();
            if faults.remaining == 0 {
                faults.has_rejected = false;
                cdk_rsx_common::hylix::replace(&mut faults.rejected, cdk_rsx_common::hylix::Vec::new());
            }
        }
        if faults.remaining == 0 {
            return Ok(false);
        }
        faults.remaining -= 1;
        faults.has_rejected = true;
        cdk_rsx_common::hylix::replace(&mut faults.rejected, cdk_rsx_common::hylix::Vec::from_transient(bytes));
        Ok(true)
    }
}

#[cfg(test)]
#[path="mod_tests.rs"]
mod tests;
