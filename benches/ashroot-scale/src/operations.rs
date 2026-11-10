//! Narrow typed operations; protocol dispatch and admission stay outside these.
use crate::{api, config, rows::{self, Input, Model}, schema::{Spec, Score}};
use cdk_rsx_ashroot::{Database, Result, TableIn, Limits, Desc};
use cdk_rsx_store::{Access, Scope};
use core::ops::Bound::Unbounded;
fn input(request:&api::Request)->Result<api::Input>{api::input(request,0)}
macro_rules! write {
    ($name:ident,$method:ident) => {
        pub fn $name<S>(db:&Database<Spec>,scope:&Scope<'_>,request:&api::Request)->Result<api::Outcome>
        where S:TableIn<Spec,Key=u64,Backend=rows::Engine>, S::Row:Input {
            let row=S::Row::make(input(request)?)?;
            #[cfg(feature="hylix")]
            cdk_rsx_collections::hylix::ownership::scope(|owners|db.$method::<S>(scope,request.key,rows::owned(row,owners)))?;
            #[cfg(not(feature="hylix"))]
            db.$method::<S>(scope,request.key,row)?;
            Ok(api::Outcome{count:1,..Default::default()})
        }
    };
}
write!(insert,insert);write!(replace,replace);
pub fn upsert<S>(db:&Database<Spec>,scope:&Scope<'_>,request:&api::Request)->Result<api::Outcome>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>, S::Row:Input {
    let row=S::Row::make(input(request)?)?;
    #[cfg(feature="hylix")]
    let _=cdk_rsx_collections::hylix::ownership::scope(|owners|db.upsert::<S>(scope,request.key,rows::owned(row,owners)))?;
    #[cfg(not(feature="hylix"))]
    let _=db.upsert::<S>(scope,request.key,row)?;
    Ok(api::Outcome{count:1,..Default::default()})
}
pub fn remove<S>(db:&Database<Spec>,scope:&Scope<'_>,request:&api::Request)->Result<api::Outcome>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>, S::Row:Input {
    let count=db.remove::<S>(scope,request.key,limits(request))?;
    Ok(api::Outcome{count:count as u64,..Default::default()})
}
pub fn limits(request:&api::Request)->Limits{
    Limits{rows:request.row_limit as usize,edges:request.edge_limit as usize,bytes:16<<20}
}
pub fn batch<S>(db:&Database<Spec>,scope:&Scope<'_>,request:&api::Request)->Result<api::Outcome>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input{
    let last=u64::from(request.count.saturating_sub(1));
    if request.count>config::MAX_BATCH || request.input.seed.checked_add(last).is_none_or(|n|n>0x0fff_ffff) || request.key.checked_add(last).is_none(){return Err(cdk_rsx_ashroot::Error::Limit);}
    let make=|i:u64|{
        let row=S::Row::make(api::input(request,i).expect("admitted parent mode and bounded seed")).expect("bounded canonical generated row");
        (request.key+i,row)
    };
    // Validate mode once before a producer executes under the database gate.
    let _=api::input(request,0)?;
    #[cfg(feature="hylix")]
    let result=cdk_rsx_collections::hylix::ownership::scope(|owners|{
        let mut source=(0..u64::from(request.count)).map(|i|{let(id,row)=make(i);(id,rows::owned(row,owners))});
        db.insert_many::<S,_>(scope,&mut source,request.count as usize)
    });
    #[cfg(not(feature="hylix"))]
    let result={let mut source=(0..u64::from(request.count)).map(make);db.insert_many::<S,_>(scope,&mut source,request.count as usize)};
    Ok(match result{
        Ok(count)=>api::Outcome{count:count.len() as u64,..Default::default()},
        Err(error)=>api::Outcome{code:api::code(error.error),count:error.completed.len() as u64,..Default::default()},
    })
}
pub fn update_parent<S>(db:&Database<Spec>,scope:&Scope<'_>,request:&api::Request)->Result<api::Outcome>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input{
    let mut row=db.with_row::<S,_>(scope,request.key,|row|row.copied().ok_or(cdk_rsx_ashroot::Error::MissingRow))??;
    row.set_parent(request.input.parent);
    #[cfg(feature="hylix")]
    cdk_rsx_collections::hylix::ownership::scope(|owners|db.replace::<S>(scope,request.key,rows::owned(row,owners)))?;
    #[cfg(not(feature="hylix"))]db.replace::<S>(scope,request.key,row)?;
    Ok(api::Outcome{count:1,..Default::default()})
}
pub fn get<S,A:Access>(db:&Database<Spec>,access:&A,key:u64)->Result<Option<api::Row>>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input{
    db.with_row::<S,_>(access,key,|row|row.map(|row|row.summary(key)))
}
pub fn page<S,A:Access>(db:&Database<Spec>,access:&A,after:Option<u64>,limit:u16)->Result<Vec<api::Row>>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input{
    if limit>config::MAX_PAGE{return Err(cdk_rsx_ashroot::Error::Limit);}
    db.read::<S,_>(access,|mut table|table.rows((Unbounded,Unbounded),after,limit as usize,|id,row|Ok(row.summary(id))).collect())
}
pub fn status<S,A:Access>(db:&Database<Spec>,access:&A,id:u16)->Result<api::TableStatus>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input{
    db.read::<S,_>(access,|mut table|{
        let mut digest=0xcbf29ce484222325;
        let visited=table.visit_rows((Unbounded,Unbounded),None,4097,|id,row|{api::mix(&mut digest,id);api::mix(&mut digest,row.digest());Ok(())})?;
        if visited>4096{return Err(cdk_rsx_ashroot::Error::Limit);}
        let relation=config::target(id as usize);
        Ok(api::TableStatus{table:id,rows:table.len() as u64,digest,parent_table:relation.map(|(target,_)|target as u16),rule:relation.map_or(0,|(_,rule)|rule),indexes:(config::INDEXES+usize::from(relation.is_some()))as u8,row_family:if config::REPEATED{0}else{(id%6)as u8}})
    })
}
#[cfg(not(feature="indexes0"))]
pub fn score<S,A:Access>(db:&Database<Spec>,access:&A,after:Option<(Desc<u64>,u64)>,limit:u16)->Result<Vec<api::Entry>>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input,
S::Indexes:cdk_rsx_ashroot::index::IndexAt<S,cdk_rsx_ashroot::I0>,
cdk_rsx_ashroot::query::IndexDefinition<S,Score>:cdk_rsx_ashroot::index::OrderedDefinition<S,Projector=Score,Key=Desc<u64>>{
    if limit>config::MAX_PAGE{return Err(cdk_rsx_ashroot::Error::Limit);}
    db.read::<S,_>(access,|table|{
        let mut entries=[(Desc(0),0);100];
        let written=table.index::<Score>().scan((Unbounded,Unbounded),after,&mut entries[..limit as usize])?;
        Ok(entries[..written].iter().map(|(score,id)|api::Entry{score:score.0,id:*id}).collect())
    })
}
/// Bounded public evidence for every maintained ordinary and reverse index.
pub fn index_status<S,P,A:Access>(db:&Database<Spec>,access:&A,position:u8)->Result<api::IndexStatus>
where S:TableIn<Spec,Key=u64,Backend=rows::Engine>,S::Row:Input,
P:cdk_rsx_ashroot::Projection<S>,S::Indexes:cdk_rsx_ashroot::index::IndexAt<S,P::Position>,
cdk_rsx_ashroot::query::IndexDefinition<S,P>:cdk_rsx_ashroot::index::OrderedDefinition<S,Projector=P>{
    db.read::<S,_>(access,|table|{
        let index=table.index::<P>();let expected=index.len();
        if expected>4096{return Err(cdk_rsx_ashroot::Error::Limit);}
        let mut digest=0xcbf29ce484222325;let mut entries=0;
        for entry in index.entries((Unbounded,Unbounded),None,expected+1)?{
            let(key,id)=entry?;rows::digest(&mut digest,key);api::mix(&mut digest,id);entries+=1;
        }
        if entries!=expected{return Err(cdk_rsx_ashroot::Error::Corrupt);}
        Ok(api::IndexStatus{position,entries:entries as u64,digest})
    })
}
