//! Root attachments, one Hylix provider and transient service wiring only.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

use crate::{
    heap::{self, Heap},
    stable::{self, Stable},
};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

const HYLIX_CONTRACT: [u8; 32] = [0x76; 32];

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    heap: Heap,
    #[service]
    stable: Stable,
}

impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .heap
                .attach(scope, heap::memory::new(scope)?)?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .stable
                .attach(scope, stable::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let (heap, stable) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            Ok((
                Heap::bind(children.heap.reference(scope)?.ok_or(Error::NotInstalled)?),
                Stable::bind(
                    children
                        .stable
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                ),
            ))
        })?;
        Ok(Self::new(actor, heap, stable))
    }
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = {
        let store = Store::initialize()?;
        // SAFETY: this root owns one stable provider, dropped during generated
        // teardown before a successor acquires the same physical domain.
        let physical = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        store.with_hylix(
            cdk_rsx_engine_hylix::Arena::format(physical, HYLIX_CONTRACT)
                .map_err(|_| Error::Hylix)?,
        )?
    };
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default().with_hylix(
        cdk_rsx_engine_hylix::Arena::format(
            cdk_rsx_platform::memory::VecMemory::new(),
            HYLIX_CONTRACT,
        )
        .map_err(|_| Error::Hylix)?,
    )?;
    save(App::install(&store)?);
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: canonical startup admitted this exact retained catalog and
        // old-code teardown released its only previous Hylix provider.
        let store = unsafe { Store::reopen() }?;
        let physical = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        let store = store.with_hylix(
            cdk_rsx_engine_hylix::Arena::open(physical, HYLIX_CONTRACT)
                .map_err(|_| Error::Hylix)?,
        )?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::ReadReq;
    use cdk_rsx_collections::nyxus;

    #[test]
    fn private_children_replace_verify_and_remove_full_payloads() {
        install(()).unwrap();
        for size in [0_usize, 32, 4096, 32768, 262144, 1048576] {
            let body: Vec<u8> = (0..size)
                .map(|i| (i * 17 + (i >> 8) * 29 + 3) as u8)
                .collect();
            with(|app| app.heap().put(7, nyxus::Vec::from_transient(body.clone())));
            with(|app| {
                app.stable().put_reader(7, body.len(), |at, out| {
                    out.copy_from_slice(&body[at..at + out.len()]);
                    Ok(())
                })
            });
            for start in (0..size.max(1)).step_by(65536) {
                let count = size.saturating_sub(start).min(65536);
                let request = ReadReq {
                    request_id: 7,
                    start: start as u32,
                    len: count as u32,
                };
                let heap = read(|app| app.heap().read(request.clone()));
                let stable = read(|app| app.stable().read(request));
                assert!(heap.found && stable.found);
                assert_eq!(heap.data, body[start..start + count]);
                assert_eq!(stable, heap);
            }
        }
        assert!(with(|app| app.heap().delete(7)));
        assert!(with(|app| app.stable().delete(7)));
        assert!(!with(|app| app.heap().delete(7)));
        assert!(!with(|app| app.stable().delete(7)));
    }
}
