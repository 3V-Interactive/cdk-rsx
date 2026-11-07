// Finite resource-free effect embedding; these are explicit row/backend and
// ordered/set/map laws, not any SDK Store or allocator implementation.
use std::cell::RefCell;
use core::marker::PhantomData;
const N:usize=3;const TABLE:usize=0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Row{a:u8,b:u8,a_set:bool,b_set:bool,base:u8,payload:u8,require_pair:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Ordered{entries:[Option<u8>;N]}

struct Affected([bool;N]);
impl Affected{fn insert(&mut self,id:u8){self.0[id as usize]=true;}fn contains(&self,id:&u8)->bool{self.0[*id as usize]}}
impl FromIterator<u8> for Affected{fn from_iter<T:IntoIterator<Item=u8>>(iter:T)->Self{let mut out=Self([false;N]);for id in iter{out.insert(id);}out}}
struct KeyOwners([Option<u8>;4]);
impl KeyOwners{fn new()->Self{Self([None;4])}fn insert(&mut self,key:u8,id:u8)->Option<u8>{core::mem::replace(&mut self.0[key as usize],Some(id))}}
trait Projection{fn project(row:&Row)->Result<Option<u8>>;}
struct Nullable<const I:usize>;struct Score;
impl<const I:usize> Projection for Nullable<I>{fn project(row:&Row)->Result<Option<u8>>{Ok(if I==0{row.a_set.then_some(row.a)}else{row.b_set.then_some(row.b)})}}
impl<const I:usize> Nullable<I>{fn preview<T>(row:&Row,read:impl FnOnce(&Row)->Result<T>)->Result<T>{let mut candidate=*row;Self::clear(&mut candidate);read(&candidate)}fn clear(row:&mut Row){if I==0{row.a_set=false}else{row.b_set=false}}}
impl Projection for Score{fn project(row:&Row)->Result<Option<u8>>{Ok(Some(row.base+if row.a_set{2}else{0}+if row.b_set{1}else{0}))}}
struct Position<const I:usize>;impl<const I:usize> Position<I>{const INDEX:usize=I;}
struct Schema;struct Unique;struct Foreign<const I:usize>;struct Action<const I:usize>;
struct Indexes;struct BTail;struct UniqueTail;struct Nil;
type IndexState=(Ordered,(Ordered,(Ordered,())));type Delta=(Change<u8>,(Change<u8>,(Change<u8>,())));
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct State{rows:[Option<Row>;N],indexes:IndexState}
struct Handles{state:RefCell<State>}
struct Database{handles:Handles}
struct Context<'a>(PhantomData<&'a ()>);struct Scope<'a>(PhantomData<&'a ()>);struct Permit;const PERMIT:Permit=Permit;
struct Backend;struct Child;struct Head;
impl Backend{
 fn read<T>(_:&Permit,reference:&Handles,_:&Scope<'_>,read:impl FnOnce(&State)->Result<T>)->Result<T>{read(&reference.state.borrow())}
 fn write<T>(_:&Permit,reference:&Handles,_:&Scope<'_>,write:impl FnOnce(&mut State)->Result<T>)->Result<T>{write(&mut reference.state.borrow_mut())}
}

fn validate(row:&Row)->Result<()>{if row.require_pair&&row.a_set!=row.b_set{Err(Error::InvalidKey)}else{Ok(())}}
impl Child{
 fn prepare_nulls(reference:&Handles,scope:&Scope<'_>,edits:&[Nullify<u8>],deleted:&[RowId<u8>],context:&mut Context<'_>,budget:&mut usize,limits:Limits,check:&mut impl FnMut(RowId<u8>,&mut Context<'_>)->Result<bool>)->Result<Vec<PreparedChange>>{Head::prepare_nulls(reference,scope,edits,deleted,context,budget,limits,check)}
 fn erase(reference:&Handles,scope:&Scope<'_>,row:RowId<u8>,context:&mut Context<'_>)->Result<()>{Head::erase(reference,scope,row.key,context)}
 fn remove_null_old(reference:&Handles,scope:&Scope<'_>,changes:&[PreparedChange])->Result<()>{Head::remove_null_old(reference,scope,changes)}
 fn apply_nulls(reference:&Handles,scope:&Scope<'_>,changes:Vec<PreparedChange>,context:&mut Context<'_>)->Result<usize>{Head::apply_nulls(reference,scope,changes,context)}
 fn exists(reference:&Handles,_:&Scope<'_>,row:RowId<u8>,_:&mut Context<'_>)->Result<bool>{Ok(row.table==TABLE&&reference.state.borrow().rows[row.key as usize].is_some())}
}
fn initial_group(payloads:[u8;N])->Database{
 let root=Row{a:0,b:0,a_set:false,b_set:false,base:0,payload:payloads[0],require_pair:false};
 let survivor=Row{a:0,b:0,a_set:true,b_set:true,base:0,payload:payloads[1],require_pair:true};
 let neighbor=Row{a:0,b:0,a_set:false,b_set:false,base:1,payload:payloads[2],require_pair:false};
 Database{handles:Handles{state:RefCell::new(State{rows:[Some(root),Some(survivor),Some(neighbor)],indexes:(Ordered{entries:[None,Some(0),None]},(Ordered{entries:[None,Some(0),None]},(Ordered{entries:[Some(0),Some(3),Some(1)]},())))})}}
}

include!("grouped_ordered.rs");
include!("grouped_rows.rs");
