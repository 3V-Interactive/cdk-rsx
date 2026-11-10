#![feature(allocator_ext,core_intrinsics,rustc_attrs,type_info,arbitrary_self_types_pointers)]
#![allow(internal_features)]
use cdk_rsx_ashroot::{Database,DatabaseSpec,Error,Foreign,I0,I1,I2,Limits,NullableProjection,Projection,RemoveOutcome,Result,SetNull,TableSpec,Unique,backend::{Nyxus,Resources}};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Actor,ReadScope,Scope};
use core::ops::Bound::Unbounded;
const POLICY:[u8;32]=cdk_rsx_memory_abi::semantic_source("relationship-delete-native-v1",&[include_str!("lib.rs")]);
#[derive(Clone,Copy,Debug,PartialEq,Eq,NyxusData)]
struct Row{a:u64,b:u64,a_set:bool,b_set:bool,base:u8,payload:u8,require_pair:bool}
impl Row{fn new(a_set:bool,b_set:bool,base:u8,payload:u8,require_pair:bool)->Self{Self{a:0,b:0,a_set,b_set,base,payload,require_pair}}}
struct Rows;struct App;struct A;struct B;struct Score;
unsafe impl TableSpec for Rows{
 type Key=u64;type Row=Row;type Backend=Nyxus;type Position=I0;
 type Indexes=cdk_rsx_ashroot::list![Foreign<A,Rows,SetNull>,Foreign<B,Rows,SetNull>,Unique<Score>];
 const POLICY:[u8;32]=POLICY;
 fn validate(row:&Row)->Result<()>{if row.require_pair&&row.a_set!=row.b_set{Err(Error::InvalidKey)}else{Ok(())}}
}
impl DatabaseSpec for App{type Key=u64;type Tables=cdk_rsx_ashroot::list![Rows];const POLICY:[u8;32]=POLICY;}
macro_rules! nullable{
 ($name:ident,$position:ty,$flag:ident,$key:ident)=>{
  impl Projection<Rows> for $name{type Key=u64;type Position=$position;const POLICY:[u8;32]=POLICY;fn project(row:&Row)->Result<Option<u64>>{Ok(row.$flag.then_some(row.$key))}}
  // SAFETY: resource-free Copy preview changes only its nullable flag; clear
  // applies that exact change. No decoded owner is cloned or retired here.
  unsafe impl NullableProjection<Rows> for $name{
   fn preview<T>(row:&Row,read:impl FnOnce(&Row)->Result<T>)->Result<T>{let mut candidate=*row;Self::clear(&mut candidate);read(&candidate)}
   fn clear(row:&mut Row){row.$flag=false;}
  }
 };
}
nullable!(A,I0,a_set,a);nullable!(B,I1,b_set,b);
impl Projection<Rows> for Score{type Key=u8;type Position=I2;const POLICY:[u8;32]=POLICY;fn project(row:&Row)->Result<Option<u8>>{Ok(Some(row.base+if row.a_set{2}else{0}+if row.b_set{1}else{0}))}}
mod root{
 use super::*;use cdk_rsx_store::Store;
 cdk_rsx_store::module_memory!{owner=crate::root,data=(),dependencies=[POLICY];pub(crate) struct Memory;pub struct Children{db:cdk_rsx_ashroot::Memory<App>}}
 pub fn install()->(Actor<Memory>,Database<App>){
  let actor=Store::default().install(&KEY,|scope|{let root=scope.create(&KEY,())?;root.reference().children(scope,&KEY)?.db.attach(scope,Database::create(scope,&Resources::default()).unwrap())?;Ok(root)}).unwrap();
  let db=actor.read(|scope,root|{let reference=root.children(scope,&KEY)?.db.reference(scope)?.unwrap();Ok(Database::bind(scope,reference,Resources::default()).unwrap())}).unwrap();(actor,db)
 }
}
#[derive(Debug,PartialEq,Eq)]struct Snapshot{rows:[Option<Row>;3],unique:Vec<(u8,u64)>,a:Vec<(u64,u64)>,b:Vec<(u64,u64)>}
struct Fixture{actor:Actor<root::Memory>,db:Database<App>}
impl Fixture{
 fn new(rows:[Row;3])->Self{let(actor,db)=root::install();let f=Self{actor,db};for(id,row)in rows.into_iter().enumerate(){f.write(|scope|f.db.insert::<Rows>(scope,id as u64,row)).unwrap();}f}
 fn write<T>(&self,run:impl for<'s> FnOnce(&Scope<'s>)->Result<T>)->Result<T>{self.actor.with(|scope,_|Ok(run(scope))).unwrap()}
 fn read<T>(&self,run:impl for<'s> FnOnce(&ReadScope<'s>)->Result<T>)->Result<T>{self.actor.read(|scope,_|Ok(run(scope))).unwrap()}
 fn remove(&self)->Result<RemoveOutcome>{self.write(|scope|self.db.remove_with_effects::<Rows>(scope,0,Limits::default()))}
 fn snapshot(&self)->Snapshot{self.read(|scope|self.db.read::<Rows,_>(scope,|table|{
  let mut rows=[None;3];for id in 0..3{rows[id]=table.with_row(id as u64,|row|row.copied())?;}
  let mut unique=[(0u8,0u64);4];let n=table.index::<Score>().scan((Unbounded,Unbounded),None,&mut unique)?;let unique=unique[..n].to_vec();
  let mut a=[(0u64,0u64);4];let n=table.index::<A>().scan((Unbounded,Unbounded),None,&mut a)?;let a=a[..n].to_vec();
  let mut b=[(0u64,0u64);4];let n=table.index::<B>().scan((Unbounded,Unbounded),None,&mut b)?;let b=b[..n].to_vec();
  Ok(Snapshot{rows,unique,a,b})
 })).unwrap()}
}
#[test]
fn actual_database_group_clears_both_fields_and_reuses_deleted_unique_key(){
 let mut row=Row::new(true,true,0,255,true);let neighbor=Row::new(false,false,1,17,false);
 let f=Fixture::new([Row::new(false,false,0,0,false),row,neighbor]);
 let mut partial=row;partial.a_set=false;assert_eq!(<Rows as TableSpec>::validate(&partial),Err(Error::InvalidKey));assert_eq!(Score::project(&partial),Ok(Some(1)));
 assert_eq!(f.remove(),Ok(RemoveOutcome{deleted:1,nullified:1}));row.a_set=false;row.b_set=false;
 assert_eq!(f.snapshot(),Snapshot{rows:[None,Some(row),Some(neighbor)],unique:vec![(0,1),(1,2)],a:vec![],b:vec![]});
}
#[test]
fn actual_unaffected_unique_owner_refuses_before_primary_or_index_mutation(){
 let f=Fixture::new([Row::new(false,false,2,11,false),Row::new(true,true,0,22,true),Row::new(false,false,0,33,false)]);let before=f.snapshot();
 assert_eq!(f.remove(),Err(Error::Unique{index:2}));assert_eq!(f.snapshot(),before);
 // A second normal call still reaches the healthy gate and the same refusal.
 assert_eq!(f.remove(),Err(Error::Unique{index:2}));assert_eq!(f.snapshot(),before);
}
#[test]
fn actual_two_new_null_candidates_collide_only_in_global_batch_validation(){
 let f=Fixture::new([Row::new(false,false,3,44,false),Row::new(true,false,0,55,false),Row::new(false,true,0,66,false)]);let before=f.snapshot();
 assert_eq!(f.remove(),Err(Error::Unique{index:2}));assert_eq!(f.snapshot(),before);
}
struct Graph{key:u8,restrict:bool}
impl cdk_rsx_ashroot::planner::Graph<u8> for Graph{
 fn exists(&self,row:cdk_rsx_ashroot::RowId<u8>)->Result<bool>{Ok(row.key==self.key&&row.table<2)}
 fn incoming(&self,row:cdk_rsx_ashroot::RowId<u8>,mut visit:impl FnMut(cdk_rsx_ashroot::planner::Dependent<u8>)->Result<()>)->Result<()>{
  use cdk_rsx_ashroot::{DeleteRule,RowId};use cdk_rsx_ashroot::planner::Dependent;
  if row.table==0{if self.restrict{return visit(Dependent{row,index:0,rule:DeleteRule::Restrict})}
   let row=RowId{table:1,key:self.key};visit(Dependent{row,index:0,rule:DeleteRule::SetNull})?;visit(Dependent{row,index:1,rule:DeleteRule::SetNull})?;visit(Dependent{row,index:2,rule:DeleteRule::Cascade})?;
  }Ok(())
 }
}
#[test]
fn actual_planner_later_cascade_removes_intents_but_retains_logical_work(){
 let graph=Graph{key:255,restrict:false};let root=cdk_rsx_ashroot::RowId{table:0,key:255};let plan=cdk_rsx_ashroot::planner::plan(&graph,[root],Limits{rows:2,edges:3,bytes:176}).unwrap();
 assert_eq!(plan.rows(),&[root,cdk_rsx_ashroot::RowId{table:1,key:255}]);assert!(plan.nullifies().is_empty());assert_eq!(plan.logical_bytes(),176);
 assert_eq!(core::mem::size_of::<cdk_rsx_ashroot::RowId<u8>>(),16);assert_eq!(core::mem::size_of::<cdk_rsx_ashroot::planner::Nullify<u8>>(),24);
}
#[test]
fn actual_planner_restrict_refuses_even_an_already_visited_identity(){
 let graph=Graph{key:255,restrict:true};let root=cdk_rsx_ashroot::RowId{table:0,key:255};
 assert!(matches!(cdk_rsx_ashroot::planner::plan(&graph,[root],Limits::default()),Err(Error::Restricted{table:0})));
}
