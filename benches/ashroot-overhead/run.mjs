// Fresh local canisters, independent state oracle, and complete per-call traces.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir,readFile,readdir,writeFile} from 'node:fs/promises';
import {dirname,join,relative,resolve,isAbsolute} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {spawnSync} from 'node:child_process';
import {gzipSync} from 'node:zlib';
import {World,OPS,compare,definitions,expandCase,json,logicalFloor,migrationWorld,optional,
  outcome,request,semanticOutcome,selfTest as oracleSelfTest} from './oracle.mjs';

const here=dirname(fileURLToPath(import.meta.url));
const option=name=>process.argv.find(v=>v.startsWith(`--${name}=`))?.slice(name.length+3);
const required=name=>{assert.ok(option(name),`Missing --${name}=...`);return resolve(option(name));};
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const rangeCount=ranges=>ranges.reduce((n,[start,end])=>n+BigInt(end)-BigInt(start),0n);
function rangeUnion(ranges){const sorted=ranges.map(([a,b])=>[BigInt(a),BigInt(b)]).sort((a,b)=>compare(a[0],b[0]));
  const merged=[];for(const[a,b]of sorted){assert.ok(a>=0n&&b>=a);const tail=merged.at(-1);
    if(tail&&a<=tail[1])tail[1]=tail[1]>b?tail[1]:b;else merged.push([a,b]);}return merged;}
function pageCoverage(trace){assert.equal(BigInt(trace.wasm_page_size),65536n);const groups=new Map();
  const fields={heapAccessed:'accessed_pages',heapDirty:'dirty_pages',stableAccessed:'stable_accessed_pages',stableDirty:'stable_dirty_pages'};
  const sumAcrossExecutions=Object.fromEntries(Object.keys(fields).map(k=>[k,0n]));
  for(const event of trace.executions){const identity=event.module_hash??'unavailable-module-hash';
    if(!groups.has(identity))groups.set(identity,Object.fromEntries(Object.keys(fields).map(k=>[k,[]])));
    for(const[k,field]of Object.entries(fields)){const ranges=event[field];assert.ok(Array.isArray(ranges),field);
      sumAcrossExecutions[k]+=rangeCount(ranges);groups.get(identity)[k].push(...ranges);}}
  return{unitBytes:65536,source:'Finished trace half-open ranges; separate heap/stable address spaces.',sumAcrossExecutions,
    unionByModule:[...groups].map(([moduleHash,ranges])=>({moduleHash,...Object.fromEntries(Object.entries(ranges).map(([k,v])=>{
      const union=rangeUnion(v);return[k,{ranges:union,pages:rangeCount(union)}];}))})),
    scope:'Sums count repeated pages once per execution; unions are per module hash and memory class, never a mixed address-space union.'};}
const source=resolve(option('source-root')??join(here,'../..'));
const output=required('output'),matrixPath=required('artifacts'),binary=required('pocket-ic');
const inside=relative(here,output);assert.ok(inside.startsWith('..')||isAbsolute(inside),
  'Keep result directories outside the benchmark package/source closure');
const casesPath=resolve(option('cases')??join(here,'cases.json'));
const spec=JSON.parse(await readFile(casesPath,'utf8')),matrix=JSON.parse(await readFile(matrixPath,'utf8'));
assert.equal(spec.format,'ashroot-overhead-cases-v1');assert.equal(matrix.format,'ashroot-overhead-artifacts-v1');
const engines=(option('engines')??spec.engines.join(',')).split(',');
const roles=(option('roles')??spec.roles.join(',')).split(',');
assert.ok(engines.every(e=>spec.engines.includes(e))&&roles.every(r=>spec.roles.includes(r)));
const select=option('select')?new RegExp(option('select')):null;
const selected=spec.cases.filter(c=>!select||select.test(c.id));assert.ok(selected.length,'No selected cases');
const profileOption=option('profile')??'false';
assert.ok(['true','false'].includes(profileOption),'--profile must be true or false');
const instructionProfiling=profileOption==='true';
assert.ok(!instructionProfiling||selected.every(c=>c.category!=='migration'),
  'Bounded instruction profiles require an ordinary selected call, not a multi-execution upgrade');
