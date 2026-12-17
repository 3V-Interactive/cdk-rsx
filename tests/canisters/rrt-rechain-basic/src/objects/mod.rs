pub mod memory;
pub mod selectors;
use crate::api::{Action, Error};
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{Commit, CommitToken, Prepare};
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use memory::current as Mem;
pub struct Objects {
    memory: Binding<Mem::Memory>,
}
impl Objects {
    pub fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: Mem::bind(reference),
        }
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            memory: self.memory.view(access),
        }
    }
}
pub struct View<'a, A: Access> {
    memory: MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> Copy for View<'_, A> {}
impl<A: Access> Clone for View<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
pub(super) fn key(bytes: &[u8]) -> Option<[u8; 17]> {
    if bytes.len() > 17 {
        return None;
    }
    let mut key = [0; 17];
    key[..bytes.len()].copy_from_slice(bytes);
    Some(key)
}
impl<A: Access> Prepare<Action, CommitToken> for View<'_, A> {
    type Plan = Option<([u8; 17], String)>;
    type Error = Error;
    fn prepare(&self, action: &Action) -> Result<core::result::Result<Self::Plan, Error>> {
        let Action::Create { id, name } = action else {
            return Ok(Ok(None));
        };
        if name.is_empty() {
            return Ok(Err(Error::EmptyName));
        }
        let Some(key) = key(id.as_le_bytes()) else {
            return Ok(Err(Error::Dcid(cdk_rsx_dcid::Error::Overflow)));
        };
        if self.memory.read()?.objects.contains_key(&key) {
            return Ok(Err(Error::ObjectAlreadyExists(id.clone())));
        }
        Ok(Ok(Some((key, name.clone()))))
    }
}
impl Commit<Action, CommitToken> for View<'_, Scope<'_>> {
    fn commit(&self, plan: Self::Plan, token: &CommitToken) -> Result<()> {
        if let Some((key, name)) = plan {
            self.memory.write()?.objects.insert(
                key,
                Mem::Object {
                    block_id: token.block(),
                    name: cdk_rsx_collections::nyxus::SharedString::from(name),
                },
            );
        }
        Ok(())
    }
}
