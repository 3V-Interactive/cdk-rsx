// Keep this checked pointwise lemma opaque to the aggregate induction module.
// Its Boolean result retains a call trigger after compute_specified; this is
// ordinary proof modularity, not an additional premise or external axiom.
use super::*;
use model::origin;

#[logic]
#[requires(0 <= done && 0 < count)]
#[requires(forall<i> done <= i && i < done+count ==>
    origin(map,start+i) == base+(i-done))]
#[requires(!(exists<i> 0 <= i && i < done+count && origin(map,start+i) == point))]
#[ensures(result && (point < base || base+count <= point))]
pub fn outside_chunk(map: Seq<Page>, start: Int, done: Int, count: Int, base: Int, point: Int) -> bool {
    pearlite! {
        if base <= point && point < base+count {
            let i=done+point-base;
            proof_assert!(done <= i && i < done+count);
            proof_assert!(origin(map,start+i) == point);
            proof_assert!(origin(map,start+i) != point);
        }
        true
    }
}