const loads=spec.populations;
const load=p=>import(pathToFileURL(join(source,p)));
const {verifyBuild}=await load('tests/pocketic/verify-build.mjs');
const {createWireActor,encodeWireInit,encodeWireArgs,decodeWireResponse}=await load('tests/pocketic/wire-client.mjs');
const {createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256,IDL,Principal}=
  await load('benches/minima-graph/measurement.mjs');
assert.equal(PINNED_POCKET_IC_SHA256,'6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6');
await mkdir(dirname(output),{recursive:true});await mkdir(output,{recursive:false});
const save=async(name,value)=>{const path=join(output,name);await mkdir(dirname(path),{recursive:true});
  await writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});return path;};
const git=(root,...args)=>{const r=spawnSync('git',['-C',root,...args],{encoding:'utf8'});
  assert.equal(r.status,0,r.stderr);return r.stdout.trim();};
async function record(path){const bytes=await readFile(path);return{path,bytes:bytes.length,sha256:sha(bytes)};}
async function hostInputs(){const paths=new Set([fileURLToPath(import.meta.url),join(here,'oracle.mjs'),casesPath,
    join(source,'tests/pocketic/package-lock.json'),join(source,'tests/pocketic/package.json')]);
  for(const folder of['tests/pocketic','tests/pocketic/.generated','benches/minima','benches/minima-graph'])
    for(const name of await readdir(join(source,folder)))if(name.endsWith('.mjs'))paths.add(join(source,folder,name));
  return Promise.all([...paths].sort().map(record));}
const provenance={...matrix.source,
  hostRepository:{newstackHead:git(source,'rev-parse','HEAD'),newstackStatus:git(source,'status','--short'),
    sdkHead:git(join(source,'cdk-rsx'),'rev-parse','HEAD'),sdkStatus:git(join(source,'cdk-rsx'),'status','--short')},
  instructionProfiling,
  node:process.version,runner:await record(fileURLToPath(import.meta.url)),cases:await record(casesPath),
  artifactMatrix:await record(matrixPath),hostBefore:await hostInputs(),oracleSelfTest:oracleSelfTest()};
const measurements=[],artifacts={},failures=[];let session,ordinal=0;
function applicable(c,engine,role){if(!(c.engines??spec.engines).includes(engine))return'unsupported engine/ownership capability';
  if(!(c.roles??spec.roles).includes(role))return'case excluded from this compiled image role';return null;}
async function artifact(engine,role,version){const id=`${engine}:${role}:v${version}`;if(artifacts[id])return artifacts[id];
  const entry=matrix.engines?.[engine]?.[role]?.[`v${version}`];assert.ok(entry,`Missing artifact ${id}`);
  const stem=resolve(typeof entry==='string'?entry:entry.stem),manifestPath=stem+'.manifest.json';
  const {manifest,filesChecked}=await verifyBuild(manifestPath);
  assert.equal(manifest.sourceUnchangedDuringBuild,true);assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');
  assert.ok(!manifest.features.includes('counted'),'Native count instrumentation must not enter release Wasm');
  const bytes=await readFile(stem+'.wasm');assert.equal(sha(bytes),manifest.wasmSha256);
  const wireBytes=await readFile(stem+'.wire.json'),iface=JSON.parse(wireBytes);
  for(const method of['run','seed_range','prepare','page','index_page','inspect','info'])assert.ok(iface.methods.some(m=>m.name===method));
  const first=Object.values(artifacts)[0];if(first)assert.deepEqual(wireBytes,first.wireBytes,'Wire contract bytes differ between arms');
  const value={id,stem,manifest,manifestPath,filesChecked,iface,wireBytes,gzip:gzipSync(bytes,{mtime:0}),
    wasmSha256:sha(bytes),manifestSha256:sha(await readFile(manifestPath))};artifacts[id]=value;return value;}
