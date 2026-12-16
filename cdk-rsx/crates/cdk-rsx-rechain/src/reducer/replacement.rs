use super::{Commit, CommitToken, Prepare};
use crate::Chain;
use cdk_rsx_collections::nyxus::{Map, NyxusData};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, ModuleMemory, Scope, binding::MemoryView};
use core::{marker::PhantomData, result::Result as Decision};

#[cfg(test)]
mod tests;

/// Prepare a complete replacement for one small, owner-private Nyxus data record.
///
/// The function receives an owned copy and the borrowed action. It cannot
/// capture the enclosing view. On success Rechain keeps the old and new values
/// private until dispatch admits the record, then checks the chain and the old
/// value and writes the new value once. A stale plan is an invariant failure
/// on the dispatch trap path. No application commit function is involved.
///
/// Use plain values with faithful equality and a deterministic decision. This
/// signature cannot exclude global effects, aliases inside user-defined types
/// or other writers. Check those obligations separately.
///
/// A decision cannot capture a writable view.
///
/// ```compile_fail,E0308
/// use cdk_rsx_rechain::{Chain, reducer::replace};
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView};
/// fn capture<C: Chain, M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, Scope<'_>, M>) {
///     let _ = replace::<C, _, _, ()>(memory, |total, _| {
///         *memory.write().unwrap() = 0;
///         Ok(total)
///     });
/// }
/// ```
pub fn replace<'a, C: Chain, A: Access, M: ModuleMemory, E>(
    memory: MemoryView<'a, A, M>,
    decide: fn(M::Data, &C::Action) -> Decision<M::Data, E>,
) -> Replacement<'a, A, M, C, E>
where
    M::Data: Copy + Eq,
{
    Replacement { memory, decide }
}

/// The reducer returned by [`replace`]. Keep its binding inside the owner.
///
/// A query can prepare a decision but cannot commit it.
///
/// ```compile_fail,E0277
/// use cdk_rsx_rechain::{Chain, Commit, reducer::replace};
/// use cdk_rsx_store::{ModuleMemory, ReadScope, binding::MemoryView};
/// fn writable<A>(_: impl Commit<A>) {}
/// fn query<C: Chain, M: ModuleMemory<Data = u64>>(memory: MemoryView<'_, ReadScope, M>) {
///     writable::<C::Action>(replace::<C, _, _, ()>(memory, |total, _| Ok(total)));
/// }
/// ```
///
/// The application cannot edit a prepared replacement.
///
/// ```compile_fail,E0616
/// use cdk_rsx_rechain::{Chain, Prepare, reducer::replace};
/// use cdk_rsx_store::{ModuleMemory, Scope, binding::MemoryView};
/// fn edit<C: Chain, M: ModuleMemory<Data = u64>>(
///     memory: MemoryView<'_, Scope<'_>, M>, action: &C::Action,
/// ) {
///     let reducer = replace::<C, _, _, ()>(memory, |total, _| Ok(total));
///     let mut plan = reducer.prepare(action).unwrap().unwrap();
///     plan.after += 1;
/// }
/// ```
pub struct Replacement<'a, A: Access, M: ModuleMemory, C: Chain, E> {
    memory: MemoryView<'a, A, M>,
    decide: fn(M::Data, &C::Action) -> Decision<M::Data, E>,
}

// Keep the plan opaque, move-only and specific to the owner type and chain.
pub struct Plan<M, C, S, K = ()> {
    keys: K,
    before: S,
    after: S,
    binding: PhantomData<(M, C)>,
}

impl<M, C: Chain, S: Eq, K> Plan<M, C, S, K> {
    fn validate(&self, authority: &CommitToken, current: &S) -> Result<()> {
        if authority.chain() != C::ID {
            return Err(Error::Corrupt("wrong chain for Rechain replacement"));
        }
        if current != &self.before {
            return Err(Error::Corrupt("stale Rechain replacement"));
        }
        Ok(())
    }
}

impl<A: Access, M: ModuleMemory, C: Chain, E> Prepare<C::Action> for Replacement<'_, A, M, C, E>
where
    M::Data: Copy + Eq,
{
    type Error = E;
    type Plan = Plan<M, C, M::Data>;

    fn prepare(&self, action: &C::Action) -> Result<Decision<Self::Plan, E>> {
        let before = *self.memory.read()?;
        Ok((self.decide)(before, action).map(|after| Plan {
            keys: (),
            before,
            after,
            binding: PhantomData,
        }))
    }
}

impl<M: ModuleMemory, C: Chain, E> Commit<C::Action> for Replacement<'_, Scope<'_>, M, C, E>
where
    M::Data: Copy + Eq,
{
    fn commit(&self, plan: Self::Plan, _: u64, authority: &CommitToken) -> Result<()> {
        let mut data = self.memory.write()?;
        plan.validate(authority, &data)?;
        *data = plan.after;
        Ok(())
    }
}

