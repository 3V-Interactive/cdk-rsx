use crate::*;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};

/// Closed owning-attachment group. Unlike NyxusData it is never mutably
/// projected from a module cell. Each field's API needs a real write Scope.
///
/// # Safety
/// Implementations must contain only closed attachment containers/groups,
/// expose no mutable owner storage, bind all fields to exactly this owner, and
/// drop every remaining attachment through the active frame. Use module_children!.
/// Safe code cannot bind a transient ownership container to a public identity:
/// ```compile_fail
/// use cdk_rsx_store::{Identity, ModuleChildren};
/// fn spoof<T: ModuleChildren>(children: &T, public_id: Identity) {
///     children.bind_owner(public_id).unwrap();
/// }
/// ```
/// Owning slots cannot hide inside ordinary mutable Data:
/// ```compile_fail
/// use cdk_rsx_store::{ChildSlot, ModuleMemory, NyxusData};
/// fn hidden_owner<M: ModuleMemory>() {
///     fn data<T: NyxusData>() {}
///     data::<ChildSlot<M>>();
/// }
/// ```
pub unsafe trait ModuleChildren: Default + 'static {
    /// # Safety
    /// Only the kernel may bind this group, in its allocated retained cell.
    /// The group may never subsequently move out through application code.
    unsafe fn bind_owner(&self, owner: Identity) -> Result<()>;
}
unsafe impl ModuleChildren for () {
    unsafe fn bind_owner(&self, _: Identity) -> Result<()> {
        Ok(())
    }
}

fn bind(owner: &Cell<Identity>, identity: Identity) -> Result<()> {
    let saved = owner.get();
    if !saved.is_none() && saved != identity {
        return Err(Error::WrongOwner);
    }
    owner.set(identity);
    Ok(())
}
fn owner(owner: &Cell<Identity>, scope: &Scope<'_>) -> Result<Identity> {
    let identity = owner.get();
    if identity.is_none() {
        return Err(Error::UnboundChildren);
    }
    scope.cx.store.slot(identity)?;
    Ok(identity)
}

/// One owning child field. All storage is private and no mutable projection is
/// exposed. It deliberately does not implement NyxusData, Clone or Copy.
#[repr(C)]
pub struct ChildSlot<M: ModuleMemory> {
    owner: Cell<Identity>,
    child: RefCell<Identity>,
    marker: PhantomData<fn() -> M>,
}
impl<M: ModuleMemory> Default for ChildSlot<M> {
    fn default() -> Self {
        Self {
            owner: Cell::new(Identity::NONE),
            child: RefCell::new(Identity::NONE),
            marker: PhantomData,
        }
    }
}
// SAFETY: ChildSlot's first type argument is precisely its owning child type.
unsafe impl<M: ModuleMemory> cdk_rsx_memory_abi::CatalogSlot for ChildSlot<M> {}
unsafe impl<M: ModuleMemory> ModuleChildren for ChildSlot<M> {
    unsafe fn bind_owner(&self, identity: Identity) -> Result<()> {
        bind(&self.owner, identity)
    }
}
impl<M: ModuleMemory> ChildSlot<M> {
    pub fn reference(&self, access: &impl Access) -> Result<Option<ModuleRef<M>>> {
        let cx = scope::context(access);
        let id = *self.child.try_borrow().map_err(|_| Error::Borrowed)?;
        if id.is_none() {
            Ok(None)
        } else {
            cx.store.bind(id).map(Some)
        }
    }
    pub fn attach<'s>(
        &self,
        scope: &Scope<'s>,
        child: Detached<'s, M>,
    ) -> Result<Option<Detached<'s, M>>> {
        let parent = owner(&self.owner, scope)?;
        let mut stored = self.child.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        // Ancestor/capability checks happen before detaching the old child.
        let id = scope.cx.attach(parent, child)?;
        let old = std::mem::replace(&mut *stored, id);
        if old.is_none() {
            Ok(None)
        } else {
            scope.cx.detach::<M>(parent, old).map(Some)
        }
    }
    pub fn take<'s>(&self, scope: &Scope<'s>) -> Result<Option<Detached<'s, M>>> {
        let parent = owner(&self.owner, scope)?;
        let mut stored = self.child.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        let id = *stored;
        if id.is_none() {
            return Ok(None);
        }
        let child = scope.cx.detach::<M>(parent, id)?;
        *stored = Identity::NONE;
        Ok(Some(child))
    }
    pub fn clear(&self, scope: &Scope<'_>) -> Result<()> {
        self.take(scope).map(|_| ())
    }
}
impl<M: ModuleMemory> Drop for ChildSlot<M> {
    fn drop(&mut self) {
        let id = std::mem::replace(self.child.get_mut(), Identity::NONE);
        if !id.is_none() {
            scope::retiring::<M>(self.owner.get(), id);
        }
    }
}

