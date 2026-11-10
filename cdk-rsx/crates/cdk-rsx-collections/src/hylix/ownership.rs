//! Scoped temporary owners above the fixed, inert persisted carriers.
//!
//! Construct, remove or take an actual edge here. An unused `Owned` retires it;
//! replacement/insertion moves it without a retain, ownership directory or
//! record scan. Persisted snapshots keep their ordinary inert Drop. Raw carrier
//! APIs and Codec remain trusted storage infrastructure: this module cannot
//! infer ownership of an arbitrary decoded `T`, and provides no generic adopt.
//!
//! Inside a module's active write frame, with its actual mutable field:
//! ```
//! use cdk_rsx_collections::hylix::{Blob, Queue, ownership};
//! fn replace_backlog(backlog: &mut Queue<Blob>, input: &[u8]) {
//!     ownership::scope(|owners| {
//!         let mut next = owners.queue();
//!         next.push_back(owners.blob(input));
//!         next.replace(backlog); // displaced backlog is automatically retired
//!     });
//! }
//! ```
//! The field handoff has the same contract as existing raw carrier APIs: its
//! enclosing actual record must be published, moved or retired. Passing a raw
//! decoded alias, or abandoning that enclosing raw record, is not repaired by
//! this temporary-owner layer.
//!
//! Named records derive `OwnedRecord` alongside their fieldwise codecs and
//! ownership contract. The generated `NameFields<'scope>` contains an `Owned`
//! for each field, with the original field's visibility. It has no Codec,
//! HylixValue or Clone. Splitting and rebuilding move the existing child edges;
//! they perform no stable I/O or retain/release. Discarding a field retires it.
//! The FieldwiseValue marker proves that the record's owning edges are exactly
//! its fields' HylixValue edges. Derived HylixValue emits it for structs;
//! manual implementations require an explicit unsafe structural certificate.
//! A custom aliasing/external-edge contract is rejected without that proof.
//! ```compile_fail
//! use cdk_rsx_collections::hylix::{Blob, OwnedRecord, Shared};
//! #[derive(cdk_rsx_engine_hylix::Codec, OwnedRecord)]
//! struct Aliased { child: Shared<Blob> }
//! // This manual contract deliberately does not own the aliased child.
//! unsafe impl cdk_rsx_engine_hylix::HylixValue for Aliased {
//!     fn retire(self, _: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> { Ok(()) }
//! }
//! ```
//! A genuinely fieldwise manual implementation can certify that contract.
//! ```
//! use cdk_rsx_collections::hylix::{Blob, OwnedRecord, ownership::{Owned, Owners}};
//! #[derive(cdk_rsx_engine_hylix::Codec, OwnedRecord)]
//! struct Manual { child: Blob }
//! // SAFETY: exactly the single field's ownership.
//! unsafe impl cdk_rsx_engine_hylix::HylixValue for Manual {
//!     fn retain(&self, storage: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
//!         cdk_rsx_engine_hylix::HylixValue::retain(&self.child, storage)
//!     }
//!     fn retire(self, storage: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
//!         cdk_rsx_engine_hylix::HylixValue::retire(self.child, storage)
//!     }
//! }
//! // SAFETY: the complete contract above is exactly the field contract.
//! unsafe impl cdk_rsx_engine_hylix::FieldwiseValue for Manual {}
//! fn roundtrip<'s>(owners: &'s Owners, row: Owned<'s, Manual>) -> Owned<'s, Manual> {
//!     Manual::from_owned_fields(owners, Manual::split_owned(row))
//! }
//! ```
//!
//! ```
//! use cdk_rsx_collections::hylix::{Blob, Map, OwnedRecord, Shared, ownership, transform};
//! #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
//! struct Old { count: u64, child: Shared<Blob>, obsolete: Blob }
//! #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
//! struct New { count: u64, child: Shared<Blob>, added: bool }
//! fn convert(source: &mut Map<u64, Old>, target: &mut Map<u64, New>) {
//!     ownership::scope(|owners| {
//!         transform::values(owners, owners.take(source), |row| {
//!             let OldFields { count, child, obsolete } = Old::split_owned(row);
//!             drop(obsolete);
//!             New::from_owned_fields(owners, NewFields {
//!                 count: owners.plain(count.into_plain() + 1),
//!                 child,
//!                 added: owners.plain(true),
//!             })
//!         }).replace(target);
//!     });
//! }
//! ```
//! Field visibility remains the schema owner's boundary.
//! ```compile_fail
//! mod owner {
//!     use cdk_rsx_collections::hylix::{Blob, OwnedRecord};
//!     #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
//!     pub struct Row { child: Blob }
//! }
//! fn steal(fields: owner::RowFields<'_>) { let _ = fields.child; }
//! ```
//! A field view cannot become a persisted record or leave its owning scope.
//! ```compile_fail
//! use cdk_rsx_collections::hylix::{Blob, OwnedRecord};
//! #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
//! struct Row { child: Blob }
//! fn persist(fields: &RowFields<'_>) { cdk_rsx_engine_hylix::encode(fields); }
//! ```
//! ```compile_fail
//! use cdk_rsx_collections::hylix::{Blob, OwnedRecord, ownership};
//! #[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue, OwnedRecord)]
//! struct Row { child: Blob }
//! let escaped = ownership::scope(|owners| {
//!     Row::split_owned(Row::from_owned_fields(owners, RowFields { child: owners.blob(b"child") }))
//! });
//! ```
//! Generated structural hooks cannot be called as safe raw adoption APIs.
//! ```compile_fail
//! use cdk_rsx_collections::hylix::{Blob, ownership::Owners};
//! fn adopt(owners: &Owners, raw: Blob) { owners.__produce(|| raw); }
//! ```
//!
//! A temporary cannot escape this lexical scope or be encoded as a carrier.
//! ```compile_fail
//! use cdk_rsx_collections::hylix::ownership;
//! let escaped = ownership::scope(|owners| owners.blob(b"temporary"));
//! ```
//! ```compile_fail
//! use cdk_rsx_collections::hylix::{Blob, ownership::Owned};
//! fn persist(owner: &Owned<'_, Blob>) { cdk_rsx_engine_hylix::encode(owner); }
//! ```
//! `Owned` has no mutable dereference or generic consuming extraction. Use its
//! collection operations and explicit field transfer helpers.
//! ```compile_fail
//! use cdk_rsx_collections::hylix::{Map, ownership::Owned};
//! fn steal(owner: &mut Owned<'_, Map<u64,u64>>) {
//!     let raw = core::mem::take(&mut **owner);
//! }
//! ```

