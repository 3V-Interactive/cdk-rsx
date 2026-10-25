//! Test-only raw API probe. This is not an ordinary service authoring example.
pub mod root;

#[cfg(target_arch = "wasm64")]
mod raw {
    use crate::root::memory::v1::Memory;
    use cdk_rsx_store::module::Module;
    use cdk_rsx_store::object::Object;
    use cdk_rsx_store::{ResourceId, Result, StoreRead, StoreWrite};

    pub fn module(store: &cdk_rsx::Store<cdk_rsx::CanisterMemory>) -> Module<Memory> {
        cdk_rsx::checked(Module::open(store))
    }

    pub fn anchor(store: &cdk_rsx::Store<cdk_rsx::CanisterMemory>) -> ResourceId {
        cdk_rsx::checked(store.find_resource(module(store).owner(), 0x4d4f444c, 0x434154414c4f4733))
            .unwrap()
    }

    // Module installation creates its root Object last. Resolve this alias
    // before constructing more Objects: find_resource selects the kind head.
    pub fn initial_alias(store: &cdk_rsx::Store<cdk_rsx::CanisterMemory>) -> Object<Memory> {
        let id = cdk_rsx::checked(store.find_resource(
            module(store).owner(),
            Object::<Memory>::KIND,
            cdk_rsx_store::codec::object::schema::<Memory>(),
        ))
        .unwrap();
        Object::from_resource(id)
    }

    pub fn stale_root() {
        cdk_rsx::with_store(|store| {
            let root = module(store);
            let alias = initial_alias(store);
            cdk_rsx::checked(root.update(store, |write, outer| {
                alias.edit(write, |inner| {
                    inner.a = 1;
                    Ok(())
                })?;
                assert_eq!(alias.get(write)?.a, 1);
                outer.stable.set(write, 77)?;
                outer.b = 2;
                Ok(())
            }));
        });
    }

    pub fn stale_child() {
        cdk_rsx::with_store(|store| {
            let root = module(store);
            cdk_rsx::checked(root.update(store, |write, memory| {
                memory.child.update(write, |write, outer| {
                    memory.child.update(write, |_, inner| {
                        inner.a = 1;
                        Ok(())
                    })?;
                    assert_eq!(memory.child.get(write)?.a, 1);
                    memory.stable.set(write, 77)?;
                    outer.b = 2;
                    Ok(())
                })
            }));
        });
    }

    pub fn unchanged() {
        cdk_rsx::with_store(|store| {
            let root = module(store);
            let alias = initial_alias(store);
            cdk_rsx::checked(root.update(store, |write, memory| {
                alias.edit(write, |inner| {
                    inner.a += 1;
                    Ok(())
                })?;
                memory.child.update(write, |write, _| {
                    memory.child.update(write, |_, inner| {
                        inner.a += 1;
                        Ok(())
                    })
                })?;
                memory.stable.set(write, 77)
            }));
        });
    }

    pub fn constructors() {
        cdk_rsx::with_store(|store| {
            let root = module(store);
            let alias = initial_alias(store);
            cdk_rsx::checked(root.update(store, |write, memory| {
                let _temporary_parent = Object::new(write, alias)?;
                memory.child_alias = Some(memory.child.update(write, |write, child| {
                    let parent = Object::new(write, memory.child)?;
                    child.b += 2;
                    Ok(parent)
                })?);
                memory.b += 2;
                Ok(())
            }));
            cdk_rsx::checked(root.read(store, |read, memory| {
                assert_eq!(memory.child_alias.unwrap().get(read)?, memory.child);
                assert_eq!(read.inbound_refs(memory.child.resource())?, 2);
                Ok(())
            }));
        });
    }

    pub fn touch() {
        cdk_rsx::with_store(|store| {
            let root = module(store);
            cdk_rsx::checked(root.update(store, |write, memory| {
                memory.a += 1;
                memory.child.update(write, |_, child| {
                    child.a += 1;
                    Ok(())
                })
            }));
        });
    }

    pub fn temporary() {
        cdk_rsx::with_store(|store| {
            let owner = module(store).owner();
            let anchor = anchor(store);
            cdk_rsx::checked(store.write(owner, |write| {
                let temporary = write.create(0x70726f62, 1)?;
                write.retain(temporary, anchor)?;
                write.retain(temporary, anchor)
            }));
        });
    }

    pub fn reclaim() -> bool {
        cdk_rsx::with_store(|store| {
            let owner = module(store).owner();
            cdk_rsx::checked(store.reclaim(owner, 1)).pending
        })
    }

    pub fn retire_anchor() {
        cdk_rsx::with_store(|store| {
            let owner = module(store).owner();
            let anchor = anchor(store);
            cdk_rsx::checked(store.write(owner, |write| write.retire(anchor)));
        });
    }

    pub fn state() -> Vec<u64> {
        cdk_rsx::read_store(|store| {
            let root = module(store);
            let anchor = anchor(store);
            cdk_rsx::checked(root.read(store, |read, memory| -> Result<_> {
                let child = memory.child.get(read)?;
                Ok(vec![
                    memory.a,
                    memory.b,
                    child.a,
                    child.b,
                    memory.stable.get(read)?,
                    store.stats()?.retired_resources,
                    read.inbound_refs(anchor)?,
                ])
            }))
        })
    }
}

#[cdk_rsx::update]
fn stale_root() {
    #[cfg(target_arch = "wasm64")]
    raw::stale_root();
}

#[cdk_rsx::update]
fn stale_child() {
    #[cfg(target_arch = "wasm64")]
    raw::stale_child();
}

#[cdk_rsx::update]
fn nested_unchanged() {
    #[cfg(target_arch = "wasm64")]
    raw::unchanged();
}

#[cdk_rsx::update]
fn metadata_only_constructors() {
    #[cfg(target_arch = "wasm64")]
    raw::constructors();
}

#[cdk_rsx::update]
fn touch_after_cleanup() {
    #[cfg(target_arch = "wasm64")]
    raw::touch();
}

#[cdk_rsx::update]
fn temporary_retaining_anchor() {
    #[cfg(target_arch = "wasm64")]
    raw::temporary();
}

#[cdk_rsx::update]
fn reclaim_one() -> bool {
    #[cfg(target_arch = "wasm64")]
    return raw::reclaim();
    #[cfg(not(target_arch = "wasm64"))]
    unreachable!("IC fixture");
}

#[cdk_rsx::update]
fn retire_anchor() {
    #[cfg(target_arch = "wasm64")]
    raw::retire_anchor();
}

#[cdk_rsx::query]
fn state() -> Vec<u64> {
    #[cfg(target_arch = "wasm64")]
    return raw::state();
    #[cfg(not(target_arch = "wasm64"))]
    unreachable!("IC fixture");
}

#[cdk_rsx::query]
fn executable_revision() -> u64 {
    1
}
