use cdk_rsx_store::{Bindings, binding::Access};

#[derive(Bindings)]
pub struct Echo {}

impl<A: Access> EchoView<'_, A> {
    pub fn echo<T>(&self, request: T) -> T {
        request
    }
}
