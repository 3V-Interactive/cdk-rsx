#!/usr/bin/env node
// Offline only. Reuse the existing canonical artifact/raw-trace auditor and
// native typed/Candid tools; no service calls, Wasm parser or new recorder.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {access,readFile,readdir,writeFile} from 'node:fs/promises';
import {basename,dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {artifact,Context,equal,installedHash,load,normal,stats} from '../../../minima-opt-20261021/results/authority/cohort-common.mjs';
import {summarizeTrace,exactCycles} from '/srv/shared/code/icrustmem/bench/minima/measurement.mjs';
import {gunzipSync} from 'node:zlib';
const HERE=dirname(fileURLToPath(import.meta.url));
const COMMON=resolve(HERE,'../../../minima-opt-20261021/results/authority/cohort-common.mjs');
const HOST_ROOT='/srv/shared/code/icrustmem';
const PIN='2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f';
const sha=x=>createHash('sha256').update(x).digest('hex');
const json=(_,x)=>typeof x==='bigint'?x.toString():x;
const exists=async p=>{try{await access(p);return true}catch{return false}};
const keys=(x,wanted,label)=>assert.deepEqual(Object.keys(x).sort(),[...wanted].sort(),label);
const REPORT=['checksum','items','verified','work','reserved_blocks','body_instructions','estimate'];
const BUSINESS=['checksum','items','verified','estimate'];
const PHYSICAL=['work','reserved_blocks','body_instructions'];
const METRICS=['instructions','bodyCounter0','heapPageFees','accessedHeapRegions','dirtyHeapRegions','work','reservedBlocks','committedInstructions','abortedInstructions','committedHeapPageFees','abortedHeapPageFees','attemptCounts'];
const ROW=['family','kind','count','mode','label','workUnits','scope','samples','starts','replies','models',...METRICS,'executionGroups','attemptAccounting','cycleDebit','hostMillis','tracePath'];
const WORK=new Set([9,12,13,14,22,23,24,25]);
function guard(value){
  if(!value||typeof value!=='object')return;
  if(typeof value.path==='string')assert.notEqual(basename(value.path),'game_of_compute_and_memory.md');
  for(const child of Object.values(value))if(child&&typeof child==='object')guard(child);
}
function uint(x,bits,label,{string=false}={}){
  if(string)assert.equal(typeof x,'string',label);
  if(typeof x==='number')assert.ok(Number.isSafeInteger(x),label);else assert.match(x,/^(0|[1-9][0-9]*)$/,label);
  const n=BigInt(x);assert.ok(n>=0n&&n<(1n<<BigInt(bits)),label);return n;
}
function checkReply(reply,row,start,hashPositions){
  keys(reply,REPORT,row.label+' reply fields');
  const n=BigInt(row.count),checksum=n*(2n*start+2n)+n*(n-1n);
  assert.equal(uint(reply.checksum,64,'checksum',{string:true}),checksum);
  assert.equal(typeof reply.items,'number');assert.equal(typeof reply.verified,'number');
  assert.equal(uint(reply.items,32,'items'),n);assert.equal(uint(reply.verified,32,'verified'),n);
  const work=uint(reply.work,64,'work',{string:true});
  const reserved=uint(reply.reserved_blocks,64,'reserved_blocks',{string:true});
  const body=uint(reply.body_instructions,64,'body_instructions',{string:true});
  assert.ok(body>0n);assert.ok(reserved>0n||row.kind===25);
  assert.equal(typeof reply.estimate,'number');assert.ok(Number.isFinite(reply.estimate)&&reply.estimate>=0);
  if(!WORK.has(row.kind))assert.equal(work,0n,'uncollected work counter');
  if(row.kind===9)assert.ok(work<=16n,'Count-Min logical destination page count');
  if(row.kind===12)assert.ok(work>=1n&&work<=16n,'bounded fuse build attempts');
  if(row.kind===14)assert.ok(work>0n&&work<=16384n*8192n,'bounded complete decoder trajectory');
  if(row.kind===22)assert.ok(work<=n,'ZOR auxiliary entries');
  if(row.kind===23)assert.equal(work,1n,'confirmed Aeris refinement');
  if(row.kind===24)assert.ok(work>=4n*n,'both endpoints of every insertion and deletion');
  if(![8,9,16,18,20,21].includes(row.kind))assert.equal(reply.estimate,0,'unused estimate field');
  if([8,16,18,21].includes(row.kind))assert.ok(reply.estimate>0,'nonempty approximate estimate');
  if(row.kind===9){
    const matrix=new BigUint64Array(8192),ids=Array.from({length:row.count},(_,i)=>2n*(start+BigInt(i))+2n);
    for(let i=0;i<ids.length;i++)for(const p of hashPositions(ids[i]))matrix[p]+=BigInt(i%17+1);
    let sum=0n;for(const id of ids)sum+=hashPositions(id).map(p=>matrix[p]).reduce((a,b)=>a<b?a:b);
    assert.equal(reply.estimate,Number(sum),'independent complete Count-Min counter matrix');
  }
  if(row.kind===20){
    const expanded=[];for(let i=0;i<row.count;i++)for(let k=0;k<i%3+1;k++)expanded.push(i+1);
    let sum=0;for(let i=0;i<=16;i++)sum+=expanded[Math.floor((expanded.length-1)*i/16)];
    assert.ok(Math.abs(reply.estimate-sum)<=sum*.0100000001,'independent weighted quantile rank sum bound');
  }
  return {checksum,items:n,verified:n};
}
function ranges(input,label,max=null){
  assert.ok(Array.isArray(input));let previous=-1n,total=0n;const set=new Set();
  for(const range of input){assert.equal(range.length,2);const lo=uint(range[0],64,label),hi=uint(range[1],64,label);assert.ok(lo<hi&&lo>previous,label);if(max!==null)assert.ok(hi<=max,label);previous=hi;total+=hi-lo;for(let p=lo;p<hi;p++)set.add(p.toString());}
  return {total,set};
}
function aggregateLedger(events){
  const grouped=new Map();for(const e of events){const id=JSON.stringify([e.rule_id,e.unit,e.kind]);let t=grouped.get(id);if(!t){t={rule_id:e.rule_id,unit:e.unit,kind:e.kind,events:0n,amount:0n,nominal_cycles:0n};grouped.set(id,t);}t.events++;t.amount+=uint(e.amount,128,'runtime amount');if(e.nominal_cycles!==null)t.nominal_cycles+=uint(e.nominal_cycles,128,'nominal cycles');}
  return [...grouped.entries()].sort(([a],[b])=>a.localeCompare(b)).map(([,v])=>normal(v));
}
function mergeLedgerTotals(groups){
  const combined=new Map();for(const group of groups)for(const row of group){const id=JSON.stringify([row.rule_id,row.unit,row.kind]);let total=combined.get(id);if(!total){total={rule_id:row.rule_id,unit:row.unit,kind:row.kind,events:0n,amount:0n,nominal_cycles:0n};combined.set(id,total);}for(const key of ['events','amount','nominal_cycles'])total[key]+=BigInt(row[key]);}
  return [...combined.entries()].sort(([a],[b])=>a.localeCompare(b)).map(([,row])=>normal(row));
}
function auditAccounting(trace,receipt,targetId,allRuntime,{allowAbortedMemory=false}={}){
  assert.equal(trace.runtime_costs_truncated,false);assert.equal(trace.subnet_runtime_costs_truncated,false);
  assert.equal(trace.runtime_cost_totals_incomplete,false);assert.equal(trace.subnet_runtime_cost_totals_incomplete,false);
  const configs=Object.entries(trace.runtime_configurations);assert.equal(configs.length,1);
  const [subnet,cfg]=configs[0];assert.equal(cfg['scheduler.page_overhead'],'5000');assert.equal(cfg['memory.os_page_bytes'],'4096');assert.equal(cfg['memory.wasm_page_bytes'],'65536');
  const pageFee=BigInt(cfg['scheduler.page_overhead'])*BigInt(cfg['memory.wasm_page_bytes'])/BigInt(cfg['memory.os_page_bytes']);assert.equal(pageFee,80000n);
  let unavailableMemoryAttempts=0,unavailableMemoryKnownPageFees=0n;
  for(const e of trace.executions){
    if(e.attempt.memory_details_available===false){
      assert.equal(allowAbortedMemory,true,'unavailable memory details cannot qualify a complete page/range claim');assert.equal(e.attempt.status,'aborted');assert.equal(e.disposition.state,'discarded');assert.equal(e.dirty_pages_tracked,false);equal(e.accessed_pages,[]);equal(e.dirty_pages,[]);unavailableMemoryAttempts++;unavailableMemoryKnownPageFees+=BigInt(e.page_access_instructions);
    }else{
    const capacity=BigInt(e.wasm_memory_size);const accessed=ranges(e.accessed_pages,'accessed heap regions',capacity),dirty=ranges(e.dirty_pages,'dirty heap regions',capacity);
    assert.equal(e.dirty_pages_tracked,true);for(const p of dirty.set)assert.ok(accessed.set.has(p),'dirty heap region was accessed');
    assert.equal(BigInt(e.page_access_instructions),(accessed.total+dirty.total)*pageFee,'observed pinned heap access+write fee');
    }
    const attempt=e.attempt;assert.equal(attempt.slice_details_truncated,false);assert.equal(BigInt(attempt.slice_count),BigInt(attempt.slices.length));assert.equal(BigInt(attempt.total_round_instructions),BigInt(e.instructions),'slice-accounted attempt instructions match endpoint instructions');assert.ok(BigInt(e.instructions)>=BigInt(e.page_access_instructions),'recorded heap fees fit complete attempt instructions');
    assert.equal(attempt.slices.reduce((n,x)=>n+BigInt(x.instructions),0n),BigInt(attempt.total_round_instructions));
    for(let i=0;i<attempt.slices.length;i++)assert.equal(BigInt(attempt.slices[i].slice_index),BigInt(i));
    const logical=trace.logical_executions[e.disposition.logical_execution_id];assert.ok(logical);assert.equal(logical.kind,'ingress');assert.equal(logical.retry,false);
  }
  let cycleDebit=0n,canisterOverhead=0n,subnetOverhead=0n;
  for(const [scope,events,totals] of [['canister',trace.runtime_costs,trace.runtime_cost_totals],['subnet',trace.subnet_runtime_costs,trace.subnet_runtime_cost_totals]]){
    equal(aggregateLedger(events),[...totals].sort((a,b)=>JSON.stringify([a.rule_id,a.unit,a.kind]).localeCompare(JSON.stringify([b.rule_id,b.unit,b.kind]))),scope+' complete runtime ledger totals');
    for(const e of events){
      assert.equal(e.subnet_id,subnet);if(scope==='canister')assert.equal(e.canister_id,targetId);
      const id=trace.server_generation+':'+e.sequence_number;assert.equal(allRuntime.has(id),false,'duplicate runtime event across captures');allRuntime.add(id);
      if(e.unit==='cycles'){
        assert.equal(scope,'canister');assert.ok(['debit','prepayment','refund'].includes(e.kind),'known signed cycle ledger kind');
        cycleDebit+=(e.kind==='refund'?-1n:1n)*BigInt(e.amount);
      }else{assert.equal(e.unit,'round_instructions');assert.equal(e.kind,'debit');if(scope==='canister')canisterOverhead+=BigInt(e.amount);else subnetOverhead+=BigInt(e.amount);}
    }
  }
  assert.equal(cycleDebit,BigInt(receipt.cycleDebit),'cycle balance debit reconciles runtime cycle events');
  return {runtimeLedgerTotals:aggregateLedger(trace.runtime_costs),subnetLedgerTotals:aggregateLedger(trace.subnet_runtime_costs),unavailableMemoryAttempts,unavailableMemoryKnownPageFees,runtimeConfigurationSha256:sha(JSON.stringify(trace.runtime_configurations)),runtimeConfigurations:trace.runtime_configurations,pageFeePerAccessOrDirtyRegion:pageFee,cycleDebit,canisterSchedulerRoundInstructions:canisterOverhead,subnetSchedulerRoundInstructions:subnetOverhead,runtimeEvents:trace.runtime_costs.length,subnetEvents:trace.subnet_runtime_costs.length};
}
// Adapts the existing Context loader for explicit discarded DTS attempts.
// Logical aggregation is independently reconstructed here rather than calling
// the recorder's logicalExecutions helper.
class RetryContext extends Context {
  async trace(label,calls,method,wasmSha256) {
    const path=join(this.directory,'traces',label,'trace.json.gz'),compressed=await readFile(path),raw=gunzipSync(compressed),trace=JSON.parse(raw),receipt=await load(join(dirname(path),'receipt.json'));
    assert.equal(sha(compressed),receipt.gzipSha256);assert.equal(compressed.length,receipt.gzipBytes);assert.equal(sha(raw),receipt.rawSha256);assert.equal(raw.length,receipt.rawBytes);
    assert.equal(receipt.label,label);assert.equal(receipt.expectedCalls,calls);assert.equal(receipt.profile,false);assert.equal(receipt.callError,null);assert.equal(trace.server_binary_hash,PIN);
    assert.equal(BigInt(receipt.beforeCycles),exactCycles(await readFile(join(dirname(path),'cycles-before.json'),'utf8')));assert.equal(BigInt(receipt.afterCycles),exactCycles(await readFile(join(dirname(path),'cycles-after.json'),'utf8')));assert.equal(BigInt(receipt.cycleDebit),BigInt(receipt.beforeCycles)-BigInt(receipt.afterCycles));
    const summary=summarizeTrace(trace,{expectedCalls:calls});equal(summary,receipt.summary);assert.equal(summary.instructionTotalsComplete,true);assert.equal(summary.groups.query.executions,0);assert.equal(summary.groups.inspection.executions,0);
    const summaries=new Map(summary.rows.map(r=>[String(r.sequence),r])),groups=new Map(),aborted=[];let active=null;
    for(const e of trace.executions){
      const id=e.disposition.logical_execution_id,sequence=String(e.sequence_number),unique=trace.server_generation+':'+sequence;
      assert.equal(this.ids.has(unique),false);this.ids.add(unique);this.attemptIds??=new Set();const attemptId=trace.server_generation+':'+e.attempt.attempt_id;assert.equal(this.attemptIds.has(attemptId),false);this.attemptIds.add(attemptId);assert.equal(e.module_hash,wasmSha256);assert.equal(e.module_hash_kind,'installed_uncompressed_sha256');assert.equal(e.api_type,'update');assert.equal(e.function,'canister_update '+method);assert.equal(e.attempt.instructions_available,true);
      let group=groups.get(id);if(!group){assert.ok(active===null||active.committed!==null,'awaited ingress trajectories do not interleave');group={id,sequences:[],instructions:0n,heapPageFees:0n,abortedInstructions:0n,abortedHeapPageFees:0n,committed:null};groups.set(id,group);active=group;}
      assert.equal(group,active);assert.equal(group.committed,null);group.sequences.push(sequence);group.instructions+=BigInt(e.instructions);group.heapPageFees+=BigInt(e.page_access_instructions);
      if(e.attempt.status==='completed'){
        assert.equal(e.disposition.state,'committed');assert.equal(e.outcome,'reply');assert.equal(e.detail_truncated,false);assert.equal(e.attempt.memory_details_available,true);
        const globalLogical=trace.server_generation+':'+id;assert.equal(this.logical.has(globalLogical),false);this.logical.add(globalLogical);group.committed=summaries.get(sequence);assert.equal(group.committed.memoryAvailable,true);
      }else{
        assert.equal(e.attempt.status,'aborted');assert.equal(e.disposition.state,'discarded');assert.equal(e.outcome,'aborted');group.abortedInstructions+=BigInt(e.instructions);group.abortedHeapPageFees+=BigInt(e.page_access_instructions);
        const r=summaries.get(sequence);aborted.push({sequence,logicalExecutionId:id,instructions:e.instructions,pageAccessInstructions:e.page_access_instructions,memoryDetailsAvailable:r.memoryAvailable,accessedHeapRegions:r.memoryAvailable?r.accessedPages:null,dirtyHeapRegions:r.memoryAvailable?r.dirtyPages:null,detailTruncated:e.detail_truncated,sliceCount:e.attempt.slice_count,disposition:e.disposition});
      }
    }
    assert.equal(groups.size,calls);assert.ok([...groups.values()].every(g=>g.committed!==null));
    const logicalCalls=[...groups.values()].map(g=>({logicalExecutionId:g.id,sequences:g.sequences,committedSequence:g.committed.sequence,instructions:g.instructions,heapPageFees:g.heapPageFees,committedInstructions:BigInt(g.committed.instructions),abortedInstructions:g.abortedInstructions,committedHeapPageFees:BigInt(g.committed.pageAccessInstructions),abortedHeapPageFees:g.abortedHeapPageFees,accessedHeapRegions:BigInt(g.committed.accessedPages),dirtyHeapRegions:BigInt(g.committed.dirtyPages),attemptCount:g.sequences.length}));
    const sum=k=>logicalCalls.reduce((n,r)=>n+BigInt(r[k]),0n);assert.equal(sum('instructions'),BigInt(summary.groups.replicated.instructions));
    const attemptTotals={logicalCalls:calls,physicalAttempts:trace.executions.length,committedAttempts:calls,abortedAttempts:aborted.length,abortedMemoryDetailsUnavailable:aborted.filter(r=>!r.memoryDetailsAvailable).length,totalInstructions:sum('instructions'),committedInstructions:sum('committedInstructions'),abortedInstructions:sum('abortedInstructions'),knownPageInstructionCounters:sum('heapPageFees'),committedPageInstructionCounters:sum('committedHeapPageFees'),abortedPageInstructionCounters:sum('abortedHeapPageFees'),rangeQualifiedSummaryPageInstructions:summary.groups.replicated.pageAccessInstructions,aborted};
    this.traces.push({label,path,calls,rawSha256:sha(raw),gzipSha256:sha(compressed),moduleHash:wasmSha256,instructions:sum('instructions'),heapFees:sum('heapPageFees'),committedInstructions:sum('committedInstructions'),abortedInstructions:sum('abortedInstructions'),abortedAttempts:aborted.length,abortedMemoryDetailsUnavailable:attemptTotals.abortedMemoryDetailsUnavailable});
    return {trace,summary,receipt,logicalCalls,attemptTotals,executions:[...groups.values()].map(g=>g.committed),tracePath:path};
  }
}
function auditAttemptAccounting(saved,capture){
  keys(saved,[...Object.keys(capture.attemptTotals),'scope'],'all known attempt-accounting fields');const {scope,...values}=saved;assert.equal(typeof scope,'string');equal(values,capture.attemptTotals,'independent complete logical/physical accounting');
}
function pathRemappingProof(flags,sourceRoot){
  const prefix='--remap-path-prefix=',originalFlags=flags.filter(f=>f.startsWith(prefix));
  const mappings=originalFlags.map(flag=>{const text=flag.slice(prefix.length),split=text.lastIndexOf('=');assert.ok(split>0);const from=text.slice(0,split),to=text.slice(split+1);assert.equal(from,resolve(from));assert.ok(to.startsWith('/'));return {from,to};});
  assert.equal(new Set(mappings.map(x=>x.from)).size,mappings.length,'unique remap sources');assert.equal(mappings.filter(x=>x.from===sourceRoot).length,1,'one exact guest-root remap');
  const effective=path=>{for(const {from,to} of [...mappings].reverse())if(path===from||path.startsWith(from+'/'))return to+path.slice(from.length);return path;};
  for(const {from,to} of mappings){assert.equal(effective(from),to,'raw remap order must keep every mapping effective');assert.equal(effective(from+'/__audit_path.rs'),to+'/__audit_path.rs','raw remap subtree remains effective');}
  return {originalFlags,mappings,allMappingsRemainEffective:true,normalizedMappings:mappings.map(({from,to})=>({from:from===sourceRoot?'<GUEST_ROOT>':from,to})).sort((a,b)=>a.from.localeCompare(b.from)),scope:'Pinned rustc macro expansion confirms last matching prefix wins. Only proven effective remaps are sorted; exact guest-root prefix alone is normalized. Non-remap compiler flags retain their original order.'};
}
function normalizedBuild(manifest,sourceRoot){
  const b=manifest.canonicalBuild,proof=pathRemappingProof(b.rustflags,sourceRoot);
  return {compiler:manifest.compiler,target:b.target,toolchain:b.toolchain,host:b.host,profile:b.profile,cargoProfile:b.cargo_profile,debugArtifacts:b.debug_artifacts,rustflags:b.rustflags.filter(f=>!f.startsWith('--remap-path-prefix=')),pathRemappings:proof.normalizedMappings,wasmToolSha256:b.wasm_tool_sha256};
}
async function auditArtifact(receipt,fixture){
  const manifest=await load(receipt.manifestPath);guard(manifest);
  const checked=await artifact(receipt),sourceRoot=resolve(dirname(manifest.canonicalBuild.manifest_path),'../..');
  assert.equal(manifest.package,'minima-writes-canister');assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');assert.equal(manifest.canonicalBuild.source_unchanged_during_build,true);if(fixture.format==='minima-write-guest-receipt-v1'){assert.equal(receipt.commit,fixture.guestCommit,'exact final Main artifact commit');assert.equal(sourceRoot,HOST_ROOT,'final artifact was canonically built from actual Main');}
  const guest=fixture.files.filter(x=>/^bench\/minima-writes\/(Cargo\.(toml|lock)|src\/)/.test(x.path));assert.equal(guest.length,11);
  for(const f of guest)assert.equal(checked.projectHashes[f.path],f.sha256,'frozen guest '+f.path);
  const iface=await load(receipt.interfacePath),report=iface.types[iface.methods.find(x=>x.name==='exercise').response.name];
  equal(report,{k:'record',fields:REPORT.map(name=>({name,value:name==='estimate'?{bits:64,k:'float'}:{bits:['items','verified'].includes(name)?32:64,k:'u'}}))},'exact frozen reply Wire schema');
  const memoryPath=manifest.outputs.find(x=>x.path.endsWith('.memory.json')).path,memory=await load(memoryPath);assert.equal(memory.memory64,true);assert.equal(memory.pointer_width,64);assert.equal(memory.page_size,65536);
  return {...checked,sourceRoot,pathRemappingProof:pathRemappingProof(manifest.canonicalBuild.rustflags,sourceRoot),normalizedBuild:normalizedBuild(manifest,sourceRoot),fixtureGuestHashes:Object.fromEntries(guest.map(f=>[f.path,f.sha256])),wireSha256:receipt.interfaceSha256,memory};
}
async function hostSources(provenance,hostRoot,archive=null){
  const checked={};for(const [name,record] of Object.entries(provenance)){
    const expected=resolve(hostRoot,'bench/minima-writes',name);assert.equal(resolve(record.path),expected,'host source root is separate from artifact source root');assert.notEqual(basename(expected),'game_of_compute_and_memory.md');
    const archived=archive?.files.find(row=>row.name===name);if(archived){assert.equal(archived.path,record.path);assert.equal(archived.sha256,record.sha256);}const bytes=archived?Buffer.from(archived.contents_base64,'base64'):await readFile(expected);assert.equal(bytes.length,record.bytes);assert.equal(sha(bytes),record.sha256);checked[name]={relativePath:expected.slice(hostRoot.length+1),bytes:record.bytes,sha256:record.sha256};
  }
  const names=['run.mjs','oracles.mjs','oracles.test.mjs','executions.mjs','executions.test.mjs','compare.mjs','README.md','../minima/measurement.mjs','../minima/run.mjs','../minima/sketches.mjs','../minima/pic-http.mjs','../minima-papers/run.mjs','../../ver1/tools/wire-client.mjs','../../ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs','../../rrt/bench/chat-rsx/scripts/verify-build.mjs','../../rrt/bench/chat-rsx/package-lock.json'];keys(checked,names,'complete host dependency receipt');return checked;
}
async function auditMemory(saved,wasm,IDL){
  const raw=Buffer.from(saved.rawStatusBase64,'base64');assert.equal(sha(raw),saved.rawStatusSha256);
  const metrics=IDL.Record(Object.fromEntries(['wasm_memory_size','stable_memory_size','global_memory_size','wasm_binary_size','custom_sections_size','canister_history_size','wasm_chunk_store_size','snapshots_size','log_memory_store_size'].map(k=>[k,IDL.Nat])));
  const statusType=IDL.Record({memory_size:IDL.Nat,cycles:IDL.Nat,reserved_cycles:IDL.Nat,memory_metrics:metrics,module_hash:IDL.Opt(IDL.Vec(IDL.Nat8)),settings:IDL.Record({wasm_memory_limit:IDL.Nat,memory_allocation:IDL.Nat,compute_allocation:IDL.Nat,freezing_threshold:IDL.Nat}),query_stats:IDL.Record(Object.fromEntries(['num_calls_total','num_instructions_total','request_payload_bytes_total','response_payload_bytes_total'].map(k=>[k,IDL.Nat])))});
  const [decoded]=IDL.decode([statusType],raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength));equal(decoded,saved.status,'raw Candid inspection matches saved memory/cycle status');assert.equal(installedHash(saved),wasm);
}
async function auditRun(directory,hostRoot,fixture,imports,hostArchive=null){
  directory=resolve(directory);assert.equal(await exists(join(directory,'failure.json')),false);
  const bytes=await readFile(join(directory,'result.json')),result=JSON.parse(bytes);keys(result,['status','samples','rows','lifecycle','initial','final','artifacts','provenance','scope'],'known result fields');assert.equal(result.status,'PASS');assert.equal(result.samples,32);
  const context=new RetryContext(directory);await context.start();equal(await load(join(directory,'sources.json')),result.provenance);
  const provenance=await hostSources(result.provenance,hostRoot,hostArchive);equal(await load(join(directory,'artifacts.json')),result.artifacts);keys(result.artifacts,['normal','rejected'],'required actual reject companion');
  const artifacts={};for(const name of ['normal','rejected'])artifacts[name]=await auditArtifact(result.artifacts[name],fixture);
  assert.notEqual(artifacts.normal.receipt.wasmSha256,artifacts.rejected.receipt.wasmSha256);equal(artifacts.normal.receipt.features,[]);equal(artifacts.rejected.receipt.features,['reject-contract']);
  equal(artifacts.normal.normalizedBuild,artifacts.rejected.normalizedBuild,'matching compiler/flags/class inputs for actual semantic rejection');equal(artifacts.normal.projectHashes,artifacts.rejected.projectHashes,'normal/reject source is identical');assert.equal(artifacts.normal.wireSha256,artifacts.rejected.wireSha256);
  const wasm=artifacts.normal.receipt.wasmSha256,currentMatrix=imports.matrix(),cases=result.rows.length===144?currentMatrix.filter(row=>!(row.mode===1&&[2,15,23].includes(row.kind))):currentMatrix;assert.ok([144,156].includes(cases.length));assert.equal(result.rows.length,cases.length);equal((await readFile(join(directory,'completed-rows.ndjson'),'utf8')).trim().split('\n').map(x=>JSON.parse(x)),result.rows,'every completed primary row retained');
  const replyLog=(await readFile(join(directory,'replies.ndjson'),'utf8')).trim().split('\n').map(x=>JSON.parse(x)),warmups=(await readFile(join(directory,'warmups.ndjson'),'utf8')).trim().split('\n').map(x=>JSON.parse(x));assert.equal(replyLog.length,cases.length*32);assert.equal(warmups.length,cases.length);
  const allRuntime=new Set(),accounting=[],rows=[];let bodyTotal=0n,runtimeConfigurations=null;
  const captured=async(label,calls,method)=>{
    const measurement=await context.trace(label,calls,method,wasm);const receipt=await load(join(directory,'traces',label,'receipt.json'));
    const costs=auditAccounting(measurement.trace,receipt,result.initial.canisterId,allRuntime,{allowAbortedMemory:true});const {runtimeConfigurations:configuration,...counters}=costs;if(runtimeConfigurations===null)runtimeConfigurations=configuration;else equal(configuration,runtimeConfigurations,'one effective runtime configuration throughout a run');accounting.push({label,...counters});return {...measurement,receipt};
  };
  const noops=await captured('noop',32,'noop'),noop=await load(join(directory,'noop.json'));
  equal(noop.instructions,stats(noops.logicalCalls.map(e=>e.instructions)));equal(noop.heapPageFees,stats(noops.logicalCalls.map(e=>e.heapPageFees)));auditAttemptAccounting(noop.attemptAccounting,noops);assert.equal(noop.cycleDebit,noops.receipt.cycleDebit);
  for(let i=0;i<cases.length;i++){
    const row=result.rows[i],expected=cases[i];keys(row,ROW,'known row fields');for(const [k,v] of Object.entries(expected))equal(row[k],v,row.label+'/'+k);
    assert.equal(row.samples,32);equal(row.starts,imports.STARTS);assert.equal(row.replies.length,32);assert.equal(row.models.length,32);
    const warm=warmups[i];keys(warm,['label','start','reply'],'warmup fields');assert.equal(warm.label,row.label);assert.equal(BigInt(warm.start),999731n);checkReply(warm.reply,row,999731n,imports.counterPositions);
    for(let j=0;j<32;j++){const saved=replyLog[i*32+j];keys(saved,['label','sample','start','kind','mode','count','reply'],'all saved response/input fields');assert.equal(saved.label,row.label);assert.equal(saved.sample,j);assert.equal(BigInt(saved.start),imports.STARTS[j]);for(const k of ['kind','mode','count'])assert.equal(saved[k],row[k]);equal(saved.reply,row.replies[j],'response was saved before trace parsing');}
    const capture=await captured(row.label,32,'exercise');assert.equal(resolve(row.tracePath),join(directory,'traces',row.label,'trace.json.gz'));assert.equal(row.cycleDebit,capture.receipt.cycleDebit);assert.equal(row.hostMillis,capture.receipt.hostMillis);assert.ok(Number.isFinite(row.hostMillis)&&row.hostMillis>=0);
    const models=row.replies.map((r,j)=>{
      const model=checkReply(r,row,imports.STARTS[j],imports.counterPositions);assert.ok(BigInt(r.body_instructions)<=BigInt(capture.executions[j].instructions),'body Counter0 is a subset of complete endpoint');bodyTotal+=BigInt(r.body_instructions);return model;
    });equal(row.models,models,'saved independent exact business models');
    for(const [saved,observed] of [['instructions','instructions'],['heapPageFees','heapPageFees'],['accessedHeapRegions','accessedHeapRegions'],['dirtyHeapRegions','dirtyHeapRegions'],['committedInstructions','committedInstructions'],['abortedInstructions','abortedInstructions'],['committedHeapPageFees','committedHeapPageFees'],['abortedHeapPageFees','abortedHeapPageFees'],['attemptCounts','attemptCount']])equal(row[saved],stats(capture.logicalCalls.map(e=>e[observed])),row.label+'/'+saved);
    equal(row.executionGroups,capture.logicalCalls,'all saved logical/physical execution groups');auditAttemptAccounting(row.attemptAccounting,capture);
    for(const [saved,field] of [['bodyCounter0','body_instructions'],['work','work'],['reservedBlocks','reserved_blocks']])equal(row[saved],stats(row.replies.map(r=>r[field])),row.label+'/'+saved);
    rows.push({label:row.label,family:row.family,kind:row.kind,mode:row.mode,count:row.count,starts:row.starts,replies:row.replies,metrics:Object.fromEntries(METRICS.map(k=>[k,row[k]])),businessReplySha256:sha(JSON.stringify(row.replies.map((r,j)=>[row.starts[j],Object.fromEntries(BUSINESS.map(k=>[k,r[k]]))]))),physicalReplySha256:sha(JSON.stringify(row.replies.map(r=>Object.fromEntries(PHYSICAL.map(k=>[k,r[k]]))))),cycleDebit:row.cycleDebit});
  }
  equal(result.lifecycle.map(x=>[x.name,x.status]),['stable-write-trap-rollback','same-wasm-keep-stable-marker','contract-rejection-rollback','post-pipelines-keep-and-fresh-stable-write'].map(name=>[name,'PASS']));
  const checkState=(state,calls,checksum,marker)=>{keys(state,['calls','last_checksum','marker','allocated_blocks'],'known State fields');for(const [k,v] of Object.entries({calls,last_checksum:checksum,marker,allocated_blocks:1n}))assert.equal(uint(state[k],64,k,{string:true}),v);};
  for(const i of [0,1])checkState(result.lifecycle[i].state,0n,0n,123456n);
  const last=rows.at(-1);checkState(result.lifecycle[3].state,BigInt(cases.length)*33n,BigInt(last.replies.at(-1).checksum),654321n);
  await auditMemory(result.initial,wasm,imports.IDL);await auditMemory(result.final,wasm,imports.IDL);equal(await load(join(directory,'inspection/initial.json')),result.initial);equal(await load(join(directory,'inspection/final.json')),result.final);
  const finished=await context.finish(context.ids.size,cases.length+1),raw={...finished,physicalAttempts:context.ids.size,completeCommittedExecutions:context.logical.size};assert.equal(raw.completeCommittedExecutions,(cases.length+1)*32);const primary=context.traces.filter(t=>t.label!=='noop');
  const sum=(xs,f)=>xs.reduce((n,x)=>n+BigInt(f(x)),0n);
  const primaryAccounting=accounting.filter(x=>x.label!=='noop');
  return {status:'PASS',directory,resultSha256:sha(bytes),hostRoot,provenance,artifacts,fixture:{guestCommit:fixture.guestCommit,reviewedSourceChanges:fixture.reviewedSourceChanges??[]},primaryRows:cases.length,primaryReplies:cases.length*32,families:26,
    aggregatePrimary:{instructions:sum(primary,x=>x.instructions),heapFees:sum(primary,x=>x.heapFees),committedInstructions:sum(primary,x=>x.committedInstructions),abortedInstructions:sum(primary,x=>x.abortedInstructions),abortedAttempts:sum(primary,x=>x.abortedAttempts),abortedMemoryDetailsUnavailable:sum(primary,x=>x.abortedMemoryDetailsUnavailable),bodyCounter0:bodyTotal,cycleDebit:sum(primaryAccounting,x=>x.cycleDebit),canisterSchedulerRoundInstructions:sum(primaryAccounting,x=>x.canisterSchedulerRoundInstructions),subnetSchedulerRoundInstructions:sum(primaryAccounting,x=>x.subnetSchedulerRoundInstructions)},
    primaryLedgers:{canister:mergeLedgerTotals(primaryAccounting.map(x=>x.runtimeLedgerTotals)),subnet:mergeLedgerTotals(primaryAccounting.map(x=>x.subnetLedgerTotals))},noop,rows,accounting,runtimeConfigurations,lifecycle:result.lifecycle,memory:{initial:result.initial,final:result.final},...raw,
    limitations:['All rows measure construction, preparation, complete verification and retirement; no isolated mutation cost or no-op subtraction.','Raw primary captures bind execution/module identity, every committed/discarded instruction and recorded page counter, and cycle/scheduler accounting. Region totals describe mandatory complete committed ranges; unavailable discarded ranges remain explicit. Ordinary captures do not collect a per-function static/API instruction profile.','Offline audit can replay retained lifecycle assertions and snapshots, not recreate unrecorded individual trap/KEEP calls.','Approximate estimates remain approximate. Count-Min exact matrix and DDS weighted-rank sum are independently checked; same-implementation reference equality alone is not independent statistical accuracy qualification.','Reserved blocks are observed live ownership, not internal allocation peaks or capacity; heap regions are not a stable page trace.','Current-source standalone embedder default zero is overwritten by scheduler configuration; audited server has scheduler.page_overhead=5000 and observed80k per64KiB access or dirty region. This does not assert deployed-mainnet configuration.']};
}
function compareAudits(before,after){
  equal(before.provenance,after.provenance,'same frozen normalized host sources');assert.equal(before.primaryRows,after.primaryRows,'complete matching matrix');assert.equal(before.rows.length,before.primaryRows);assert.equal(after.rows.length,after.primaryRows);
  const bGuest=before.artifacts.normal.fixtureGuestHashes,aGuest=after.artifacts.normal.fixtureGuestHashes;keys(aGuest,Object.keys(bGuest),'same complete guest file set');
  const guestFixtureSourceChanges=Object.keys(bGuest).sort().filter(path=>bGuest[path]!==aGuest[path]).map(path=>({path,before:bGuest[path],after:aGuest[path]}));
  if(guestFixtureSourceChanges.length){assert.equal(before.primaryRows,156);equal(guestFixtureSourceChanges.map(x=>x.path),['bench/minima-writes/src/lab/pipelines.rs','bench/minima-writes/src/root/mod.rs'],'only the reviewed grouped API fixture and native test files may differ');equal(guestFixtureSourceChanges,after.fixture.reviewedSourceChanges,'separate final guest receipt explicitly reviews every byte change');}
  equal(before.artifacts.normal.normalizedBuild,after.artifacts.normal.normalizedBuild,'matched compiler/profile/flags after separate guest-root normalization');assert.equal(before.artifacts.normal.wireSha256,after.artifacts.normal.wireSha256,'identical typed public interface');
  const bp=before.artifacts.normal.projectHashes,ap=after.artifacts.normal.projectHashes,changes=[],packagedHostSourceChanges=[];
  const reviewedGuest=new Set(guestFixtureSourceChanges.map(x=>x.path));
  const hostOnly=new Set(['README.md','compare.mjs','oracles.mjs','oracles.test.mjs','run.mjs','executions.mjs','executions.test.mjs'].map(p=>'bench/minima-writes/'+p));
  for(const name of [...new Set([...Object.keys(bp),...Object.keys(ap)])].sort())if(bp[name]!==ap[name]){const change={path:name,before:bp[name]??null,after:ap[name]??null};if(hostOnly.has(name))packagedHostSourceChanges.push(change);else if(reviewedGuest.has(name)){assert.equal(change.before,bGuest[name]);assert.equal(change.after,aGuest[name]);}else{assert.ok(/^ver1\/crates\/cdk-rsx-(engine|collections)-minima\//.test(name),'unexplained non-Minima compiled source change: '+name);changes.push(change);}}
  const rows=before.rows.map((b,i)=>{
    const a=after.rows[i];for(const k of ['label','family','kind','mode','count'])assert.equal(a[k],b[k]);equal(a.starts,b.starts);assert.equal(a.businessReplySha256,b.businessReplySha256,a.label+' every business reply');
    const metrics={};for(const key of METRICS){const av=BigInt(a.metrics[key].total),bv=BigInt(b.metrics[key].total);metrics[key]={before:b.metrics[key],after:a.metrics[key],deltaTotal:av-bv,percent:bv===0n?null:100*Number(av-bv)/Number(bv)};}
    const bulkApiAssisted=guestFixtureSourceChanges.length>0&&a.mode===1&&[2,15,23].includes(a.kind);
    return {label:a.label,family:a.family,count:a.count,mode:a.mode,metrics,changedPhysicalReply:a.physicalReplySha256!==b.physicalReplySha256,...(bulkApiAssisted?{scope:'API-assisted complete logical-work comparison: baseline scalar calls; final Main grouped API calls, with different preparation/order and I/O.'}:{})};
  });
  return {status:'PASS',beforeResultSha256:before.resultSha256,afterResultSha256:after.resultSha256,aggregateBefore:before.aggregatePrimary,aggregateAfter:after.aggregatePrimary,sourceChanges:changes,guestFixtureSourceChanges,packagedHostSourceChanges,bulkApiAssistedRows:rows.filter(x=>x.scope).map(x=>x.label),scope:guestFixtureSourceChanges.length?'All business outputs match for complete temporary lifecycles. The fixture changes for grouped API coverage are explicitly pinned; twelve rows compare scalar baseline calls against equivalent grouped logical work, including preparation and verification. This is not an identical guest-source comparison.':'Identical frozen guest fixture source; matched host and complete logical work.',rows};
}
async function selfTest(){
  const reply={checksum:'36',items:1,verified:1,work:'0',reserved_blocks:'1',body_instructions:'1',estimate:0},row={kind:0,count:1,label:'self-test'};
  equal(checkReply(reply,row,17n),{checksum:36n,items:1n,verified:1n});
  for(const r of [{...reply,unknown:1},{...reply,checksum:'37'},{...reply,work:'1'},{...reply,reserved_blocks:'0'},{...reply,body_instructions:'-1'}])assert.throws(()=>checkReply(r,row,17n));
  assert.equal(ranges([['1','3'],['5','6']],'ranges').total,3n);assert.throws(()=>ranges([['1','3'],['2','4']],'overlap'));
  const events=[{rule_id:'r',unit:'cycles',kind:'debit',amount:'2',nominal_cycles:'2'},{rule_id:'r',unit:'cycles',kind:'debit',amount:'3',nominal_cycles:'3'}];equal(aggregateLedger(events),[{rule_id:'r',unit:'cycles',kind:'debit',events:'2',amount:'5',nominal_cycles:'5'}]);
  const broad='--remap-path-prefix=/main=/guest',narrow='--remap-path-prefix=/main/cargo=/cargo';assert.equal(pathRemappingProof([broad,narrow],'/main').allMappingsRemainEffective,true);assert.throws(()=>pathRemappingProof([narrow,broad],'/main'));equal(pathRemappingProof(['--remap-path-prefix=/main/cargo=/cargo','--remap-path-prefix=/deep=/guest'],'/deep').normalizedMappings,pathRemappingProof([broad,narrow],'/main').normalizedMappings);
  const total=aggregateLedger(events);equal(mergeLedgerTotals([total,total]),[{rule_id:'r',unit:'cycles',kind:'debit',events:'4',amount:'10',nominal_cycles:'10'}]);
  const paths=['bench/minima-writes/src/lab/pipelines.rs','bench/minima-writes/src/root/mod.rs'],bGuest=Object.fromEntries(paths.map(path=>[path,'b'])),aGuest=Object.fromEntries(paths.map(path=>[path,'a']));
  const reviewed=paths.map(path=>({path,before:'b',after:'a'}));
  const mock={provenance:{host:'fixed'},primaryRows:156,fixture:{reviewedSourceChanges:[]},artifacts:{normal:{fixtureGuestHashes:bGuest,projectHashes:{...bGuest},normalizedBuild:{flags:'same'},wireSha256:'same'}},rows:Array.from({length:156},(_,i)=>({label:'row-'+i,family:'family',kind:2,count:1,mode:i<4?1:0,starts:['17'],businessReplySha256:'same',physicalReplySha256:'physical',metrics:Object.fromEntries(METRICS.map(k=>[k,{total:'32'}]))})),aggregatePrimary:{instructions:'4992'}};
  const same=compareAudits(mock,structuredClone(mock));assert.equal(same.guestFixtureSourceChanges.length,0);
  const grouped=structuredClone(mock);grouped.artifacts.normal.fixtureGuestHashes=aGuest;grouped.artifacts.normal.projectHashes={...aGuest};grouped.fixture.reviewedSourceChanges=reviewed;
  const comparison=compareAudits(mock,grouped);assert.equal(comparison.guestFixtureSourceChanges.length,2);assert.equal(comparison.bulkApiAssistedRows.length,4);
  for(const mutate of [a=>{a.fixture.reviewedSourceChanges=[]},a=>{a.artifacts.normal.projectHashes['unexplained/source.rs']='x'},a=>{a.rows[0].businessReplySha256='changed'},a=>{a.rows.pop()}]){const bad=structuredClone(grouped);mutate(bad);assert.throws(()=>compareAudits(mock,bad));}
  return {status:'PASS',checks:'effective path-remap precedence and rejection, all known reply fields, business/physical separation, unsigned widths, nonoverlapping ranges, full ledger merge, matched guest or explicitly reviewed grouped API changes, source/reply/matrix rejection'};
}
function argumentsOf(argv){const a={};for(let i=0;i<argv.length;i++){assert.match(argv[i],/^--[a-z-]+$/);const k=argv[i].slice(2);assert.ok(['run','peer','out','host-root','fixture-receipt','peer-fixture-receipt','host-source-archive','self-test'].includes(k));if(k==='self-test')a[k]=true;else{assert.ok(argv[i+1]&&!argv[i+1].startsWith('--'));a[k]=argv[++i];}}return a;}
export async function main(argv=process.argv.slice(2)){
  const args=argumentsOf(argv);if(args['self-test'])return console.log(JSON.stringify(await selfTest(),json,2));assert.ok(args.run&&args.out,'--run RESULT_DIR --out NEW_AUDIT.json [--peer AFTER_RESULT_DIR]');
  const hostRoot=resolve(args['host-root']??HOST_ROOT);assert.equal(hostRoot,HOST_ROOT,'existing auditor helpers are pinned to the explicit short main host root');
  const fixturePath=resolve(args['fixture-receipt']??join(HERE,'freeze.json')),fixture=await load(fixturePath),peerFixturePath=args['peer-fixture-receipt']?resolve(args['peer-fixture-receipt']):fixturePath,peerFixture=peerFixturePath===fixturePath?fixture:await load(peerFixturePath);if(args['peer-fixture-receipt'])assert.ok(args.peer,'peer fixture requires --peer');
  const [{matrix,STARTS},{counterPositions},{IDL}]=await Promise.all([import(pathToFileURL(join(hostRoot,'bench/minima-writes/oracles.mjs')).href),import(pathToFileURL(join(hostRoot,'bench/minima/sketches.mjs')).href),import(pathToFileURL(join(hostRoot,'bench/minima/measurement.mjs')).href)]);
  const hostArchive=args['host-source-archive']?JSON.parse(gunzipSync(await readFile(args['host-source-archive']))):null;const imports={matrix,STARTS,counterPositions,IDL},before=await auditRun(args.run,hostRoot,fixture,imports,hostArchive),after=args.peer?await auditRun(args.peer,hostRoot,peerFixture,imports,hostArchive):null;
  const remapProbePath=join(HERE,'rustc-remap-precedence-probe.json'),remapProbeBytes=await readFile(remapProbePath),remapProbe=JSON.parse(remapProbeBytes);assert.equal(remapProbe.status,'PASS');assert.equal(remapProbe.compiler,before.artifacts.normal.compiler,'remap semantics probed using exact cohort compiler');
  const inputReceipts={remapProbe:{path:remapProbePath,sha256:sha(remapProbeBytes),scope:remapProbe.scope},fixture:{path:fixturePath,sha256:sha(await readFile(fixturePath))},...(args.peer?{peerFixture:{path:peerFixturePath,sha256:sha(await readFile(peerFixturePath))}}:{}),...(args['host-source-archive']?{hostArchive:{path:resolve(args['host-source-archive']),sha256:sha(await readFile(args['host-source-archive']))}}:{})};
  const report={status:'PASS',inputReceipts,auditor:{path:fileURLToPath(import.meta.url),sha256:sha(await readFile(fileURLToPath(import.meta.url))),existingCommon:{path:COMMON,sha256:sha(await readFile(COMMON))}},before,...(after?{after,comparison:compareAudits(before,after)}:{})};
  await writeFile(resolve(args.out),JSON.stringify(report,json,2)+'\n',{flag:'wx'});console.log(JSON.stringify({status:'PASS',runs:after?2:1,rowsPerRun:before.primaryRows,primaryCallsPerRun:before.primaryReplies,committedExecutionsPerRun:before.completeCommittedExecutions,out:resolve(args.out)}));
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();

export {auditAccounting,auditArtifact,checkReply,aggregateLedger,mergeLedgerTotals,RetryContext,compareAudits};
