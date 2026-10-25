//! Research-only allocator probe: generated lifecycle with raw Store scenarios.
pub mod root;

#[cfg(target_arch = "wasm64")]
mod raw {
    use crate::root::memory::v1::Memory;
    use cdk_rsx_store::{module::Module, storage::{AllocationGroup, AllocationRole}, BlockId, Error, Result, Storage, StoreRead, StoreWrite};
    fn module(store:&cdk_rsx::Store<cdk_rsx::CanisterMemory>) -> Module<Memory> {cdk_rsx::checked(Module::open(store))}
    fn block(words:[u64;2]) -> BlockId {BlockId {offset:words[0],incarnation:words[1]}}
    fn words(block:BlockId) -> [u64;2] {[block.offset,block.incarnation]}
    fn saved(store:&cdk_rsx::Store<cdk_rsx::CanisterMemory>) -> Memory {cdk_rsx::checked(module(store).read(store,|_,m|Ok(m.clone())))}
    pub fn setup(case:u8) {
        assert!(case<=10);
        cdk_rsx::with_store(|store| {
            let root=module(store);
            cdk_rsx::checked(root.update(store,|write,m| {
                assert!(m.source.is_none());
                write.set_storage(if cfg!(feature="stable") {Storage::Stable} else {Storage::Retained})?;
                let source=write.create(917,1)?;let target=write.create(918,1)?;
                m.source=Some(source);m.target=Some(target);m.case=case;
                if case<9 {
                    let group=write.new_group(source,AllocationRole::Payload)?;m.source_groups[0]=group.to_words();
                    let sizes:&[u64]=match case {0=>&[],1|2=>&[192],3|4|5=>&[4032],6=>&[32704],7=>&[192,960,4032,16320,32704],8=>&[192,448,960,1984,4032,8128,16320,32704],_=>unreachable!()};
                    let mut consumed=Vec::new();
                    for _ in 0..16 {for &len in sizes {
                        consumed.push(write.alloc_in(source,group,len)?);
                        let live=write.alloc_in(source,group,len)?;write.write_block(source,live,0,&[0x6e])?;m.live.push(words(live))?;
                    }}
                    for old in consumed {write.free(source,old)?;}
                } else if case==9 {
                    // The focused native exact-address scenario, including target groups
                    // created before any source free and live source sentinels.
                    for (index,(role,len)) in [(AllocationRole::Index,4032),(AllocationRole::Payload,32704)].into_iter().enumerate() {
                        let group=write.new_group(source,role)?;let live=write.alloc_in(source,group,64)?;write.write_block(source,live,0,&[0x6e;64])?;
                        let old=write.alloc_in(source,group,len)?;write.write_block(source,old,0,&[0xa5;64])?;
                        m.source_groups[index]=group.to_words();m.target_groups[index]=write.new_group(target,role)?.to_words();
                        m.live.push(words(live))?;m.old.push(words(old))?;
                    }
                    let mut meta=write.meta(source)?;meta.root=Some(block(m.live[0]));write.set_meta(source,meta)?;
                } else {
                    let group=write.new_group(source,AllocationRole::Index)?;m.source_groups[0]=group.to_words();
                    m.target_groups[0]=write.new_group(target,AllocationRole::Index)?.to_words();
                    for byte in 0..3u8 {let old=write.alloc_in(source,group,4032)?;write.write_block(source,old,0,&[byte;64])?;m.old.push(words(old))?;}
                }
                Ok(())
            }));
        });
    }
    pub fn trim(budget:u64) -> Vec<u64> {
        cdk_rsx::with_store(|store| {
            let root=module(store);let m=saved(store);assert!(m.case<9);
            let source=m.source.unwrap();let group=cdk_rsx::checked(AllocationGroup::from_words(source,m.source_groups[0]));
            let before=cdk_rsx::api::instruction_counter();
            let count=cdk_rsx::checked(store.write(root.owner(),|write|write.trim_group(source,group,usize::try_from(budget).unwrap())));
            vec![cdk_rsx::api::instruction_counter()-before,count as u64]
        })
    }
    pub fn handoff(fail:u8) -> Vec<u64> {
        cdk_rsx::with_store(|store| {
            let root=module(store);let before=cdk_rsx::api::instruction_counter();
            let (reused,count)=cdk_rsx::checked(root.update(store,|write,m| {
                assert!(m.case>=9 && !m.done);let source=m.source.unwrap();let target=m.target.unwrap();
                for old in &*m.old {assert!(write.block_len(source,block(*old))?>0);}
                let mut reused=0;
                for index in 0..m.old.len() {
                    let group_index=if m.case==9 {index} else {0};let old=block(m.old[index]);let len=write.block_len(source,old)?;
                    let sg=AllocationGroup::from_words(source,m.source_groups[group_index])?;let tg=AllocationGroup::from_words(target,m.target_groups[group_index])?;
                    write.free(source,old)?;assert_eq!(write.trim_group(source,sg,0)?,0);
                    if m.case==9 {assert_eq!(write.trim_group(source,sg,1)?,1);} else {write.trim_group(source,sg,8)?;}
                    let next=write.alloc_in(target,tg,len)?;
                    if next.offset==old.offset {reused+=1;}
                    if m.case==9 {assert_eq!(next.offset,old.offset);assert_ne!(next.incarnation,old.incarnation);}
                    assert_eq!(write.block_len(source,old),Err(Error::StaleHandle));
                    let mut bytes=vec![0xff;len as usize];write.read_block(target,next,0,&mut bytes)?;assert!(bytes.iter().all(|b|*b==0));
                    write.write_block(target,next,0,&[0xc7;64])?;m.replaced.push(words(next))?;
                    m.opposite.set(write,77)?;
                    if usize::from(fail)==index {cdk_rsx::api::trap("intentional consumed allocator chunk trap");}
                }
                if m.case==9 {assert_eq!(write.meta(source)?.root,Some(block(m.live[0])));}
                m.done=true;Ok((reused,m.old.len() as u64))
            }));
            vec![cdk_rsx::api::instruction_counter()-before,reused,count]
        })
    }
    pub fn ordinary_control(retire:bool)->Vec<u64> {
        cdk_rsx::with_store(|store| {
            let root=module(store);
            // Prepare a group with exactly one remaining live allocation outside
            // the measured interval. Earlier free fragments remain source-private.
            cdk_rsx::checked(root.update(store,|write,m| {
                assert_eq!(m.case,10);let source=m.source.unwrap();
                write.free(source,block(m.old[0]))?;write.free(source,block(m.old[1]))?;
                m.old=cdk_rsx_store::codec::BoundedVec::new(vec![m.old[2]])?;Ok(())
            }));
            let before=cdk_rsx::api::instruction_counter();
            cdk_rsx::checked(root.update(store,|write,m| {
                if retire {m.source=None;m.old=Default::default();}
                else {write.free(m.source.unwrap(),block(m.old[0]))?;}
                m.opposite.set(write,77)?;m.done=true;Ok(())
            }));
            if retire {while cdk_rsx::checked(store.reclaim(root.owner(),16)).pending {}}
            vec![cdk_rsx::api::instruction_counter()-before,u64::from(retire)]
        })
    }
    pub fn wrong_owner() {
        cdk_rsx::with_store(|store| {let root=module(store);let m=saved(store);let source=m.source.unwrap();let target=m.target.unwrap();
            let group=cdk_rsx::checked(AllocationGroup::from_words(source,m.source_groups[0]));
            cdk_rsx::checked(store.write(root.owner(),|write|write.trim_group(target,group,1)));
        });
    }
    pub fn state() -> Vec<u64> {
        cdk_rsx::read_store(|store|cdk_rsx::checked(module(store).read(store,|read,m| -> Result<_> {
            let mut sum=0u64;
            if let Some(source)=m.source {
                for live in &*m.live {let mut byte=[0];read.read_block(source,block(*live),0,&mut byte)?;assert_eq!(byte,[0x6e]);sum+=u64::from(byte[0]);}
                for (index,old) in m.old.iter().enumerate() {
                    if m.done {assert_eq!(read.block_len(source,block(*old)),Err(Error::StaleHandle));}
                    else {let mut bytes=[0;64];read.read_block(source,block(*old),0,&mut bytes)?;assert_eq!(bytes,[if m.case==9 {0xa5} else {index as u8};64]);sum+=bytes.iter().map(|b|u64::from(*b)).sum::<u64>();}
                }
            }
            if let Some(target)=m.target {for next in &*m.replaced {let mut bytes=[0;64];read.read_block(target,block(*next),0,&mut bytes)?;assert_eq!(bytes,[0xc7;64]);sum+=bytes.iter().map(|b|u64::from(*b)).sum::<u64>();}}
            Ok(vec![u64::from(m.case),u64::from(m.done),m.live.len() as u64,m.old.len() as u64,m.replaced.len() as u64,m.opposite.get(read)?,sum,
                m.source.map(|id|read.inbound_refs(id)).transpose()?.unwrap_or(0),m.target.map(|id|read.inbound_refs(id)).transpose()?.unwrap_or(0)])
        })))
    }
}