use super::{Blob, Cell, HylixValue, Key, Map, Queue, Set, Shared, String, Vec, must};
use cdk_rsx_engine_hylix::{ContextLoan, Error, context_id, with_storage};
use core::ops::Deref;

#[cfg(not(all(target_family = "wasm", panic = "abort")))]
use std::thread::panicking as unwinding;

// An aborting IC invocation cannot resume after a panic, including an explicit
// drop in its panic hook: retirement is rolled back with that invocation.
// Native/unwinding hosts retain their existing quarantine behavior.
#[cfg(all(target_family = "wasm", panic = "abort"))]
#[inline]
fn unwinding() -> bool {
    false
}

mod sealed {
    pub trait Plain {}
}

/// Resource-free fixed values accepted without an ownership assertion.
/// This is sealed: an arbitrary Copy codec can still contain owning offsets.
pub trait Plain: HylixValue + Copy + sealed::Plain {}
macro_rules! plain {
    ($($ty:ty),* $(,)?) => { $(
        impl sealed::Plain for $ty {}
        impl Plain for $ty {}
    )* };
}
plain!(
    (),
    bool,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    f32,
    f64
);
impl<T: Plain, const N: usize> sealed::Plain for [T; N] {}
impl<T: Plain, const N: usize> Plain for [T; N] {}
impl<T: Plain> sealed::Plain for Option<T> {}
impl<T: Plain> Plain for Option<T> {}

/// The lexical brand for temporary owners in the active write frame.
pub struct Owners {
    epoch: u64,
    loan: Option<ContextLoan>,
}

/// Execute owner construction and moves inside the current Store write frame.
/// Read contexts reject this before any allocation. No stable bytes or native
/// registry are allocated for the lexical scope itself.
pub fn scope<R>(run: impl for<'s> FnOnce(&'s Owners) -> R) -> R {
    let epoch = must(with_storage(|_| context_id()));
    run(&Owners {
        epoch,
        loan: Some(must(ContextLoan::new())),
    })
}
impl Drop for Owners {
    fn drop(&mut self) {
        if unwinding() {
            core::mem::forget(self.loan.take());
        }
    }
}

