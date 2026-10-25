#[cdk_rsx::root(bindings=Root,bind=Root::bind,runtime=||crate::root::with(|app|app.probe().recover(cdk_rsx::api::time())),init=|tx,(fail,):(bool,)|memory::current::new(tx,fail))]
pub mod memory;
use cdk_rsx_store::{Bindings, Result, module::Module};
use cdk_rsx_takt::{Engine, Runtime};
use std::rc::Rc;
#[derive(Bindings)]
pub struct Root { pub probe: crate::probe::Probe }
impl Root {
    fn bind(_: Module<memory::current::Memory>, saved: &memory::current::Memory) -> Result<Self> {
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
        let runtime = Rc::new(Runtime::new(saved.runtime, scheduler));
        Ok(Self { probe: crate::probe::Probe::new(Engine::bind(saved.engine, runtime), saved.fail) })
    }
}
