//! Owner-private interior mutability for Nyxus shared maps and trace queues.
//!
//! Unlike a public RefCell, every borrow requires a live root capability. Guards
//! retain the kernel loan token, so forgetting one prevents frame finalization.
//! Only this module can reach the raw RefCell or split its borrow from the token.
pub(crate) use super::current::Cell;
use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_store::{Access, Loan, Scope};
use std::{
    cell::{Ref, RefCell, RefMut},
    ops::{Deref, DerefMut},
};

impl<T: NyxusData> Cell<T> {
    pub(crate) const fn new(value: T) -> Self {
        Self {
            value: RefCell::new(value),
        }
    }

    pub(crate) fn read<'a>(
        &'a self,
        access: &'a impl Access,
    ) -> cdk_rsx_store::Result<Read<'a, T>> {
        let value = self
            .value
            .try_borrow()
            .map_err(|_| cdk_rsx_store::Error::Borrowed)?;
        Ok(Read {
            value,
            _loan: cdk_rsx_store::loan(access),
        })
    }

    pub(crate) fn write<'a>(&'a self, scope: &'a Scope<'_>) -> cdk_rsx_store::Result<Write<'a, T>> {
        let value = self
            .value
            .try_borrow_mut()
            .map_err(|_| cdk_rsx_store::Error::Borrowed)?;
        Ok(Write {
            value,
            _loan: cdk_rsx_store::loan(scope),
        })
    }
}

pub(crate) struct Read<'a, T> {
    value: Ref<'a, T>,
    _loan: Loan<'a>,
}
impl<T> Deref for Read<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

pub(crate) struct Write<'a, T> {
    value: RefMut<'a, T>,
    _loan: Loan<'a>,
}
impl<T> Deref for Write<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T> DerefMut for Write<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