/// An actual temporary owning edge. Its carrier is never persisted directly.
///
/// One transient ContextLoan rejects forgotten owners at frame finalization.
/// Drop in an unwinding frame leaves that loan outstanding and performs no
/// disposal: a caught native panic cannot turn an abandoned owner into a
/// successful frame. The IC supplies rollback; native hosts must restore their
/// whole image before clearing foundation quarantine.
pub struct Owned<'s, T: HylixValue> {
    value: Option<T>,
    owners: &'s Owners,
    loan: Option<ContextLoan>,
}
struct Disposal<'a>(&'a mut Option<ContextLoan>);
impl Drop for Disposal<'_> {
    fn drop(&mut self) {
        if unwinding() {
            core::mem::forget(self.0.take());
        }
    }
}
impl<T: HylixValue> Deref for Owned<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.check();
        self.value.as_ref().expect("live temporary owner")
    }
}
impl<'s, T: HylixValue> Owned<'s, T> {
    fn check(&self) {
        must(self.loan.as_ref().expect("temporary owner loan").check());
    }
    // Retain the token throughout the operation. If publication traps, the
    // partially consumed temporary forces context failure, never success.
    pub(super) fn transfer<R>(mut self, apply: impl FnOnce(T) -> R) -> R {
        self.check();
        let value = self.value.take().expect("live temporary owner");
        apply(value)
    }
    /// Structural transfer hook used only by `OwnedRecord` generated code.
    ///
    /// # Safety
    /// Move every owning field exactly once into protected field owners or a
    /// complete target carrier. Never return a raw owning alias or abandon an
    /// unprotected raw field. The source loan remains live throughout `apply`.
    #[doc(hidden)]
    pub unsafe fn __transfer<R>(self, apply: impl FnOnce(T, &'s Owners) -> R) -> R {
        let owners = self.owners;
        self.transfer(|value| apply(value, owners))
    }
    /// Replace an actual owner field. The displaced owner is also temporary,
    /// so ignoring the result retires it rather than leaking it.
    pub fn replace(self, slot: &mut T) -> Self {
        let owners = self.owners;
        self.transfer(|value| owners.owned(core::mem::replace(slot, value)))
    }
    pub fn cell(self) -> Owned<'s, Cell<T>> {
        let owners = self.owners;
        self.transfer(|value| owners.owned(Cell::new(value)))
    }
    pub fn shared(self) -> Owned<'s, Shared<T>> {
        let owners = self.owners;
        self.transfer(|value| owners.owned(Shared::new(value)))
    }
    pub fn some(self) -> Owned<'s, Option<T>> {
        let owners = self.owners;
        self.transfer(|value| owners.owned(Some(value)))
    }
    pub fn pair<U: HylixValue>(self, other: Owned<'s, U>) -> Owned<'s, (T, U)> {
        let owners = self.owners;
        self.transfer(|a| other.transfer(|b| owners.owned((a, b))))
    }
}
impl<T: HylixValue> Drop for Owned<'_, T> {
    fn drop(&mut self) {
        let loan = self.loan.as_ref().expect("temporary owner loan");
        if let Err(error) = loan.check() {
            if !unwinding() {
                must::<()>(Err(error));
            }
            return;
        }
        if unwinding() {
            core::mem::forget(self.loan.take());
            return;
        }
        if let Some(value) = self.value.take() {
            let _disposal = Disposal(&mut self.loan);
            must(with_storage(|storage| value.retire(storage)));
        }
    }
}
impl<'s, T: Plain> Owned<'s, T> {
    /// Materialize a resource-free value as an ordinary transient DTO.
    pub fn into_plain(self) -> T {
        self.transfer(core::convert::identity)
    }
}
impl<'s, A: HylixValue, B: HylixValue> Owned<'s, (A, B)> {
    pub fn split(self) -> (Owned<'s, A>, Owned<'s, B>) {
        let owners = self.owners;
        self.transfer(|(a, b)| (owners.owned(a), owners.owned(b)))
    }
}