const actor=(id,a)=>createWireActor({pic:session.pic,canisterId:id,interface:a.iface});
async function fresh(a,engine,role){const id=await session.pic.createCanister({cycles:1_000_000_000_000_000n});
  await session.pic.installCode({canisterId:id,wasm:a.gzip,arg:encodeWireInit(a.iface,[])});
  const app=actor(id,a),info=await app.info();assert.equal(info.engine,engine);assert.equal(info.role,role);
  assert.equal(Number(info.version),Number(a.id.at(-1)));return{id,app,info};}
async function destroy(id){await session.pic.stopCanister({canisterId:id});
  const subnet=await session.pic.getCanisterSubnetId(id);const arg=IDL.encode([IDL.Record({canister_id:IDL.Principal})],[{canister_id:id}]);
  await session.pic.updateCall({canisterId:Principal.managementCanister(),targetSubnetId:subnet,method:'delete_canister',arg});}
const expectedSnapshot=w=>({tables:[...w.tables.keys()].sort((a,b)=>a-b).map(t=>[t,w.primary(t)]),
  indexes:[...w.tables.keys()].sort((a,b)=>a-b).flatMap(t=>definitions(t,w.version).flatMap((d,i)=>d.custom?[]:[[t,i,w.entries(t,i)]]))});
async function paged(app,w){const result={tables:[],indexes:[]};for(const t of[...w.tables.keys()].sort((a,b)=>a-b)){
    let after=null,rows=[];for(;;){const page=await app.page(t,optional(after),256);assert.ok(page.length<=256);
      if(!page.length)break;for(const[id]of page){assert.ok(after===null||id>after);after=id;}rows.push(...page);
      assert.ok(rows.length<=w.rows(t).size,`Unbounded primary pagination ${t}`);}result.tables.push([t,rows]);
    for(const[d,i]of definitions(t,w.version).map((d,i)=>[d,i]))if(!d.custom){let cursor=null,entries=[];
      for(;;){const page=await app.index_page(t,i,optional(cursor),256);assert.ok(page.length<=256);if(!page.length)break;
        assert.notDeepEqual(page.at(-1),cursor);entries.push(...page);cursor=page.at(-1);
        assert.ok(entries.length<=w.entries(t,i).length,`Unbounded index pagination ${t}:${i}`);}result.indexes.push([t,i,entries]);}}
  return result;}
async function verify(app,w,label){const expected=expectedSnapshot(w),snap=await app.inspect();
  const actual=snap.truncated?await paged(app,w):{tables:snap.tables,indexes:snap.indexes};
  assert.deepEqual(actual,expected,`${label}: full independently computed state/index oracle`);
  // Public snapshots omit owning body bytes. Confirm their complete digest in
  // unmeasured validation updates, outside the one measured call's trace.
  if(w.tables.has(12))for(const[id]of w.rows(12)){const q=request({op:OPS.DB_WITH_ROW,table:12,key:id,filter:2});
    assert.deepEqual(semanticOutcome(await app.run(q)),w.clone().apply(q),`${label}: owning body ${id}`);}
  return{...actual,truncatedSnapshot:snap.truncated};}
