// Proof type context: resource-free, pure Eq/Ord agree with injective models.
// Unused encoding/Nyxus API is projected away; executable index bodies are exact.
use creusot_std::prelude::*;
use creusot_std::logic::FSet;
pub trait Key: Copy + Ord + DeepModel<DeepModelTy: OrdLogic> {}
pub trait PrimaryKey: Key {}
impl Key for u64 {}
impl PrimaryKey for u64 {}

// These are explicit imported storage laws, not proofs of any engine/backend.
// Logical counters denote completed method invocations; no product fields/logs.
pub trait OrderedStorage<K: Key, I: PrimaryKey> {
    #[logic]
    fn contents(self) -> FSet<(K::DeepModelTy, I::DeepModelTy)>;
    #[logic]
    fn additions(self) -> Int;
    #[logic]
    fn removals(self) -> Int;

    #[ensures((^self).contents() == self.contents().insert((key.deep_model(), id.deep_model())))]
    #[ensures((^self).additions() == self.additions() + 1)]
    #[ensures((^self).removals() == self.removals())]
    fn insert(&mut self, key: K, id: I);

    #[ensures((^self).contents() == self.contents().remove((key.deep_model(), id.deep_model())))]
    #[ensures((^self).additions() == self.additions())]
    #[ensures((^self).removals() == self.removals() + 1)]
    fn remove(&mut self, key: K, id: I);
}