impl Owners {
    fn check(&self) {
        if must(context_id()) != self.epoch {
            must::<()>(Err(Error::InvalidInput("stale stable ownership scope")));
        }
    }
    pub(super) fn owned<T: HylixValue>(&self, value: T) -> Owned<'_, T> {
        self.produce(|| value)
    }
    pub(super) fn produce<T: HylixValue>(&self, create: impl FnOnce() -> T) -> Owned<'_, T> {
        let mut pending = self.pending();
        pending.value = Some(create());
        pending
    }
    /// Structural construction hook used only by `OwnedRecord` generated code.
    ///
    /// # Safety
    /// `create` must move actual owning fields exactly once into the returned
    /// carrier, never adopt decoded snapshots or duplicate raw owning handles.
    /// A pending target loan exists before `create` consumes any input fields.
    #[doc(hidden)]
    pub unsafe fn __produce<T: HylixValue>(&self, create: impl FnOnce() -> T) -> Owned<'_, T> {
        self.produce(create)
    }
    fn optional<T: HylixValue>(&self, create: impl FnOnce() -> Option<T>) -> Option<Owned<'_, T>> {
        let mut pending = self.pending();
        pending.value = create();
        pending.value.is_some().then_some(pending)
    }
    fn pending<T: HylixValue>(&self) -> Owned<'_, T> {
        self.check();
        Owned {
            value: None,
            owners: self,
            loan: Some(must(ContextLoan::new())),
        }
    }
    pub fn plain<T: Plain>(&self, value: T) -> Owned<'_, T> {
        self.owned(value)
    }
    pub fn map<K: HylixValue, V: HylixValue>(&self) -> Owned<'_, Map<K, V>> {
        self.owned(Map::new())
    }
    pub fn queue<T: HylixValue>(&self) -> Owned<'_, Queue<T>> {
        self.owned(Queue::new())
    }
    pub fn vector<T: HylixValue>(&self) -> Owned<'_, Vec<T>> {
        self.owned(Vec::new())
    }
    pub fn set<T: HylixValue>(&self) -> Owned<'_, Set<T>> {
        self.owned(Set::new())
    }
    pub fn blob(&self, bytes: &[u8]) -> Owned<'_, Blob> {
        self.produce(|| Blob::from_slice(bytes))
    }
    pub fn string(&self, text: &str) -> Owned<'_, String> {
        self.produce(|| String::from_str(text))
    }
    /// A counted additional durable edge, acquired explicitly rather than on read.
    pub fn share<T: HylixValue>(&self, value: &Shared<T>) -> Owned<'_, Shared<T>> {
        self.produce(|| value.share())
    }
    /// Move an actual mutable owner field, leaving its empty default carrier.
    /// A borrowed Read snapshot cannot supply this mutable reference.
    pub fn take<T: HylixValue + Default>(&self, slot: &mut T) -> Owned<'_, T> {
        self.produce(|| core::mem::take(slot))
    }
    pub fn insert<'s, K: Key, V: HylixValue>(
        &'s self,
        map: &mut Map<K, V>,
        key: Owned<'s, K>,
        value: Owned<'s, V>,
    ) -> Option<Owned<'s, V>> {
        self.check();
        key.transfer(|key| {
            value.transfer(|value| map.insert(key, value).map(|old| self.owned(old)))
        })
    }
    pub fn remove<K, V, Q: ?Sized>(&self, map: &mut Map<K, V>, key: &Q) -> Option<Owned<'_, V>>
    where
        K: Key + Key<Q>,
        V: HylixValue,
    {
        self.optional(|| map.remove(key))
    }
    pub fn pop_first<K: Key, V: HylixValue>(
        &self,
        map: &mut Map<K, V>,
    ) -> Option<Owned<'_, (K, V)>> {
        self.optional(|| map.pop_first())
    }
    pub fn push_back<'s, T: HylixValue>(&'s self, queue: &mut Queue<T>, value: Owned<'s, T>) {
        self.check();
        value.transfer(|value| queue.push_back(value));
    }
    pub fn pop_front<T: HylixValue>(&self, queue: &mut Queue<T>) -> Option<Owned<'_, T>> {
        self.optional(|| queue.pop_front())
    }
    pub fn pop_back<T: HylixValue>(&self, queue: &mut Queue<T>) -> Option<Owned<'_, T>> {
        self.optional(|| queue.pop_back())
    }
}

impl<'s, K: Key, V: HylixValue> Owned<'s, Map<K, V>> {
    pub fn insert(&mut self, key: Owned<'s, K>, value: Owned<'s, V>) -> Option<Owned<'s, V>> {
        self.check();
        self.owners.insert(self.value.as_mut().unwrap(), key, value)
    }
    pub fn remove<Q: ?Sized>(&mut self, key: &Q) -> Option<Owned<'s, V>>
    where
        K: Key<Q>,
    {
        self.check();
        self.owners.remove(self.value.as_mut().unwrap(), key)
    }
    pub fn pop_first(&mut self) -> Option<Owned<'s, (K, V)>> {
        self.check();
        self.owners.pop_first(self.value.as_mut().unwrap())
    }
}
impl<'s, T: HylixValue> Owned<'s, Queue<T>> {
    pub fn push_back(&mut self, value: Owned<'s, T>) {
        self.check();
        self.owners.push_back(self.value.as_mut().unwrap(), value);
    }
    pub fn pop_front(&mut self) -> Option<Owned<'s, T>> {
        self.check();
        self.owners.pop_front(self.value.as_mut().unwrap())
    }
    pub fn pop_back(&mut self) -> Option<Owned<'s, T>> {
        self.check();
        self.owners.pop_back(self.value.as_mut().unwrap())
    }
}
impl<'s, T: HylixValue> Owned<'s, Vec<T>> {
    pub fn push(&mut self, value: Owned<'s, T>) {
        self.check();
        value.transfer(|value| self.value.as_mut().unwrap().push(value));
    }
    pub fn pop(&mut self) -> Option<Owned<'s, T>> {
        self.check();
        self.owners.optional(|| self.value.as_mut().unwrap().pop())
    }
}
impl<'s, T: Key> Owned<'s, Set<T>> {
    pub fn insert(&mut self, value: Owned<'s, T>) -> bool {
        self.check();
        value.transfer(|value| self.value.as_mut().unwrap().insert(value))
    }
    pub fn pop_first(&mut self) -> Option<Owned<'s, T>> {
        self.check();
        self.owners
            .optional(|| self.value.as_mut().unwrap().pop_first())
    }
}
