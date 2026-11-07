// Explicit finite lower Map/range, ordered-index and backend laws. Physical
// packed Map/Arena refinement is not supplied by these executable instances.
use core::{marker::PhantomData,ops::Bound::{self,Unbounded}};
const N:usize=3;const TABLE:usize=1;
type Rows=StableRows;
struct Range<'a>{map:&'a OwnerMap,next:u8,bounds:(Bound<Encoded<u8>>,Bound<Encoded<u8>>)}
impl OwnerMap {
 fn len(&self)->usize{usize::from(self.first.is_some())+usize::from(self.neighbor.is_some())}
 fn range(&self,bounds:(Bound<Encoded<u8>>,Bound<Encoded<u8>>))->Range<'_>{Range{map:self,next:0,bounds}}
}
impl<'a> Iterator for Range<'a>{
 type Item=(Encoded<u8>,Snapshot<'a>);
 fn next(&mut self)->Option<Self::Item>{
  while self.next<2{let id=self.next;self.next+=1;
   let low=match &self.bounds.0{Unbounded=>true,Bound::Included(x)=>id>=x.0,Bound::Excluded(x)=>id>x.0};
   let high=match &self.bounds.1{Unbounded=>true,Bound::Included(x)=>id<=x.0,Bound::Excluded(x)=>id<x.0};
   if low&&high{if let Some(value)=self.map.get(&Encoded(id)){
    ROW_VISITS.with(|n|n.set(n.get()+1));return Some((Encoded(id),value));
   }}
  }None
 }
}
std::thread_local!{static ROW_VISITS:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};}
impl Codec for StableRows{
 const SIZE:usize=0;const __CODEC_POLICY:[u8;32]=[0;32];
 fn encode(&self,_:&mut[u8]){panic!("fixture carrier codec is outside the selected operations")}
 fn decode(_:&[u8])->Result<Self>{Err(Error::Bounds)}
}
unsafe impl HylixValue for StableRows{
 fn retire(self,storage:&mut dyn Storage)->Result<()>{
  if let Some(row)=self.entries.first{row.retire(storage)?;}
  if let Some(row)=self.entries.neighbor{row.retire(storage)?;}Ok(())
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct Ordered{entries:[Option<u8>;N]}
impl Ordered{
 fn new()->Self{Self{entries:[None;N]}}
 fn clear(&mut self){self.entries=[None;N];}
 fn insert(&mut self,key:u8,id:u8){assert!(self.entries[id as usize].is_none(),"REBUILD_OWNER_FRESH_INDEX_PAIR");self.entries[id as usize]=Some(key);}
 fn remove(&mut self,key:u8,id:u8){if self.entries[id as usize]==Some(key){self.entries[id as usize]=None;}}
 fn conflict(&self,key:u8,skip:Option<u8>)->Option<u8>{for id in 0..N{if Some(id as u8)!=skip&&self.entries[id]==Some(key){return Some(id as u8);}}None}
 fn equal(&self,key:u8,mut visit:impl FnMut(u8)->AppResult<()>)->AppResult<()>{for id in 0..N{if self.entries[id]==Some(key){visit(id as u8)?;}}Ok(())}
}
trait Projection{fn project(row:&Row)->AppResult<Option<u8>>;}
struct Score;struct Country;struct Organization;
impl Projection for Score{fn project(row:&Row)->AppResult<Option<u8>>{Ok(Some(row.scalar))}}
impl Projection for Country{fn project(row:&Row)->AppResult<Option<u8>>{Ok(Some(row.scalar%3))}}
impl Projection for Organization{fn project(_:&Row)->AppResult<Option<u8>>{Ok(None)}}
struct ScorePosition;impl ScorePosition{const INDEX:usize=0;}
struct CountryPosition;impl CountryPosition{const INDEX:usize=1;}
struct OrganizationPosition;impl OrganizationPosition{const INDEX:usize=2;}
struct Unique;struct CountryForeign;struct OrganizationForeign;struct Chain;struct CountryTail;struct OrganizationTail;struct Nil;struct Indexes;struct NoIndexes;
type IndexState=(Ordered,(Ordered,(Ordered,())));
type Delta=(Change<u8>,(Change<u8>,(Change<u8>,())));
struct State{rows:Rows,indexes:IndexState}
fn validate(row:&Row)->AppResult<()>{if byte(row)==row.scalar{Ok(())}else{Err(AppError::InvalidKey)}}
struct Permit;const PERMIT:Permit=Permit;
trait Access{}struct Read;impl Access for Read{}
type Reference<'a>=&'a State;
struct Backend;
impl Backend{fn read<S,T>(_:&Permit,state:&S,_:&impl Access,read:impl FnOnce(&S)->AppResult<T>)->AppResult<T>{read(state)}}
struct Handles{tables:[[bool;N];3],lookups:std::cell::Cell<u8>}
struct All;
impl All{fn exists(all:&Handles,_:&impl Access,row:RowId<u8>,_:&mut Context<'_>)->AppResult<bool>{all.lookups.set(all.lookups.get()+1);Ok(row.table<3&&(row.key as usize)<N&&all.tables[row.table][row.key as usize])}}
struct Recode<F>(F);struct Reindex;
struct Sink<'a,'r>{id:u8,state:&'a mut State,context:&'a mut Context<'r>,stored:bool}
fn exact_indexes(state:&State,value:u8)->bool{state.indexes.0.entries==[Some(value),None,None]&&state.indexes.1.0.entries==[Some(value%3),None,None]&&state.indexes.1.1.0.entries==[None;N]}
