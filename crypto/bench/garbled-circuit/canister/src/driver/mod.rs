pub mod memory;
use crate::{
    api,
    fixture::{Fixture, instructions},
};
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
use std::cell::RefCell;

#[derive(Default)]
pub(crate) struct Driver {
    next_id: u64,
    fixture: Option<(u64, Fixture)>,
}
#[cdk_rsx::service(memory=Mem,view=View)]
pub(crate) struct Bench {
    driver: RefCell<Driver>,
}
impl<A: Access> View<'_, A> {
    pub(crate) fn footprint(&self) -> Result<api::Footprint> {
        #[cfg(target_family = "wasm")]
        let (capacity, pages, runtime, store, control) = {
            let p = cdk_rsx_platform::shared_page_stats();
            (
                Some(p.committed_pages as u64 * 65536),
                Some(p.committed_pages as u64),
                Some(p.runtime_pages as u64),
                Some(p.store_pages as u64),
                Some(p.control_pages as u64),
            )
        };
        #[cfg(not(target_family = "wasm"))]
        let (capacity, pages, runtime, store, control) = (None, None, None, None, None);
        Ok(api::Footprint {
            active_fixture: self.service.driver.borrow().fixture.is_some(),
            instrumentation: cfg!(feature = "instrumentation"),
            heap_capacity_bytes: capacity,
            wasm_pages: pages,
            runtime_pages: runtime,
            store_pages: store,
            control_pages: control,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn clear(&self) -> Result<()> {
        self.service.driver.borrow_mut().fixture = None;
        Ok(())
    }
    pub(crate) fn setup(
        &self,
        case_id: &str,
        batch: u16,
        prg_bytes: u32,
        seed: u64,
    ) -> Result<api::Setup> {
        let start = instructions();
        let mut driver = self.service.driver.borrow_mut();
        let mut reply = api::Setup {
            ok: false,
            error: String::new(),
            fixture_id: 0,
            batch,
            prg_bytes,
            prepare_instructions: 0,
        };
        if driver.fixture.is_some() {
            reply.error = "clear the previous fixture before staging".into();
        } else {
            match Fixture::new(case_id, batch, prg_bytes, seed) {
                Err(error) => reply.error = error,
                Ok(fixture) => {
                    driver.next_id = driver.next_id.checked_add(1).expect("fixture ID exhausted");
                    reply.fixture_id = driver.next_id;
                    driver.fixture = Some((reply.fixture_id, fixture));
                    reply.ok = true;
                }
            }
        }
        reply.prepare_instructions = instructions().saturating_sub(start);
        Ok(reply)
    }
    pub(crate) fn run(&self, fixture_id: u64, control: bool, entered: u64) -> Result<api::Report> {
        let mut driver = self.service.driver.borrow_mut();
        let Some((id, fixture)) = driver.fixture.as_mut() else {
            return Ok(crate::fixture::failed(control, "no staged fixture"));
        };
        if *id != fixture_id {
            return Ok(crate::fixture::failed(control, "stale fixture ID"));
        }
        Ok(fixture.run(control, entered))
    }
}
