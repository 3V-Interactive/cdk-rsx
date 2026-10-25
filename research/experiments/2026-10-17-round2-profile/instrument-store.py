from pathlib import Path
import re,json,hashlib,subprocess
base=Path(__file__).resolve().parent;root=base/'ver1/crates/cdk-rsx-store/src'
files=['storage.rs','storage/pool.rs','storage/placement.rs','storage/graph.rs','storage/directory.rs']
commit='d8635bfe951e98561d0b25703155a030d6e7054d';baseline={};before={};locations=[];wrappers=[]
for f in files:
 source=subprocess.check_output(['git','show',commit+':ver1/crates/cdk-rsx-store/src/'+f]);assert source==(root/f).read_bytes(),f
 baseline[f]=hashlib.sha256(source).hexdigest();before[f]=source.decode()
def instrument(file,names,minimum=0):
 p=root/file;s=p.read_text();changes=[];counts=dict.fromkeys(names,0);end=s.find('#[cfg(test)]');end=len(s) if end<0 else end
 for m in re.finditer(r'(?m)^([ \t]*)(?:pub(?:\([^\n)]*\))? )?(?:unsafe )?fn (\w+)\b',s):
  name=m[2]
  if name not in names or not minimum<=m.start()<end:continue
  body=s.find('{',m.end());semi=s.find(';',m.end())
  if 0<=semi<body:continue
  changes.append((body+1,'\n'+m[1]+'    let _profile_span = Span::enter(Phase::'+names[name]+');'))
  counts[name]+=1;locations.append({'file':file,'function':name,'phase':names[name]})
 for pos,add in reversed(changes):s=s[:pos]+add+s[pos:]
 assert all(counts.values()),counts;p.write_text(s)
s=(root/'storage.rs').read_text()
instrument('storage.rs',dict(write='StoreWriteScope',read='StoreReadScope',open='StoreOpen',descriptor_field='StoreDescriptor',descriptor_slot='StoreDescriptorLoad',object='StoreObjectAdmission',raw_block='StoreBlockDecode',block_access_in_storage='StoreBlockAdmission',with_scratch='StoreCheckedRead',with_private='StorePrivateRead',read_private_block='StorePrivateRead',read_block='StoreCheckedRead',publish_blocks_checked='StorePublish',save_descriptor='StoreDescriptorWrite',save_allocation_head='StoreDescriptorWrite',allocate_initialized='StoreAllocate',alloc_raw='StoreAllocate',take_free_chunk='StoreBuddyAllocate',initialize_payload='StoreInitialize',free_member='StoreFree',finalize_disposals='StoreFinalize',reclaim='StoreRetirement',request_disposal='StoreRetirement',retire_with_policy='StoreRetirement',write_object_bytes='StoreObjectWrite',fresh_token='StoreFreshToken',with_bounded_block_bytes='StoreBoundedBlock',with_cold_bounded_block='StoreColdBlockRead',arena='StoreArenaLocate',live_arena='StoreLiveAuthority',decode_block='StoreAllocationDecode',release_chunk='StoreBuddyRelease',live_start='StoreLiveUpdate'),s.index("impl<'a, M: Memory> Read<'a, M>"))
p=root/'storage.rs';s=p.read_text();s=s.replace('fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {\n        let _profile_span = Span::enter(Phase::StoreWriteScope);','fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {')
# The public generic Store::write is the only retained scope label.
indices=[i for i,x in enumerate(locations) if x['file']=='storage.rs' and x['function']=='write'];assert len(indices)==2;locations.pop(indices[-1])
needle='fn u64(&self, offset: u64) -> Result<u64> {';assert s.count(needle)==1;s=s.replace(needle,needle+'\n        let _profile_span = Span::enter(Phase::StoreHeaderRead);')
locations.append(dict(file='storage.rs',function='Store::u64',phase='StoreHeaderRead'))
needle='    fn block(&self, resource: ResourceId, id: BlockId) -> Result<Block> {';pos=s.index(needle);s=s[:pos]+s[pos:].replace(needle,needle+'\n        let _profile_span = Span::enter(Phase::StoreBlockAdmission);',1)
locations.append(dict(file='storage.rs',function='Read::block',phase='StoreBlockAdmission'))
s=s.replace('use crate::{Error, Result, StoreId};','use crate::profile::{Phase, Span};\nuse crate::{Error, Result, StoreId};')
def replace(old,new):
 global s
 assert s.count(old)==1,(old[:80],s.count(old));s=s.replace(old,new);wrappers.append(dict(file='storage.rs',before=old,after=new))
replace('''        for write in writes {
            self.write(
                private_address(write.address()?, write.offset(), write.data().len())?,
                write.data(),
            )?;
        }
        if first == 56 {''','''        {
            let _profile_span = Span::enter(Phase::StoreWriteBlocks);
            for write in writes {
                self.write(
                    private_address(write.address()?, write.offset(), write.data().len())?,
                    write.data(),
                )?;
            }
        }
        let _profile_metadata_span = Span::enter(Phase::StoreDescriptorWrite);
        if first == 56 {''')
locations.extend([dict(file='storage.rs',function='Write::publish_blocks_checked scatter loop',phase='StoreWriteBlocks'),dict(file='storage.rs',function='Write::publish_blocks_checked metadata tail',phase='StoreDescriptorWrite')])
replace('''        let mut bytes = [0; BLOCK_HEADER as usize];
        self.memory.read(offset, &mut bytes)?;
        self.decode_block(offset, arena, &bytes)''','''        let mut bytes = [0; BLOCK_HEADER as usize];
        {
            let _profile_span = Span::enter(Phase::StoreBlockHeaderRead);
            self.memory.read(offset, &mut bytes)?;
        }
        self.decode_block(offset, arena, &bytes)''')
