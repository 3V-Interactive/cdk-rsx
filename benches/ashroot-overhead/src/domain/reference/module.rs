use super::{
    storage::{Resources, Stored},
    tables::{IndexState, Spec, State},
};
use cdk_rsx_ashroot::Result;
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope};

#[cfg(not(feature = "hylix"))]
#[cdk_rsx_store::memory(owner=crate::domain::implementation,data=State<R,I>,children=(),dependencies=[S::POLICY])]
pub struct Table<S: Spec, R: Stored, I: IndexState>;
#[cfg(feature = "hylix")]
#[cdk_rsx_store::memory(owner=crate::domain::implementation,data=State<R,I>,children=(),hylix,dependencies=[S::POLICY])]
pub struct Table<S: Spec, R: Stored, I: IndexState>;

pub fn create<'s, S: Spec, R: Stored, I: IndexState>(
    scope: &Scope<'s>,
    resources: &Resources,
) -> Result<Detached<'s, Table<S, R, I>>> {
    let state = State::<R, I>::new(resources)?;
    #[cfg(not(feature = "hylix"))]
    {
        Ok(scope.create(&Table::<S, R, I>::KEY, state)?)
    }
    #[cfg(feature = "hylix")]
    {
        Ok(cdk_rsx_store::hylix::create(
            scope,
            &Table::<S, R, I>::KEY,
            state,
        )?)
    }
}
pub fn read<S: Spec, R: Stored, I: IndexState, T>(
    reference: ModuleRef<Table<S, R, I>>,
    access: &impl Access,
    run: impl FnOnce(&State<R, I>) -> Result<T>,
) -> Result<T> {
    #[cfg(not(feature = "hylix"))]
    {
        let data = reference.read(access, &Table::<S, R, I>::KEY)?;
        run(&data)
    }
    #[cfg(feature = "hylix")]
    {
        let data = cdk_rsx_store::hylix::read(reference, access, &Table::<S, R, I>::KEY)?;
        run(&data)
    }
}
pub fn write<S: Spec, R: Stored, I: IndexState, T>(
    reference: ModuleRef<Table<S, R, I>>,
    scope: &Scope<'_>,
    run: impl FnOnce(&mut State<R, I>) -> Result<T>,
) -> Result<T> {
    #[cfg(not(feature = "hylix"))]
    {
        let mut data = reference.write(scope, &Table::<S, R, I>::KEY)?;
        run(&mut data)
    }
    #[cfg(feature = "hylix")]
    {
        let mut data = cdk_rsx_store::hylix::write(reference, scope, &Table::<S, R, I>::KEY)?;
        run(&mut data)
    }
}