/// Two distinct Nyxus map keys in application order.
///
/// ```compile_fail,E0423
/// use cdk_rsx_rechain::reducer::KeyPair;
/// let duplicate = KeyPair([1_u64, 1_u64]);
/// ```
pub struct KeyPair<K>([K; 2]);

impl<K: Ord> KeyPair<K> {
    /// Return `None` if both keys refer to the same map entry.
    pub fn new(first: K, second: K) -> Option<Self> {
        first.cmp(&second).is_ne().then_some(Self([first, second]))
    }

    /// Return the exact lookup and write order. Use the same selector in
    /// decision tests so a reversed debit and credit cannot go unnoticed.
    pub fn into_keys(self) -> [K; 2] {
        self.0
    }
}

type PairState<V, S> = ([Option<V>; 2], S);

/// Replace two selected rows and a small summary in one Nyxus owner.
///
/// The owner declares `type Data = (Map<K, V>, S)`. Choose `()` for `S` if
/// there is no summary. Select keys once, for example with
/// `|tx| KeyPair::new(tx.from, tx.to).ok_or(Refusal::SameAccount)`.
/// The decision gets the two values in selection order, the summary and the
/// action. A missing row is `None`. Returning `None` for a row removes it.
/// Only the SDK selects the commit targets from the saved plan.
///
/// The same purity and equality requirements as [`replace`] apply. Use a
/// deterministic key order with equality matching map identity. Keep both
/// key selection and the transition in the application's verification scope.
pub fn replace_pair<'a, C, A, M, K, V, S, E>(
    memory: MemoryView<'a, A, M>,
    select: fn(&C::Action) -> Decision<KeyPair<K>, E>,
    decide: fn(PairState<V, S>, &C::Action) -> Decision<PairState<V, S>, E>,
) -> PairReplacement<'a, A, M, C, K, V, S, E>
where
    C: Chain,
    A: Access,
    M: ModuleMemory<Data = (Map<K, V>, S)>,
    K: NyxusData + Copy + Ord,
    V: NyxusData + Copy + Eq,
    S: NyxusData + Copy + Eq,
{
    PairReplacement {
        memory,
        select,
        decide,
    }
}

/// The reducer returned by [`replace_pair`].
pub struct PairReplacement<'a, A: Access, M: ModuleMemory, C: Chain, K, V, S, E> {
    memory: MemoryView<'a, A, M>,
    select: fn(&C::Action) -> Decision<KeyPair<K>, E>,
    decide: fn(PairState<V, S>, &C::Action) -> Decision<PairState<V, S>, E>,
}

fn project<K: NyxusData + Copy + Ord, V: NyxusData + Copy, S: Copy>(
    data: &(Map<K, V>, S),
    keys: [K; 2],
) -> PairState<V, S> {
    (keys.map(|key| data.0.get(&key).copied()), data.1)
}

impl<A, M, C, K, V, S, E> Prepare<C::Action> for PairReplacement<'_, A, M, C, K, V, S, E>
where
    A: Access,
    M: ModuleMemory<Data = (Map<K, V>, S)>,
    C: Chain,
    K: NyxusData + Copy + Ord,
    V: NyxusData + Copy + Eq,
    S: NyxusData + Copy + Eq,
{
    type Error = E;
    type Plan = Plan<M, C, PairState<V, S>, [K; 2]>;

    fn prepare(&self, action: &C::Action) -> Result<Decision<Self::Plan, E>> {
        let keys = match (self.select)(action) {
            Ok(keys) => keys.into_keys(),
            Err(error) => return Ok(Err(error)),
        };
        let before = project(&*self.memory.read()?, keys);
        Ok((self.decide)(before, action).map(|after| Plan {
            keys,
            before,
            after,
            binding: PhantomData,
        }))
    }
}

impl<M, C, K, V, S, E> Commit<C::Action> for PairReplacement<'_, Scope<'_>, M, C, K, V, S, E>
where
    M: ModuleMemory<Data = (Map<K, V>, S)>,
    C: Chain,
    K: NyxusData + Copy + Ord,
    V: NyxusData + Copy + Eq,
    S: NyxusData + Copy + Eq,
{
    fn commit(&self, plan: Self::Plan, _: u64, authority: &CommitToken) -> Result<()> {
        let mut data = self.memory.write()?;
        plan.validate(authority, &project(&data, plan.keys))?;
        let (rows, summary) = plan.after;
        for (key, value) in plan.keys.into_iter().zip(rows) {
            match value {
                Some(value) => data.0.insert(key, value),
                None => data.0.remove(&key),
            };
        }
        data.1 = summary;
        Ok(())
    }
}