#[cfg(test)]
mod tests {
    use crate::{memory::current as Mem, *};
    use cdk_rsx_collections::nyxus::NyxusData;
    use cdk_rsx_common::PayloadSize;
    use cdk_rsx_store::{ChildSlot, MemoryKey, ModuleMemory, Store};
    thread_local! {
        static OBSERVED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        static DROPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    #[repr(C)]
    #[derive(Clone, NyxusData)]
    struct SizedData {
        value: u64,
        // A test-only read observer of the actual engine node cell. Only the
        // rejected response carries it, so no back-reference is ever saved.
        observe: Mem::StoredOption<Mem::Nodes<SizedData, u32>>,
    }
    unsafe impl PayloadContract for SizedData {
        const CONTRACT: [u8; 32] =
            cdk_rsx_memory_abi::semantic_source("test/pure-size-observer", &[]);
    }
    impl PayloadSize for SizedData {
        fn payload_bytes(&self) -> usize {
            if let Some(nodes) = self.observe.as_ref() {
                // This test lives inside the cell owner and can inspect its
                // private borrow state safely. A held engine row guard would
                // make this real application-size callback fail immediately.
                let saved = nodes
                    .value
                    .try_borrow()
                    .expect("size callback holds no node loan");
                let node = saved.get(&0).unwrap();
                assert_eq!(node.phase, Phase::Calling);
                assert!(
                    node.wake.is_some(),
                    "stored Node remains original until commit"
                );
                assert!(node.task.as_ref().unwrap().reply.is_none());
                OBSERVED.set(OBSERVED.get() + 1);
                if self.value == 7 { 1024 } else { 8 }
            } else {
                8
            }
        }
    }
    impl Drop for SizedData {
        fn drop(&mut self) {
            if let Some(nodes) = self.observe.as_ref() {
                let _saved = nodes
                    .value
                    .try_borrow()
                    .expect("reply Drop holds no node loan");
                DROPPED.set(DROPPED.get() + 1);
            }
        }
    }
    struct Flow;
    impl Definition for Flow {
        type Data = SizedData;
        type Error = u32;
        const ID: &'static str = "test/pure-size";
        const VERSION: u32 = 1;
        const START: u32 = 0;
        fn kind(&self, node: u32) -> NodeKind {
            if node == 0 {
                NodeKind::Remote
            } else {
                NodeKind::Control
            }
        }
        fn step(&self, node: u32, input: &SizedData, _: &Context) -> Step<SizedData, u32> {
            if node != 0 {
                return Step::Succeed(input.clone());
            }
            Step::Remote {
                request: Request {
                    canister: Principal::from_slice(&[1]),
                    caller: Principal::anonymous(),
                    route: "effect".into(),
                    reader_version: 1,
                    args: vec![1].into(),
                    expires_at: None,
                    transport: Transport::NativeUpdate,
                    priority: Priority::Interactive,
                },
                next: Some(1),
            }
        }
    }
    struct Root;
    cdk_rsx_store::module_children! { struct Children {
        runtime: ChildSlot<Mem::RuntimeMemory>,
        workflow: ChildSlot<Mem::Workflow<SizedData,u32>>,
    } }
    const KEY: MemoryKey<Root> = unsafe { MemoryKey::new() };
    const PHYSICAL: cdk_rsx_memory_abi::Physical =
        cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
    unsafe impl ModuleMemory for Root {
        type Data = ();
        type Children = Children;
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source("test/pure-size-root", &[]);
        fn physical_contract() -> [u8; 32] {
            PHYSICAL.digest()
        }
    }
    #[test]
    fn custom_size_and_reply_drop_run_outside_saved_row_loans() -> cdk_rsx_common::Result<()> {
        let store = Store::default();
        let actor = store.install(&KEY, |scope| {
            let root = scope.create(&KEY, ())?;
            let children = root.reference().children(scope, &KEY)?;
            children
                .runtime
                .attach(scope, Mem::RuntimeMemory::create(scope)?)?;
            children
                .workflow
                .attach(scope, Mem::Workflow::create(scope)?)?;
            drop(children);
            Ok(root)
        })?;
        let (runtime, workflow) = actor.read(|scope, root| {
            let children = root.children(scope, &KEY)?;
            Ok((
                children.runtime.reference(scope)?.unwrap(),
                children.workflow.reference(scope)?.unwrap(),
            ))
        })?;
        let runtime = Runtime::bind(
            runtime,
            Default::default(),
            cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?,
        )?;
        let engine = Engine::bind(
            workflow,
            1,
            Settings {
                max_data_bytes: 256,
                ..Default::default()
            },
            runtime.clone(),
        )?;
        let memory = Mem::Workflow::bind(workflow);
        store.with(|scope| {
            Ok((|| -> cdk_rsx_common::Result<()> {
                let engine = engine.view(scope);
                let id = engine
                    .send(
                        &Flow,
                        SizedData {
                            value: 1,
                            observe: None.into(),
                        },
                        0,
                        1,
                    )?
                    .unwrap();
                let Run::Call(ticket) = engine.run_one(&Flow, 0)? else {
                    panic!("native launch");
                };
                let nodes = memory
                    .view(scope)
                    .read()?
                    .executions
                    .get(&id)
                    .unwrap()
                    .nodes
                    .clone();
                let observed = OBSERVED.get();
                assert!(engine.reply(
                    &ticket,
                    Reply::Ok(SizedData {
                        value: 7,
                        observe: Some(nodes).into()
                    }),
                    1
                )?);
                assert_eq!(OBSERVED.get(), observed + 1);
                let blocked = engine.snapshot(id)?.unwrap();
                assert_eq!(
                    blocked.nodes[0].phase,
                    Phase::Blocked(BlockReason::StorageLimit)
                );
                assert!(blocked.nodes[0].uncertain);
                assert!(blocked.nodes[0].wake_at.is_none());
                assert!(engine.deadline()?.is_none());
                assert_eq!(runtime.view(scope).stats()?.logical_calls, 0);
                assert_eq!(runtime.view(scope).stats()?.physical_calls, 1);
                assert!(engine.physical_exit(&ticket)?);
                engine
                    .resolve(
                        ticket.context.key,
                        Known::Ok(SizedData {
                            value: 7,
                            observe: None.into(),
                        }),
                        2,
                    )?
                    .unwrap();
                for _ in 0..4 {
                    engine.run_one(&Flow, 2)?;
                }
                let Status::Succeeded(value) = engine.snapshot(id)?.unwrap().status else {
                    panic!("resolved result");
                };
                assert_eq!(value.value, 7);
                assert_eq!(runtime.view(scope).stats()?.pending, 0);

                // A read loan on history deliberately makes the final write loan
                // fail. The newly allocated reply payload still drops outside the
                // State/Nodes guards, even though the edit closure never executes.
                engine.configure_tracing(true)?;
                let id = engine
                    .send(
                        &Flow,
                        SizedData {
                            value: 1,
                            observe: None.into(),
                        },
                        3,
                        1,
                    )?
                    .unwrap();
                let Run::Call(ticket) = engine.run_one(&Flow, 3)? else {
                    panic!("second native launch");
                };
                let (nodes, history) = {
                    let state = memory.view(scope).read()?;
                    let execution = state.executions.get(&id).unwrap();
                    (
                        execution.nodes.clone(),
                        execution.history.as_ref().unwrap().clone(),
                    )
                };
                let held = history.read(scope)?;
                let dropped = DROPPED.get();
                let error = engine.reply(
                    &ticket,
                    Reply::Ok(SizedData {
                        value: 8,
                        observe: Some(nodes).into(),
                    }),
                    4,
                );
                assert!(matches!(
                    error,
                    Err(cdk_rsx_common::Error::Memory(
                        cdk_rsx_store::Error::Borrowed
                    ))
                ));
                assert_eq!(DROPPED.get(), dropped + 1);
                drop(held);
                // In production this error traps the IC callback and rolls back its
                // earlier accounting; this native test qualifies Drop ordering only.
                Ok(())
            })())
        })??;
        Ok(())
    }
}