async function capture(id,label,invoke,expectedTrap=false,upgrade=false){let r,error;
  try{r=await traceCall(session,{canisterId:id,label,invoke,profile:instructionProfiling,expectedCalls:upgrade?null:1});}catch(e){error=e;r=e.measurement;if(!r)throw e;}
  assert.equal(Boolean(error),expectedTrap,`${label}: unexpected trap outcome ${error??''}`);
  assert.equal(r.trace.server_binary_hash,PINNED_POCKET_IC_SHA256);
  assert.equal(r.summary.instructionTotalsComplete,true);assert.equal(r.summary.memoryDetailsComplete,true);
  for(const flag of['runtime_costs_truncated','subnet_runtime_costs_truncated','runtime_cost_totals_incomplete','subnet_runtime_cost_totals_incomplete'])assert.equal(r.trace[flag],false,flag);
  assert.equal(r.summary.groups.query.executions,0,'Oracle/query work leaked into a timed update window');
  const nonWasm=(r.trace.runtime_cost_totals??[]).filter(e=>e.unit==='execution_instructions'&&e.kind==='debit');
  const ledger=(r.trace.runtime_cost_totals??[]).filter(e=>e.unit==='cycles');
  const pages=pageCoverage(r.trace);assert.equal(pages.sumAcrossExecutions.heapAccessed,r.summary.groups.replicated.accessedPages);
  assert.equal(pages.sumAcrossExecutions.heapDirty,r.summary.groups.replicated.dirtyPages);
  return{r,error,metrics:{instructions:r.summary.groups.replicated.instructions,
    includedPageInstructions:r.summary.groups.replicated.pageAccessInstructions,
    managementInstructionDebits:nonWasm,totalExecutionInstructions:r.summary.groups.replicated.instructions+
      nonWasm.reduce((n,e)=>n+BigInt(e.amount),0n),cycleDebit:r.metadata.cycleDebit,
    runtimeCycleTotals:ledger,accessedPages:r.summary.groups.replicated.accessedPages,
    dirtyPages:r.summary.groups.replicated.dirtyPages,stableAccessedPages:pages.sumAcrossExecutions.stableAccessed,
    stableDirtyPages:pages.sumAcrossExecutions.stableDirty,pageCoverage:pages,executions:r.summary.groups.replicated.executions,
    discarded:r.summary.groups.replicated.discarded,hostMillis:r.hostMillis,
    apiInstructions:r.value?.api_instructions??null,frameInstructions:r.value?.frame_instructions??null},
    trace:{path:r.tracePath,receipt:join(dirname(r.tracePath),'receipt.json'),
      gzipSha256:r.metadata.gzipSha256,rawSha256:r.metadata.rawSha256,
      rawBytes:r.metadata.rawBytes,gzipBytes:r.metadata.gzipBytes},summary:r.summary};}
async function ordinary(c,engine,role,n){const a=await artifact(engine,role,1),{id,app,info}=await fresh(a,engine,role);
  const expanded=expandCase(c,n,engine),w=expanded.world;let setupCalls=0;
  try{for(const action of expanded.actions){if(action.kind==='seed'){
        for(let done=0;done<action.count;done+=128){await app.seed_range(action.table,action.start+BigInt(done),Math.min(128,action.count-done));setupCalls++;}}
      else{assert.deepEqual(semanticOutcome(await app.run(action.request)),action.expected);setupCalls++;}}
    const tag=`${engine}.${role}.${String(ordinal++).padStart(5,'0')}.${c.id}.n${n}`;
    const before=await verify(app,w,tag+'.before'),resourcesBefore=await inspectCanister(session,id,{label:tag+'.before'});
    const model=w.clone(),expected=model.apply(expanded.request);assert.equal(Boolean(expected.trap),Boolean(c.expect_trap),`${c.id}: spec/model trap disagreement`);
    const wireRequest=encodeWireArgs(a.iface,'run',[expanded.request]);let wireResponse=null;
    const measured=await capture(id,tag,async()=>{wireResponse=await session.pic.updateCall({canisterId:id,method:'run',arg:wireRequest});
      return decodeWireResponse(a.iface,'run',wireResponse);},Boolean(expected.trap));
    if(!expected.trap)assert.deepEqual(semanticOutcome(measured.r.value),expected,`${tag}: independent outcome`);
    const resourcesAfter=await inspectCanister(session,id,{label:tag+'.after'}),after=await verify(app,model,tag+'.after');
    const statePath=await save(`states/${tag}.json`,{before,after,request:expanded.request,expected,
      semanticResult:measured.r.value?semanticOutcome(measured.r.value):null});
    return{caseId:c.id,engine,role,population:n,status:'PASS',category:c.category??'api',
      covers:c.covers,minimum:logicalFloor(w,model,expanded.request,expected,{category:c.category??'api'}),
      declaredMinimum:c.minimum??null,setupCalls,measuredCalls:1,info,
      requestWire:{bytes:wireRequest.length,sha256:sha(wireRequest),base64:Buffer.from(wireRequest).toString('base64')},
      responseWire:wireResponse?{bytes:wireResponse.length,sha256:sha(wireResponse),base64:Buffer.from(wireResponse).toString('base64')}:null,
      ...Object.fromEntries(Object.entries(measured).filter(([k])=>!['r','error'].includes(k))),
      trap:measured.error?String(measured.error):null,state:await record(statePath),
      resourcesBefore,resourcesAfter,artifact:a.id,logicalWork:expected.trap?{rolledBack:true}:expected};
  }finally{await destroy(id);}}
