// Concrete owning std fixture. These counters are erased Ghost<Int> fields,
// with checked increments, not product tracing or an assumed no-call oracle.
use std::collections::BTreeSet;
pub struct Fixture {
    pub data: BTreeSet<(u64,u64)>,
    pub additions: Ghost<Int>,
    pub removals: Ghost<Int>,
}
impl OrderedStorage<u64,u64> for Fixture {
    #[logic(open)]
    fn contents(self) -> FSet<(Int,Int)> { stdlib::contents(self.data) }
    #[logic(open)]
    fn additions(self) -> Int { *self.additions }
    #[logic(open)]
    fn removals(self) -> Int { *self.removals }
    fn insert(&mut self, key: u64, id: u64) {
        self.data.insert((key,id));
        ghost!(*self.additions += 1int);
    }
    fn remove(&mut self, key: u64, id: u64) {
        self.data.remove(&(key,id));
        ghost!(*self.removals += 1int);
    }
}
#[ensures(result.contents() == FSet::singleton((99,42)))]
#[ensures(result.additions() == 3 && result.removals() == 2)]
pub fn constructed_lifecycle() -> Fixture {
    let mut storage = Fixture { data: BTreeSet::new(), additions: ghost!(0int), removals: ghost!(0int) };
    storage.insert(99,42);
    owning_lifecycle(storage)
}
