use cdk_rsx_collections::{hylix, nyxus};

/// Select an entire small, `Copy + Eq` record or field.
#[derive(Clone, Copy)]
pub struct Value;

/// Omit this field from both the decision and the write. Its snapshot is `()`.
#[derive(Clone, Copy)]
pub struct Skip;

/// Distinct keys in action order. Maps project to `[Option<V>; N]`, sets
/// to `[bool; N]`. Use a small N. No allocation or collection scan is needed.
///
/// ```compile_fail,E0423
/// use cdk_rsx_rechain::reducer::Keys;
/// let duplicate = Keys([1_u64, 1_u64]);
/// ```
#[derive(Clone, Copy)]
pub struct Keys<K, const N: usize>([K; N]);

impl<K: Ord, const N: usize> Keys<K, N> {
    /// Reject duplicate targets using the same ordering as the map or set.
    #[inline(always)]
    pub fn new(keys: [K; N]) -> Option<Self> {
        for (i, key) in keys.iter().enumerate() {
            if keys[..i].iter().any(|other| key.cmp(other).is_eq()) {
                return None;
            }
        }
        Some(Self(keys))
    }

    /// Check the real selection order in the reducer's native proof.
    #[inline(always)]
    pub fn into_keys(self) -> [K; N] {
        self.0
    }
}

/// Select the logical state needed by one action inside a private owner.
///
/// Implement this in the app for custom records, nested collections, or a
/// specialized storage algorithm. Keep the selection deterministic and free
/// of handles to other owners. The read loan must cover all selected data.
/// Avoid shared or interior-mutable backing. Compose built-ins where useful.
/// Only `State` and the action reach the pure decision function.
///
/// The app must check that `apply` realizes exactly the accepted change:
/// re-reading yields `after`, every unrelated field and key is unchanged,
/// and any displaced persistent owners have been properly retired. Include
/// `apply` and independent reads of neighbors in correspondence tests.
/// A correct decision alone cannot establish those properties.
pub trait Projection<D> {
    /// Plain owned values with faithful equality and no mutable aliases.
    type State: Copy + Eq;
    /// Read only this owner's selected values, in the same order on every call.
    fn snapshot(&self, data: &D) -> Self::State;
    /// Install the decided values after Rechain releases the read loan.
    /// Expected refusals belong to selection or reduction, never here.
    fn apply(&self, data: &mut D, before: Self::State, after: Self::State);
}

impl<D: Copy + Eq> Projection<D> for Value {
    type State = D;
    #[inline(always)]
    fn snapshot(&self, data: &D) -> D {
        *data
    }
    #[inline(always)]
    fn apply(&self, data: &mut D, _: D, after: D) {
        *data = after;
    }
}

impl<D> Projection<D> for Skip {
    type State = ();
    #[inline(always)]
    fn snapshot(&self, _: &D) {}
    #[inline(always)]
    fn apply(&self, _: &mut D, _: (), _: ()) {}
}

/// A plain value that can be copied without duplicating a Hylix owner.
///
/// Implement this for your own snapshots, keys or records only if every
/// field is plain. A copy must have independent value semantics and dropping
/// or replacing it must require no retirement. Never opt in stable handles,
/// shared cells or other aliases, even if their representation is `Copy`.
/// This marker states an application obligation. It does not prove it.
///
/// ```
/// use cdk_rsx_rechain::reducer::HylixPlain;
/// #[derive(Clone, Copy, PartialEq, Eq)]
/// struct Position { free: u64, locked: u64 }
/// impl HylixPlain for Position {}
/// ```
pub trait Plain: Copy {}
macro_rules! plain {
    ($($t:ty),+) => { $(impl Plain for $t {})+ };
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
    cdk_rsx::Principal
);
impl<T: Plain> Plain for Option<T> {}
impl<T: Plain, const N: usize> Plain for [T; N] {}

macro_rules! collections {
    ($engine:ident, $persist:ident $(, $bound:ident)?) => {
        impl<K, V, const N: usize> Projection<$engine::Map<K, V>> for Keys<K, N>
        where
            K: $engine::$persist + Copy + Ord $(+ $bound)?,
            V: $engine::$persist + Copy + Eq $(+ $bound)?,
        {
            type State = [Option<V>; N];
            #[inline(always)]
            fn snapshot(&self, data: &$engine::Map<K, V>) -> Self::State {
                core::array::from_fn(|i| data.get(&self.0[i]).as_deref().copied())
            }
            #[inline(always)]
            fn apply(&self, data: &mut $engine::Map<K, V>, before: Self::State, after: Self::State) {
                for i in 0..N {
                    let key = self.0[i];
                    let new = after[i];
                    if before[i] != new {
                        match new {
                            Some(value) => data.insert(key, value),
                            None => data.remove(&key),
                        };
                    }
                }
            }
        }

        impl<K, const N: usize> Projection<$engine::Set<K>> for Keys<K, N>
        where K: $engine::$persist + Copy + Ord $(+ $bound)?
        {
            type State = [bool; N];
            #[inline(always)]
            fn snapshot(&self, data: &$engine::Set<K>) -> Self::State {
                core::array::from_fn(|i| data.contains(&self.0[i]))
            }
            #[inline(always)]
            fn apply(&self, data: &mut $engine::Set<K>, before: Self::State, after: Self::State) {
                for i in 0..N {
                    let key = self.0[i];
                    let new = after[i];
                    if before[i] != new {
                        if new { data.insert(key); } else { data.remove(&key); }
                    }
                }
            }
        }
    };
}
collections!(nyxus, NyxusData);
collections!(hylix, HylixValue, Plain);

macro_rules! tuple {
    ($($idx:tt: $p:ident $d:ident),+) => {
        impl<$($d: Plain),+> Plain for ($($d,)+) {}
        impl<$($d, $p: Projection<$d>),+> Projection<($($d,)+)> for ($($p,)+) {
            type State = ($($p::State,)+);
            #[inline(always)]
            fn snapshot(&self, data: &($($d,)+)) -> Self::State {
                ($(self.$idx.snapshot(&data.$idx),)+)
            }
            #[inline(always)]
            fn apply(&self, data: &mut ($($d,)+), before: Self::State, after: Self::State) {
                $(self.$idx.apply(&mut data.$idx, before.$idx, after.$idx);)+
            }
        }
    };
}
tuple!(0: P A);
tuple!(0: P A, 1: Q B);
tuple!(0: P A, 1: Q B, 2: R C);
tuple!(0: P A, 1: Q B, 2: R C, 3: S D);
tuple!(0: P A, 1: Q B, 2: R C, 3: S D, 4: T E);
tuple!(0: P A, 1: Q B, 2: R C, 3: S D, 4: T E, 5: U F);
tuple!(0: P A, 1: Q B, 2: R C, 3: S D, 4: T E, 5: U F, 6: V G);
tuple!(0: P A, 1: Q B, 2: R C, 3: S D, 4: T E, 5: U F, 6: V G, 7: W H);