#[cdk_rsx::update]
fn setup(case:u8) {#[cfg(target_arch="wasm64")] raw::setup(case);}
#[cdk_rsx::update]
fn trim(budget:u64) -> Vec<u64> {
    #[cfg(target_arch="wasm64")] return raw::trim(budget);
    #[cfg(not(target_arch="wasm64"))] unreachable!();
}
#[cdk_rsx::update]
fn handoff(fail:u8) -> Vec<u64> {
    #[cfg(target_arch="wasm64")] return raw::handoff(fail);
    #[cfg(not(target_arch="wasm64"))] unreachable!();
}
#[cdk_rsx::update]
fn wrong_owner() {#[cfg(target_arch="wasm64")] raw::wrong_owner();}
#[cdk_rsx::query]
fn state() -> Vec<u64> {
    #[cfg(target_arch="wasm64")] return raw::state();
    #[cfg(not(target_arch="wasm64"))] unreachable!();
}
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (s,r,t)=cdk_rsx::storage_statistics().unwrap();
    vec![s.live_resources,s.retired_resources,s.allocated_blocks,s.allocated_bytes,r.physical_bytes,r.logical_bytes,t.physical_bytes,t.logical_bytes,s.descriptor_pages,s.group_reserved_bytes,s.private_slots,s.private_slot_bytes,s.pool_reserved_bytes]
}

#[cdk_rsx::update]
fn ordinary_control(retire:bool)->Vec<u64> {
    #[cfg(target_arch="wasm64")] return raw::ordinary_control(retire);
    #[cfg(not(target_arch="wasm64"))] unreachable!();
}
