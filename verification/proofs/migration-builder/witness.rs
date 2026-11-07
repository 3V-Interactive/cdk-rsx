//! Constructive implementations witness that the lower stream/storage laws can
//! be satisfied. This is a logical target-store fixture, not the physical Arena.
use super::*;
use creusot_std::logic::FMap;

pub struct Reader { pub rows:Vec<Row>, pub at:usize }
impl Next for Reader {
    #[logic(open)]
    fn valid(self)->bool {pearlite!{self.at@<=self.rows@.len()}}
    #[logic(open)]
    fn contents(self)->Seq<Row> {pearlite!{self.rows@.subsequence(self.at@,self.rows@.len())}}
    #[requires(self.valid() && self.contents().len()>0)]
    #[ensures(result==self.contents()[0] && (^self).contents()==self.contents().tail())]
    #[ensures((^self).valid())]
    fn take(&mut self)->Row {
        let before=snapshot!(self.contents());
        let row=self.rows[self.at];
        self.at+=1;
        proof_assert!(self.contents().ext_eq(before.tail()));
        row
    }
}
pub struct WitnessStorage { pub top:u64,pub budget:u64,pub rows:Snapshot<FMap<u64,Seq<Row>>> }
impl StoreModel for WitnessStorage {
    #[logic(open)]
    fn valid(self)->bool {
        pearlite!{0<self.top@ && self.top@+self.budget@<=u64::MAX@
            && forall<id:u64> self.rows.contains(id) ==> 0<id@ && id@<self.top@}
    }
    #[logic(open)]fn live(self,id:u64)->bool {self.rows.contains(id)}
    #[logic(open)]fn sequence(self,id:u64)->Seq<Row> {pearlite!{self.rows.get(id).unwrap_logic()}}
    #[logic(open)]fn fuel(self)->Int {pearlite!{self.budget@}}
}
impl Storage for WitnessStorage {
    #[requires(self.valid() && self.fuel()>0 && valid_node(*node,*self))]
    #[requires(4usize<=fanout && fanout<=32usize && fanout@%2==0 && node.entries@.len()<fanout@)]
    #[ensures(result!=0u64 && (^self).live(result) && !self.live(result))]
    #[ensures((^self).sequence(result)==node_sequence(*node,*self))]
    #[ensures((^self).fuel()==self.fuel()-1 && (^self).valid())]
    #[ensures(forall<id:u64> self.live(id) ==> (^self).live(id) && (^self).sequence(id)==self.sequence(id))]
    fn allocate_node(&mut self,node:&Node,fanout:usize)->u64 {
        let block=self.top;
        let sequence=snapshot!(node_sequence(*node,*self));
        self.rows=snapshot!(self.rows.insert(block,*sequence));
        self.top+=1;
        self.budget-=1;
        block
    }
}
pub fn reachable_different_shapes() {
    let mut rows:Vec<Row>=Vec::new();
    #[invariant(rows@.len()==produced.len())]
    #[invariant(forall<i:Int> 0<=i && i<rows@.len() ==> rows@[i].0@==i && rows@[i].1@==i+1000)]
    for index in 0..19u64 {rows.push((index,index+1000));}
    let original=snapshot!(rows@);
    let mut input=Reader{rows,at:0};
    let neighbor=snapshot!(Seq::singleton((777u64,888u64)));
    let mut storage=WitnessStorage{top:100,budget:40,rows:snapshot!(FMap::empty().insert(99u64,*neighbor))};
    proof_assert!({power_geometry(4,1);power_geometry(4,2);power_geometry(4,3);true});
    proof_assert!(power(4,0)==1 && power(4,1)==4 && power(4,2)==16 && power(4,3)==64);
    let first=checked_build(4,2,17,true,&mut input,&mut storage);
    proof_assert!(storage.sequence(first)==original.subsequence(0,17));
    proof_assert!(input.contents()==original.subsequence(17,19));
    proof_assert!(storage.sequence(99u64)==*neighbor);
    let mut rows:Vec<Row>=Vec::new();
    #[invariant(rows@.len()==produced.len())]
    #[invariant(forall<i:Int> 0<=i && i<rows@.len() ==> rows@[i].0@==i && rows@[i].1@==i+1000)]
    for index in 0..19u64 {rows.push((index,index+1000));}
    proof_assert!(rows@.ext_eq(*original));
    let mut input=Reader{rows,at:0};
    proof_assert!({power_geometry(8,1);power_geometry(8,2);true});
    proof_assert!(power(8,0)==1 && power(8,1)==8 && power(8,2)==64);
    let second=checked_build(8,1,17,true,&mut input,&mut storage);
    proof_assert!(storage.sequence(second)==storage.sequence(first));
    proof_assert!(storage.sequence(99u64)==*neighbor && input.contents()==original.subsequence(17,19));
    EXPECT_FIRST_ROW
}
