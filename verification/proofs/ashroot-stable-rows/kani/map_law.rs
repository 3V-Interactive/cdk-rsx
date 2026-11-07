// Affine two-key Map ownership contract, not a packed-node refinement.
// Stored descriptors are actual row owners; get constructs a distinct inert
// decoded snapshot and never manufactures an Owned or ContextLoan.
struct Encoded<I>(I);
struct StableRows{entries:OwnerMap}
struct OwnerMap{first:Option<Row>,neighbor:Option<Row>}
struct Snapshot<'a>{value:Row,borrowed:core::marker::PhantomData<&'a Row>}
impl core::ops::Deref for Snapshot<'_>{type Target=Row;fn deref(&self)->&Row{&self.value}}
impl OwnerMap {
 fn new()->Self{Self{first:None,neighbor:None}}
 fn slot(&self,key:u8)->&Option<Row>{match key{0=>&self.first,1=>&self.neighbor,_=>panic!("outside admitted map-law keys")}}
 fn slot_mut(&mut self,key:u8)->&mut Option<Row>{match key{0=>&mut self.first,1=>&mut self.neighbor,_=>panic!("outside admitted map-law keys")}}
 fn get(&self,key:&Encoded<u8>)->Option<Snapshot<'_>>{self.slot(key.0).as_ref().map(|row|{
  let mut bytes=[0u8;17];row.encode(&mut bytes);
  Snapshot{value:Row::decode(&bytes).unwrap(),borrowed:core::marker::PhantomData}
 })}
 fn insert(&mut self,key:Encoded<u8>,row:Row)->Option<Row>{
  assert!(context::fixture_loans()==2,"actual incoming source token remains live through map installation");
  self.slot_mut(key.0).replace(row)
 }
 fn remove(&mut self,key:&Encoded<u8>)->Option<Row>{self.slot_mut(key.0).take()}
}
