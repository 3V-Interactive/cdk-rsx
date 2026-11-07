// Explicit logical contracts: complete three-ID row traversal, pure resource-free
// projections, exact ordered pair operations, immutable table read/lookup.
// These are executable finite laws, not a proof of any engine's physical store.
use core::{marker::PhantomData, ops::Bound::{self,Unbounded}};
const N:usize=3;
const TABLE:usize=1;
#[derive(Clone,Copy,Debug,PartialEq,Eq,kani::Arbitrary)]
struct Row { score:Option<u8>, country:Option<u8>, organization:Option<u8>, valid:bool }
type Rows=[Option<Row>;N];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Ordered { entries:[Option<u8>;N] }
impl Ordered {
 fn new()->Self { Self{entries:[None;N]} }
 fn insert(&mut self,key:u8,id:u8) {
  assert!(self.entries[id as usize].is_none(),"ORDERED_FRESH_PRIMARY_PAIR");
  self.entries[id as usize]=Some(key);
 }
 fn remove(&mut self,key:u8,id:u8) { if self.entries[id as usize]==Some(key){self.entries[id as usize]=None;} }
 fn conflict(&self,key:u8,skip:Option<u8>)->Option<u8> {
  for id in 0..N {if Some(id as u8)!=skip&&self.entries[id]==Some(key){return Some(id as u8);}} None
 }
 fn equal(&self,key:u8,mut visit:impl FnMut(u8)->Result<()>)->Result<()> {
  for id in 0..N {if self.entries[id]==Some(key){visit(id as u8)?;}} Ok(())
 }
}
trait Projection {fn project(row:&Row)->Result<Option<u8>>;}
struct Score;struct Country;struct Organization;
impl Projection for Score {fn project(row:&Row)->Result<Option<u8>>{Ok(row.score)}}
impl Projection for Country {fn project(row:&Row)->Result<Option<u8>>{Ok(row.country)}}
impl Projection for Organization {fn project(row:&Row)->Result<Option<u8>>{Ok(row.organization)}}
struct ScorePosition;impl ScorePosition {const INDEX:usize=0;}
struct CountryPosition;impl CountryPosition {const INDEX:usize=1;}
struct OrganizationPosition;impl OrganizationPosition {const INDEX:usize=2;}
struct CountryTable;struct OrganizationTable;
struct Unique;struct CountryForeign;struct OrganizationForeign;
struct Chain;struct CountryTail;struct OrganizationTail;struct Nil;
struct Indexes;
type IndexState=(Ordered,(Ordered,(Ordered,())));
type Delta=(Change<u8>,(Change<u8>,(Change<u8>,())));
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct State {rows:Rows,indexes:IndexState}
struct Context<'a>{hits:[u8;N],fail_visit:Option<u8>,fail_lookup:bool,lookups:u8,marker:PhantomData<&'a ()>}
fn context()->Context<'static>{Context{hits:[0;N],fail_visit:None,fail_lookup:false,lookups:0,marker:PhantomData}}
impl Row {
 fn len(rows:&Rows)->usize {let mut count=0;for row in rows {if row.is_some(){count+=1;}}count}
 fn visit_rows(rows:&Rows,_bounds:(Bound<u8>,Bound<u8>),_after:Option<u8>,limit:usize,context:&mut Context<'_>,mut visit:impl FnMut(u8,&Row,&mut Context<'_>)->Result<()>)->Result<usize>{
  let mut count=0;
  for id in 0..N {if let Some(row)=&rows[id] {if count==limit{break;}
   if context.fail_visit==Some(id as u8){return Err(Error::Resource);}
   context.hits[id]+=1;visit(id as u8,row,context)?;count+=1;
  }} Ok(count)
 }
}
fn validate(row:&Row)->Result<()>{if row.valid{Ok(())}else{Err(Error::InvalidKey)}}
struct Permit;const PERMIT:Permit=Permit;
trait Access{}struct Read;impl Access for Read{}
type Reference<'a>=&'a State;
struct Backend;
impl Backend {fn read<S,T>(_:&Permit,state:&S,_:&impl Access,read:impl FnOnce(&S)->Result<T>)->Result<T>{read(state)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Handles { tables:[[bool;N];3] }
struct All;
impl All {
 fn exists(all:&Handles,_:&impl Access,row:RowId<u8>,context:&mut Context<'_>)->Result<bool>{
  context.lookups+=1;if context.fail_lookup{return Err(Error::Resource);}
  Ok(row.table<3&&(row.key as usize)<N&&all.tables[row.table][row.key as usize])
 }
}
struct Head;
fn valid_unique(rows:&Rows)->bool {
 for id in 0..N {if let Some(row)=rows[id]{if !row.valid{return false;}if row.score.is_some(){for other in 0..id{if rows[other].and_then(|r|r.score)==row.score{return false;}}}}}true
}
fn exact_indexes(state:&State)->bool {
 for id in 0..N {
  if state.indexes.0.entries[id]!=state.rows[id].and_then(|r|r.score){return false;}
  if state.indexes.1.0.entries[id]!=state.rows[id].and_then(|r|r.country){return false;}
  if state.indexes.1.1.0.entries[id]!=state.rows[id].and_then(|r|r.organization){return false;}
 }true
}
fn references_exist(rows:&Rows,all:&Handles)->bool {
 for row in rows {if let Some(row)=row {
  for (table,key) in [(2,row.country),(0,row.organization)] {if let Some(key)=key {if (key as usize)>=N||!all.tables[table][key as usize]{return false;}}}
 }}true
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Edges {entries:[Option<Dependent<u8>>;N],count:usize}
impl Edges {
 fn new()->Self {Self{entries:[None;N],count:0}}
 fn push(&mut self,edge:Dependent<u8>)->Result<()> {
  assert!(self.count<N,"REVERSE_OUTPUT_CAPACITY");self.entries[self.count]=Some(edge);self.count+=1;Ok(())
 }
}

// The parent schemas have no incoming indexes; the complete compiled group
// still visits both table heads and reaches the middle indexed child.
struct EmptyState{indexes:()}
struct EmptyHead<const P:usize>;struct NoIndexes;struct End;struct Last;struct Middle;struct Children;
type LastHandles<'a>=(&'a EmptyState,());
type MiddleHandles<'a>=(&'a State,LastHandles<'a>);
type ChildHandles<'a>=(&'a EmptyState,MiddleHandles<'a>);