locations.append(dict(file='storage.rs',function='Store::raw_block header backing read',phase='StoreBlockHeaderRead'))
replace('''        let key = (resource, id);
        if let Some(block) = self.cache.borrow().blocks.get(&key) {
            // This immutable scope cannot retire or change a checked identity.
            return Ok(*block);
        }
        let storage''','''        let key = (resource, id);
        let _profile_cache_lookup = Span::enter(Phase::StoreBlockCacheLookup);
        if let Some(block) = self.cache.borrow().blocks.get(&key) {
            drop(_profile_cache_lookup);
            let _profile_hit = Span::enter(Phase::StoreBlockCacheHit);
            // This immutable scope cannot retire or change a checked identity.
            return Ok(*block);
        }
        drop(_profile_cache_lookup);
        let _profile_miss = Span::enter(Phase::StoreBlockCacheMiss);
        let storage''')
replace('''        let key = (resource, id);
        if let Some(access) = self.block_reads.borrow().get(&key) {
            return Ok(*access);
        }
        let b''','''        let key = (resource, id);
        let _profile_cache_lookup = Span::enter(Phase::StoreBlockCacheLookup);
        if let Some(access) = self.block_reads.borrow().get(&key) {
            drop(_profile_cache_lookup);
            let _profile_hit = Span::enter(Phase::StoreBlockCacheHit);
            return Ok(*access);
        }
        drop(_profile_cache_lookup);
        let _profile_miss = Span::enter(Phase::StoreBlockCacheMiss);
        let b''')
for lookup,case,val in [('self.cache.borrow().blocks.get(&(resource, block)).copied()','admitted','admitted.len'),('self.block_reads.borrow().get(&(resource, block)).copied()','(len, _)','len')]:
 replace(f'        let cached = {lookup};\n        let capacity = if let Some({case}) = cached {{\n            {val}\n        }} else {{',f'        let cached = {{\n            let _profile_span = Span::enter(Phase::StoreBlockCacheLookup);\n            {lookup}\n        }};\n        let capacity = if let Some({case}) = cached {{\n            let _profile_hit = Span::enter(Phase::StoreBlockCacheHit);\n            {val}\n        }} else {{\n            let _profile_miss = Span::enter(Phase::StoreBlockCacheMiss);')
for indent,condition,pop in [('        ','cache.blocks.len() == 128','cache.blocks.pop_first()'),('                ','cache.blocks.len() == 128','cache.blocks.pop_first()'),('        ','cache.len() >= 128','cache.pop_first()'),('                ','cache.len() >= 128','cache.pop_first()')]:
 old=f'{indent}if {condition} {{\n{indent}    {pop};\n{indent}}}'
 new=f'{indent}if {condition} {{\n{indent}    let _profile_eviction = Span::enter(Phase::StoreBlockCacheEvict);\n{indent}    {pop};\n{indent}}}'
 replace(old,new)
for fn in ['Read::block','Write::block_access_in_storage','Read::with_bounded_block_bytes','Write::with_bounded_block_bytes']:
 for ph in ['StoreBlockCacheLookup','StoreBlockCacheHit','StoreBlockCacheMiss','StoreBlockCacheEvict']:locations.append(dict(file='storage.rs',function=fn,phase=ph))
p.write_text(s)
instrument('storage/pool.rs',dict(allocate_private='StorePrivateAllocate',pool_control='StorePoolLookup',pool_slab='StorePoolSlab',release_private='StoreFree'))
instrument('storage/placement.rs',dict(allocate_in='StoreGroupAllocate',group='StoreGroupAdmission',group_in_storage='StoreGroupAdmission',trim_allocation_group='StoreFree'))
instrument('storage/graph.rs',dict(retain_resource='StoreReferences',remove_edge='StoreReferences'))
instrument('storage/directory.rs',dict(index_get='StoreDirectory',set_index='StoreDirectory',owner_metadata='StoreDirectory'))
for file in files:
 recovered=(root/file).read_text()
 for wrap in reversed(wrappers):
  if wrap['file']==file:assert wrap['after'] in recovered;recovered=recovered.replace(wrap['after'],wrap['before'])
 recovered=re.sub(r'^use crate::profile::\{Phase, Span\};\n','',recovered,flags=re.M)
 recovered=re.sub(r'^\s*let _profile_span = Span::enter\(Phase::\w+\);\n','',recovered,flags=re.M)
 assert recovered==before[file],file+' non-probe change';print(file+': exact d8635bf recovered')
(base/'store-phase-locations.json').write_text(json.dumps(dict(description='Diagnostic instrumentation on fresh d8635bf source. Inclusive times nest; exclusive times partition. Cache hit/miss phases count admission attempts; cold bounded fallback can make a second attempt. Lookup phases isolate lookup cost and hit phases primarily count hits. ColdBlockRead includes backing header+payload and callback; nested decode/collection spans partition its cost.',baseline_commit=commit,baseline_source_sha256=baseline,locations=locations,reversible_wrappers=wrappers),indent=2)+'\n')
print('sites',len(locations),'phases',len(set(x['phase'] for x in locations)))
