// Affine two-key Map ownership contract, not a packed-node refinement.
// Stored descriptors are actual row owners; get constructs a distinct inert
// decoded snapshot and never manufactures an Owned or ContextLoan.
struct Encoded<I>(I);
struct StableRows{entries:OwnerMap}
struct OwnerMap{first:Option<Row>,neighbor:Option<Row>,fail_publish:bool}
struct Snapshot<'a>{value:Row,borrowed:core::marker::PhantomData<&'a Row>}
impl core::ops::Deref for Snapshot<'_>{type Target=Row;fn deref(&self)->&Row{&self.value}}
impl OwnerMap {
 fn new()->Self{Self{first:None,neighbor:None,fail_publish:false}}
 fn slot(&self,key:u8)->&Option<Row>{match key{0=>&self.first,1=>&self.neighbor,_=>panic!("outside admitted map-law keys")}}
 fn slot_mut(&mut self,key:u8)->&mut Option<Row>{match key{0=>&mut self.first,1=>&mut self.neighbor,_=>panic!("outside admitted map-law keys")}}
 fn get(&self,key:&Encoded<u8>)->Option<Snapshot<'_>>{self.slot(key.0).as_ref().map(|row|{
  let mut bytes=[0u8;17];row.encode(&mut bytes);
  Snapshot{value:Row::decode(&bytes).unwrap(),borrowed:core::marker::PhantomData}
 })}
 fn insert_in(&mut self,_storage:&mut dyn Storage,key:Encoded<u8>,value:Row)->Result<Option<Row>>{
  assert!(context::fixture_loans()==2,"actual incoming source token remains live through map installation");
  let old=self.slot_mut(key.0).replace(value);
  if self.fail_publish {return Err(Error::Bounds)}
  Ok(old)
 }
 fn remove_entry(&mut self,key:&Encoded<u8>)->Option<(Encoded<u8>,Row)>{self.slot_mut(key.0).take().map(|row|(Encoded(key.0),row))}
}
impl Codec for Encoded<u8>{const SIZE:usize=1;const __CODEC_POLICY:[u8;32]=[1;32];fn encode(&self,out:&mut[u8]){self.0.encode(out)}fn decode(bytes:&[u8])->Result<Self>{Ok(Self(u8::decode(bytes)?))}}
unsafe impl HylixValue for Encoded<u8>{fn retire(self,_:&mut dyn Storage)->Result<()>{Ok(())}}
