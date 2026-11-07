use super::*;

#[logic(open(super))]
pub fn valid(map: Seq<Page>, size: Int) -> bool {
    pearlite! {
        map.len() * BLOCK_BYTES@ <= u64::MAX@
        && forall<i> 0 <= i && i < map.len() ==>
            (map[i].physical@ + 1) * BLOCK_BYTES@ <= size
        && forall<i,j> 0 <= i && i < map.len() && 0 <= j && j < map.len()
            && i != j ==> map[i].physical != map[j].physical
    }
}

#[logic(open(super))]
pub fn origin(map: Seq<Page>, logical: Int) -> Int {
    pearlite! { map[logical / BLOCK_BYTES@].physical@ * BLOCK_BYTES@ + logical % BLOCK_BYTES@ }
}

#[logic(open(super))]
pub fn written(before: Seq<u8>, after: Seq<u8>, map: Seq<Page>, start: Int,
               input: Seq<u8>, count: Int) -> bool {
    pearlite! {
        after.len() == before.len()
        && 0 <= count && count <= input.len()
        && (forall<i> 0 <= i && i < count ==> after[origin(map,start+i)] == input[i])
        && (forall<p> 0 <= p && p < before.len()
            && !(exists<i> 0 <= i && i < count && origin(map,start+i) == p)
            ==> after[p] == before[p])
    }
}

#[logic]
#[requires(valid(map,size))]
#[requires(0 <= at && at < map.len()*BLOCK_BYTES@)]
#[requires(0 < count && count <= BLOCK_BYTES@ - at % BLOCK_BYTES@)]
#[ensures(0 <= origin(map,at) && origin(map,at)+count <= size)]
#[ensures(forall<i> 0 <= i && i < count ==> origin(map,at+i) == origin(map,at)+i)]
#[ensures(forall<other> 0 <= other && other < map.len()*BLOCK_BYTES@
    && (other < at || at+count <= other)
    ==> origin(map,other) < origin(map,at) || origin(map,at)+count <= origin(map,other))]
pub fn chunk_geometry(map: Seq<Page>, size: Int, at: Int, count: Int) {
    pearlite! {
        proof_assert!(at == at/BLOCK_BYTES@*BLOCK_BYTES@ + at%BLOCK_BYTES@);
        proof_assert!(forall<i> 0 <= i && i < count ==> (at+i)/BLOCK_BYTES@ == at/BLOCK_BYTES@);
        proof_assert!(forall<i> 0 <= i && i < count ==> (at+i)%BLOCK_BYTES@ == at%BLOCK_BYTES@+i);
        proof_assert!(forall<other> 0 <= other && other < map.len()*BLOCK_BYTES@
            && other/BLOCK_BYTES@ != at/BLOCK_BYTES@
            ==> map[other/BLOCK_BYTES@].physical != map[at/BLOCK_BYTES@].physical);
    }
}

#[logic]
#[requires(valid(map,before.len()))]
#[requires(0 <= start && start+input.len() <= map.len()*BLOCK_BYTES@)]
#[requires(written(before,middle,map,start,input,done))]
#[requires(0 < count && done+count <= input.len())]
#[requires(count <= BLOCK_BYTES@ - (start+done)%BLOCK_BYTES@)]
#[requires(after.len() == before.len())]
#[requires(forall<p> 0 <= p && p < before.len() ==> after[p] ==
    if origin(map,start+done) <= p && p < origin(map,start+done)+count
       { input[done+p-origin(map,start+done)] } else { middle[p] })]
#[ensures(written(before,after,map,start,input,done+count))]
pub fn write_step(before: Seq<u8>, middle: Seq<u8>, after: Seq<u8>, map: Seq<Page>,
                  start: Int, input: Seq<u8>, done: Int, count: Int) {
    chunk_geometry(map,before.len(),start+done,count);
    pearlite! {
        proof_assert!(forall<i> 0 <= i && i < done ==> origin(map,start+i) < origin(map,start+done)
            || origin(map,start+done)+count <= origin(map,start+i));
        proof_assert!(forall<i> done <= i && i < done+count ==>
            origin(map,start+i) == origin(map,start+done)+(i-done));
        proof_assert!(forall<p> 0 <= p && p < before.len()
            && !(exists<i> 0 <= i && i < done+count && origin(map,start+i) == p)
            ==> p < origin(map,start+done) || origin(map,start+done)+count <= p);
    }
}