async function migration(c,engine,role,n){const a=await artifact(engine,role,1),target=await artifact(engine,role,2);
  const {id,app,info}=await fresh(a,engine,role),config={...c.migration,
    migration_rows:c.migration.migration_rows==='$n'?n:c.migration.migration_rows};
  const model=migrationWorld(engine,config);try{await app.prepare(config);
    const tag=`${engine}.${role}.${String(ordinal++).padStart(5,'0')}.${c.id}.n${n}`;
    const before=await verify(app,model.old,tag+'.before'),resourcesBefore=await inspectCanister(session,id,{label:tag+'.before'});
    const measured=await capture(id,tag,()=>session.pic.upgradeCanister({canisterId:id,wasm:target.gzip,
      arg:encodeWireInit(target.iface,[]),upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}}),model.trap,true);
    const next=model.trap?app:actor(id,target),after=await verify(next,model.expected,tag+'.after');
    const resourcesAfter=await inspectCanister(session,id,{label:tag+'.after'});
    const statePath=await save(`states/${tag}.json`,{before,after,config,trapExpected:model.trap});
    return{caseId:c.id,engine,role,population:n,status:'PASS',category:'migration',covers:c.covers,
      minimum:logicalFloor(model.old,model.expected,{},model.trap?{trap:true}:outcome(),{category:'migration',config}),
      setupCalls:1,measuredCalls:1,info,config,artifact:a.id,targetArtifact:target.id,
      ...Object.fromEntries(Object.entries(measured).filter(([k])=>!['r','error'].includes(k))),
      trap:measured.error?String(measured.error):null,state:await record(statePath),resourcesBefore,resourcesAfter,
      logicalWork:{sourceRows:[...model.old.tables.values()].reduce((n,m)=>n+m.size,0),
        targetRows:[...model.expected.tables.values()].reduce((n,m)=>n+m.size,0),rolledBack:model.trap}};
  }finally{await destroy(id);}}
try{
  session=await createSession({outputDir:output,binaryPath:binary});
  for(const engine of engines)for(const role of roles)for(const c of selected)for(const n of loads[c.populations??'small']){
    const reason=applicable(c,engine,role);if(reason){measurements.push({caseId:c.id,engine,role,population:n,status:'NOT_APPLICABLE',reason});continue;}
    const row=c.category==='migration'?await migration(c,engine,role,n):await ordinary(c,engine,role,n);
    measurements.push(row);console.log(`${engine}/${role} ${c.id} n=${n} PASS ${row.metrics.instructions} instructions`);
    await save(`receipts/${String(measurements.length).padStart(6,'0')}.json`,row);
  }
  provenance.hostAfter=await hostInputs();assert.deepEqual(provenance.hostAfter,provenance.hostBefore,'Host inputs changed during run');
  const full=!select&&engines.length===spec.engines.length&&roles.length===spec.roles.length;
  await save('result.json',{format:'ashroot-overhead-run-v1',variant:option('variant')??'current',status:full?'PASS':'INCOMPLETE',
    scope:{engines,roles,selectedCases:selected.map(c=>c.id),completeMatrix:full,
      interpretation:'Prepared components, direct integrity reference and Ashroot are separate categories. No globally optimal instruction claim. Host timing is diagnostic.'},
    provenance,artifacts:Object.fromEntries(Object.entries(artifacts).map(([id,a])=>[id,{stem:a.stem,
      manifest:a.manifestPath,manifestSha256:a.manifestSha256,wasmSha256:a.wasmSha256,
      filesChecked:a.filesChecked,build:a.manifest.canonicalBuild}])),measurements,failures});
}catch(error){failures.push({error:String(error.stack??error)});await save('failure.json',{
    format:'ashroot-overhead-run-v1',status:'FAIL',provenance,measurements,failures});throw error;
}finally{if(session)await session.shutdown();}
