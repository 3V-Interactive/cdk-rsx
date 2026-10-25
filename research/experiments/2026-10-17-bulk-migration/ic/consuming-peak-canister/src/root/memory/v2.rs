use super::v1;
use cdk_rsx_collections::{Map,UpgradeCollections};
use cdk_rsx_store::{MemoryContract,Persistent,Result,Storage,StoreRead,StoreWrite};
pub(crate) type Scalar=u64;
pub(crate) type Payload=(u64,[u8;2048]);
#[derive(Persistent,MemoryContract)]
pub struct Memory {
    pub(crate) items:Map<u64,Scalar>,
    pub(crate) changed:Map<u64,Payload>,
    pub(crate) kept:Map<u64,[u8;2048]>,
    pub(crate) kept_alias:Option<Map<u64,[u8;2048]>>,
    pub(crate) changed_alias:Option<Map<u64,Payload>>,
    pub(crate) forbidden_source:Option<Map<u64,v1::Payload>>,
    pub(crate) proof:[u64;4],
}
pub fn new(write:&mut impl StoreWrite)->Result<Memory> {
    write.with_storage(if cfg!(feature="stable") {Storage::Stable} else {Storage::Retained},|write| {
        let kept=Map::new(write)?;
        Ok(Memory {items:Map::new(write)?,changed:Map::new(write)?,kept,kept_alias:Some(kept),changed_alias:None,forbidden_source:None,proof:[0;4]})
    })
}
fn mapped(v:v1::Payload)->Result<Payload> {
    let key=u64::from_le_bytes(v[..8].try_into().unwrap());let mut bytes=v;
    for b in &mut bytes {*b^=0xa5;}
    Ok((key*17+3,bytes))
}
fn source_proof(read:&dyn StoreRead,old:&v1::Memory)->Result<[u64;4]> {
    let n=old.changed.len(read)?;
    let value=|key|->Result<u64> {Ok(old.changed.get(read,&key)?.map(|v|u64::from_le_bytes(v[..8].try_into().unwrap())).unwrap_or(0))};
    Ok([n,value(0)?,value(n/2)?,value(n.saturating_sub(1))?])
}
#[cfg(not(feature="consuming"))]
cdk_rsx_store::actor_memory!(Memory,from v1::Memory=>upgrade);
#[cfg(not(feature="consuming"))]
fn upgrade(cx:&mut cdk_rsx_store::module::UpgradeContext<'_>,old:&v1::Memory)->Result<Memory> {
    let proof=source_proof(cx.read(),old)?;
    let changed=cx.rebuild_map(old.changed,mapped)?;
    cdk_rsx_store::storage::research::resources(old.changed.id(),changed.id());
    // Replayable declarations can still inspect the whole original source.
    assert_eq!(source_proof(cx.read(),old)?,proof);
    Ok(Memory {items:old.items,changed,kept:old.kept,kept_alias:old.kept_alias,
        changed_alias:old.changed_alias.map(|m|cx.rebuild_map(m,mapped)).transpose()?,
        forbidden_source:None,proof})
}
#[cfg(feature="consuming")]
cdk_rsx_store::actor_memory!(Memory,consuming from v1::Memory=>upgrade);
#[cfg(feature="consuming")]
fn upgrade(cx:&mut cdk_rsx_store::module::consuming::Context<'_>,old:&v1::Memory)->Result<Memory> {
    use cdk_rsx_collections::map::consuming::MapConsumption;
    let proof=source_proof(cx.read(),old)?;
    let adapter=MapConsumption::new(old.changed,mapped);
    #[cfg(any(feature="fail-first",feature="fail-middle",feature="fail-last"))]
    let adapter=adapter.with_observer(|p:cdk_rsx_collections::map::consuming::Progress| {
        let fail=(cfg!(feature="fail-first") && p.leaves==1)
            || (cfg!(feature="fail-middle") && p.entries>=p.total.div_ceil(2))
            || (cfg!(feature="fail-last") && p.entries==p.total);
        if fail {cdk_rsx::api::trap(&format!("intentional consumed leaf trap: leaves={} entries={} total={}",p.leaves,p.entries,p.total));}
        Ok(())
    });
    let changed=cx.consume(adapter)?;
    cdk_rsx_store::storage::research::resources(old.changed.id(),changed.id());
    // Target creation alone does not invalidate declaration-phase source reads.
    assert_eq!(source_proof(cx.read(),old)?,proof);
    Ok(Memory {items:old.items,changed,kept:old.kept,kept_alias:old.kept_alias,changed_alias:None,
        forbidden_source:if cfg!(feature="adopt-source") {Some(old.changed)} else {None},proof})
}
pub(crate) fn payload(key:u64)->Payload {
    let mut bytes=crate::catalog::bytes(key);for b in &mut bytes {*b^=0xa5;}(key*17+3,bytes)
}
pub(crate) fn check_payload(key:u64,v:&Payload)->bool {*v==payload(key)}
