//! Declarative root ownership and common protocol work; typed operations are narrow.
#[cfg_attr(not(feature="v2"),cdk_rsx::root(state=App,error=cdk_rsx_ashroot::Error,init=install,restore=reopen,policies=[crate::config::POLICY,memory::current::HYLIX_CONTRACT]))]
#[cfg_attr(feature="v2",cdk_rsx::root(state=App,error=cdk_rsx_ashroot::Error,init=install,restore=reopen,policies=[crate::config::POLICY,memory::current::HYLIX_CONTRACT],previous=[memory::v1::Memory]))]
pub mod memory;
mod storage;
use crate::{api,config,dispatch,operations,schema};
use cdk_rsx_ashroot::{Database,Result};
use cdk_rsx_store::{Access,Actor,Scope};
#[cdk_rsx::service(actor=actor,error=cdk_rsx_ashroot::Error)]
pub(crate) struct App{
    actor:Actor<memory::Memory>,
    database:Database<schema::Spec>,
    resources:storage::Resources,
}
impl App{
    fn bind(actor:Actor<memory::Memory>,resources:storage::Resources)->Result<Self>{
        let database=actor.read(|scope,root|{
            let child=root.children(scope,&memory::KEY)?.database.reference(scope)?.ok_or(cdk_rsx_store::Error::NotInstalled)?;
            Ok(Database::bind(scope,child,resources.database.clone()))
        })??;
        Ok(Self::new(actor,database,resources))
    }
}
impl<A:Access>AppView<'_,A>{
    pub fn get(&self,table:u16,key:u64)->Result<Option<api::Row>>{dispatch::get(&self.service.database,self.access(),table,key)}
    pub fn page(&self,table:u16,after:Option<u64>,limit:u16)->Result<Vec<api::Row>>{dispatch::page(&self.service.database,self.access(),table,after,limit)}
    pub fn score(&self,table:u16,after:Option<(u64,u64)>,limit:u16)->Result<Vec<api::Entry>>{
        #[cfg(feature="indexes0")] {let _=(table,after,limit);Err(cdk_rsx_ashroot::Error::InvalidKey)}
        #[cfg(not(feature="indexes0"))] {dispatch::score(&self.service.database,self.access(),table,after.map(|(score,id)|(cdk_rsx_ashroot::Desc(score),id)),limit)}
    }
    pub fn indexes(&self,table:u16)->Result<Vec<api::IndexStatus>>{dispatch::indexes(&self.service.database,self.access(),table)}
    pub fn inspect(&self)->Result<Vec<api::TableStatus>>{
        (0..config::TABLES).map(|table|dispatch::status(&self.service.database,self.access(),table as u16)).collect()
    }
}
impl AppView<'_,Scope<'_>>{
    pub fn run(&self,request:api::Request)->Result<api::Outcome>{
        use api::op;
        let start=api::counter();
        let result=match request.operation{
            op::EMPTY=>Ok(api::Outcome::default()),
            op::INSERT=>dispatch::insert(&self.service.database,self.access(),request.table,&request),
            op::REPLACE=>dispatch::replace(&self.service.database,self.access(),request.table,&request),
            op::UPSERT=>dispatch::upsert(&self.service.database,self.access(),request.table,&request),
            op::REMOVE=>dispatch::remove(&self.service.database,self.access(),request.table,&request),
            op::INSERT_MANY=>dispatch::batch(&self.service.database,self.access(),request.table,&request),
            op::UPDATE_PARENT=>dispatch::update_parent(&self.service.database,self.access(),request.table,&request),
            op::CLEAR_ALL=>self.service.database.clear_all(self.access(),operations::limits(&request)).map(|count|api::Outcome{count:count as u64,..Default::default()}),
            _=>Err(cdk_rsx_ashroot::Error::InvalidKey),
        };
        let mut outcome=result.unwrap_or_else(|error|api::Outcome{code:api::code(error),..Default::default()});
        core::hint::black_box(&outcome);outcome.api_instructions=api::counter().saturating_sub(start);Ok(outcome)
    }
}
pub fn info()->api::Info{
    let mut digest=0u64;for value in schema::POLICY{api::mix(&mut digest,value as u64);}
    api::Info{tables:config::TABLES as u16,base_indexes:config::INDEXES as u8,foreign_indexes:config::relation_count()as u16,repeated:config::REPEATED,engine:if cfg!(feature="hylix"){"hylix"}else if cfg!(feature="minima"){"minima"}else{"nyxus"}.into(),version:config::VERSION,schema_digest:digest,public_methods:config::PUBLIC_METHODS,named_dtos:config::NAMED_DTOS,extra_methods:config::EXTRA_METHODS}
}
fn fresh()->Result<App>{
    let(store,resources)=storage::install()?;
    let actor=store.install(&memory::KEY,|scope|{
        let root=scope.create(&memory::KEY,resources.data())?;
        let database=Database::<schema::Spec>::create(scope,&resources.database).unwrap_or_else(|e|panic!("scale database construction: {e:?}"));
        root.reference().children(scope,&memory::KEY)?.database.attach(scope,database)?;
        Ok(root)
    })?;
    App::bind(actor,resources)
}
fn install(():())->Result<()>{save(fresh()?);Ok(())}
fn reopen()->Result<()>{
    #[cfg(target_family="wasm")]{
        let store=unsafe{cdk_rsx_store::Store::reopen()}?;
        use cdk_rsx_store::ModuleMemory;
        let source_version=if store.root_contract()?==<memory::v1::Memory as ModuleMemory>::CONTRACT{1}else{2};
        let(store,resources)=storage::reopen(store,source_version)?;
        #[cfg(feature="v2")]
        let actor=if source_version==1{memory::v2::upgrade(store.open(&memory::v1::KEY)?,&resources.database)?}else{store.open(&memory::KEY)?};
        #[cfg(not(feature="v2"))]let actor=store.open(&memory::KEY)?;
        save(App::bind(actor,resources)?);Ok(())
    }
    #[cfg(not(target_family="wasm"))]Err(cdk_rsx_store::Error::NotInstalled.into())
}

#[cfg(all(test,not(target_family="wasm")))]
mod tests;