/// An owning child map. Native tree algorithms stay direct; only attaching or
/// detaching a module touches its parent link and the frame's orphan list.
#[repr(C)]
pub struct ChildMap<K: NyxusData + Ord, M: ModuleMemory> {
    owner: Cell<Identity>,
    entries: RefCell<BTreeMap<K, Identity, Nyxus>>,
    marker: PhantomData<fn() -> M>,
}
impl<K: NyxusData + Ord, M: ModuleMemory> Default for ChildMap<K, M> {
    fn default() -> Self {
        Self {
            owner: Cell::new(Identity::NONE),
            entries: RefCell::new(BTreeMap::new_in(Nyxus)),
            marker: PhantomData,
        }
    }
}
// SAFETY: ChildMap's second type argument is precisely its owning child type.
unsafe impl<K: NyxusData + Ord, M: ModuleMemory> cdk_rsx_memory_abi::CatalogMap for ChildMap<K, M> {}
unsafe impl<K: NyxusData + Ord, M: ModuleMemory> ModuleChildren for ChildMap<K, M> {
    unsafe fn bind_owner(&self, identity: Identity) -> Result<()> {
        bind(&self.owner, identity)
    }
}
impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M> {
    pub fn len(&self) -> usize {
        self.entries.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn reference<Q: ?Sized + Ord>(
        &self,
        access: &impl Access,
        key: &Q,
    ) -> Result<Option<ModuleRef<M>>>
    where
        K: std::borrow::Borrow<Q>,
    {
        let cx = scope::context(access);
        self.entries
            .try_borrow()
            .map_err(|_| Error::Borrowed)?
            .get(key)
            .copied()
            .map(|id| cx.store.bind(id))
            .transpose()
    }
    /// Snapshot ordered keys without exposing or retaining child attachments.
    /// The returned Vec uses transient Global storage; each key follows its
    /// ordinary Clone implementation. No module identity or owner loan escapes.
    pub fn keys(&self) -> Result<std::vec::Vec<K>>
    where
        K: Clone,
    {
        Ok(self
            .entries
            .try_borrow()
            .map_err(|_| Error::Borrowed)?
            .keys()
            .cloned()
            .collect())
    }
    pub fn attach<'s>(
        &self,
        scope: &Scope<'s>,
        key: K,
        child: Detached<'s, M>,
    ) -> Result<Option<Detached<'s, M>>> {
        let parent = owner(&self.owner, scope)?;
        let mut entries = self.entries.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        let id = scope.cx.attach(parent, child)?;
        let old = entries.insert(key, id);
        old.map(|old| scope.cx.detach::<M>(parent, old)).transpose()
    }
    pub fn take<'s, Q: ?Sized + Ord>(
        &self,
        scope: &Scope<'s>,
        key: &Q,
    ) -> Result<Option<Detached<'s, M>>>
    where
        K: std::borrow::Borrow<Q>,
    {
        let parent = owner(&self.owner, scope)?;
        let mut entries = self.entries.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        let Some(id) = entries.get(key).copied() else {
            return Ok(None);
        };
        let child = scope.cx.detach::<M>(parent, id)?;
        entries.remove(key);
        Ok(Some(child))
    }
    pub fn take_first<'s>(&self, scope: &Scope<'s>) -> Result<Option<(K, Detached<'s, M>)>> {
        let parent = owner(&self.owner, scope)?;
        let mut entries = self.entries.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        let Some((key, id)) = entries.pop_first() else {
            return Ok(None);
        };
        let child = scope.cx.detach::<M>(parent, id)?;
        Ok(Some((key, child)))
    }
    /// Adopt an unchanged native child index during an owner-local conversion.
    /// Both containers already belong to the same stable module identity.
    pub fn adopt_from(&self, scope: &Scope<'_>, source: &Self) -> Result<()> {
        let own = owner(&self.owner, scope)?;
        if own != owner(&source.owner, scope)? || std::ptr::eq(self, source) {
            return Err(Error::WrongOwner);
        }
        let mut target = self.entries.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        if !target.is_empty() {
            return Err(Error::WrongOwner);
        }
        let mut old = source
            .entries
            .try_borrow_mut()
            .map_err(|_| Error::Borrowed)?;
        std::mem::swap(&mut *target, &mut *old);
        Ok(())
    }
    pub fn clear(&self, scope: &Scope<'_>, limit: usize) -> Result<usize> {
        let parent = owner(&self.owner, scope)?;
        let mut count = 0;
        while count < limit {
            let item = self
                .entries
                .try_borrow_mut()
                .map_err(|_| Error::Borrowed)?
                .pop_first();
            let Some((_, id)) = item else { break };
            scope.cx.detach::<M>(parent, id)?;
            count += 1;
        }
        Ok(count)
    }
}
impl<K: NyxusData + Ord, M: ModuleMemory> Drop for ChildMap<K, M> {
    fn drop(&mut self) {
        let entries = std::mem::replace(self.entries.get_mut(), BTreeMap::new_in(Nyxus));
        for (_, id) in entries {
            scope::retiring::<M>(self.owner.get(), id);
        }
    }
}
