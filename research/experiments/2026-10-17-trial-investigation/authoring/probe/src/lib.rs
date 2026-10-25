//! Compile-only authoring recipe. This is not an application or a runtime test.
#![allow(dead_code)]

pub mod child;
pub mod directory;
pub mod root;

pub struct Authorization;
impl Authorization {
    pub fn allowed(&self) -> bool {
        true
    }
}

#[cfg(feature = "principal-field")]
#[derive(cdk_rsx_store::Persistent)]
pub struct Account {
    owner: candid::Principal,
}

#[cfg(feature = "bad-lifecycle")]
fn sibling_lifecycle<M: cdk_rsx_store::Memory>(
    store: &mut cdk_rsx_store::Store<M>,
) -> cdk_rsx_store::Result<()> {
    root::__cdk_rsx_actor::upgrade(store)?;
    Ok(())
}
