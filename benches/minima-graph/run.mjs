#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile,mkdir,readFile,writeFile} from 'node:fs/promises';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {KINDS,TOPOLOGIES,Oracle,topology,queries,distant,mixedChanges,matrix,selfTest,apiEdge,apiKey,option,scalar,semanticEdge} from './oracles.mjs';
import {createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256,IDL,Principal} from './measurement.mjs';
import {loadArtifact} from './artifacts.mjs';
import {extractPaperProfile} from '../minima-papers/profile.mjs';
import {stats,executionRows} from '../minima/run.mjs';
import {createWireActor} from '../../tests/pocketic/wire-client.mjs';
const HERE=dirname(fileURLToPath(import.meta.url));
const json=(_,v)=>typeof v==='bigint'?v.toString():v;
const save=(p,v)=>writeFile(p,JSON.stringify(v,json,2)+'\n',{flag:'wx'});
const sha=x=>createHash('sha256').update(x).digest('hex');
function checkInterface(iface) {
  const names=['noop','reset','freeze','mutate','status','grow','lookup','neighbors','scan','bfs_start','bfs_step','intersection'];
  const applicationMethods=iface.methods.filter(m=>m.name!=='set_dispatch_paused');
  assert.deepEqual(applicationMethods.map(x=>x.name).sort(),names.sort());
  for(const m of applicationMethods) {assert.equal(m.mode,m.name==='status'?'query':'update');const reqBytes=m.requestBytes??m.requestLimits?.bytes,resBytes=m.responseBytes??m.responseLimits?.bytes;assert.ok(reqBytes<=2097152);assert.ok(resBytes<=32768);}
}
async function sourceReceipt() {
 const names=['run.mjs','artifacts.mjs','artifacts.test.mjs','oracles.mjs','oracles.test.mjs','arguments.test.mjs','compare.mjs','compare.test.mjs','wire-options.test.mjs','fixtures/wire.json','fixtures/wire-source.json','measurement.mjs','README.md','../minima-papers/profile.mjs','../minima/measurement.mjs','../minima/run.mjs','../minima/pic-http.mjs','../../tests/pocketic/wire-client.mjs','../../tests/pocketic/wire-runtime.mjs','../../tests/pocketic/verify-build.mjs','../../tests/pocketic/binary.mjs','../nyxus-graph/artifacts.mjs','../../tests/pocketic/package-lock.json'];
 const runtime=process.env.CDK_RSX_WIRE_RUNTIME||resolve(HERE,'../../tests/pocketic/.generated/wire-runtime.mjs');
 names.push(runtime,join(dirname(runtime),'wire-codec.mjs'));
 return Object.fromEntries(await Promise.all(names.map(async name=>{const path=resolve(HERE,name),bytes=await readFile(path);return[name,{path,sha256:sha(bytes),bytes:bytes.length}];})));
}
function checkInstalled(info,artifact) {assert.equal(Buffer.from(info.status.module_hash[0]).toString('hex'),artifact.receipt.wasmSha256);}
async function deleteOwnedCanister(session,id) {const targetSubnetId=await session.pic.getCanisterSubnetId(id);assert.ok(targetSubnetId);await session.pic.stopCanister({canisterId:id});await session.pic.updateCall({canisterId:Principal.managementCanister(),targetSubnetId,method:'delete_canister',arg:IDL.encode([IDL.Record({canister_id:IDL.Principal})],[{canister_id:id}])});}
async function populate(actor,kind,shape,vertices) {
 const entries=topology(shape,vertices),oracle=new Oracle(vertices);
 if(kind===0) {await actor.freeze(BigInt(vertices),true,entries.map(apiEdge),false);for(const e of entries)oracle.upsert(e);oracle.revision=BigInt((await actor.status()).revision);}
 else {const state=await actor.reset(kind,BigInt(vertices),true,false);oracle.revision=BigInt(state.revision);for(let start=0;start<entries.length;start+=128){const changes=entries.slice(start,start+128).map(edge=>({remove:false,edge})),expected=changes.map(c=>oracle.apply(c));const r=await actor.mutate(changes.map(c=>({...c,edge:apiEdge(c.edge)})),false);assert.deepEqual(r.previous.map(scalar),expected);assert.equal(BigInt(r.revision),oracle.revision);}}
 oracle.checkState(await actor.status(),{kind});return {oracle,entries};
}
async function validateGraph(actor,oracle,{all=false}={}) {
 const vertices=all?Array.from({length:oracle.vertices},(_,i)=>i):[0,1,Math.floor(oracle.vertices/2),oracle.vertices-2,oracle.vertices-1];
 for(const incoming of [false,true])for(const vertex of vertices){let after=null,found=[];for(let pages=0;pages<2048;pages++){const r=await actor.neighbors(BigInt(vertex),incoming,null,apiKey(after),128);const edges=r.edges.map(semanticEdge);assert.deepEqual(edges,oracle.page(vertex,incoming,null,after,128).edges);assert.equal(r.has_more,oracle.page(vertex,incoming,null,after,128).has_more);found.push(...edges);if(!r.has_more)break;assert.ok(edges.length);after=edges.at(-1);}assert.deepEqual(found,oracle.neighbors(vertex,incoming));}
 const state=await actor.status();oracle.checkState(state);return {...state,collection_policy:Array.from(state.collection_policy)};
}
function makeCall(actor,oracle,row,start) {
 if(row.method==='lookup') {const edges=queries(oracle,start,row.count,row.hot),expected=edges.map(e=>oracle.edge(e.source,e.relation,e.target));return {input:{edges},invoke:()=>actor.lookup(edges.map(apiEdge)),check:r=>{assert.deepEqual(r.values.map(scalar),expected);assert.equal(BigInt(r.revision),oracle.revision);}};}
 if(row.method==='scan') {const vertices=row.hot?[0]:distant(oracle.vertices,start,row.count),expected=oracle.scan(vertices,!!row.incoming,row.relation??null);return {input:{vertices,incoming:!!row.incoming,relation:row.relation??null},invoke:()=>actor.scan(vertices.map(BigInt),!!row.incoming,option(row.relation),65536),check:r=>{assert.equal(BigInt(r.checksum),expected.checksum);assert.equal(r.edges,expected.edges);assert.equal(r.pages,expected.pages);assert.equal(BigInt(r.revision),oracle.revision);}};}
 if(row.method==='intersection') {const left=start%oracle.vertices,right=(start*97+13)%oracle.vertices,relation=row.relation??null,expected=oracle.intersection(left,right,false,relation);return {input:{left,right,relation},invoke:()=>actor.intersection(BigInt(left),BigInt(right),false,option(relation),65536),check:r=>{const actual=r.entries.map(e=>({target:Number(e.target),relation:e.relation,left_weight:e.left_weight,right_weight:e.right_weight}));assert.deepEqual(actual,expected.slice(0,actual.length));if(r.complete)assert.deepEqual(actual,expected);assert.ok(r.work<=65536&&r.batches<=64&&r.edges_loaded<=16384);}};}
 const vertex=start%oracle.vertices,after=row.anchor?{relation:2,target:BigInt(start%oracle.vertices)}:null,relation=row.relation??null,expected=oracle.page(vertex,false,relation,after,row.limit);
 return {input:{vertex,incoming:false,relation,after,limit:row.limit},invoke:()=>actor.neighbors(BigInt(vertex),false,option(relation),apiKey(after),row.limit),check:r=>{assert.deepEqual(r.edges.map(semanticEdge),expected.edges);assert.equal(r.has_more,expected.has_more);assert.equal(BigInt(r.revision),oracle.revision);}};
}
async function finishBfs(actor,oracle,source,target,{incoming=false,relation=null,budget=256,keep=null}={}) {
 const truth=oracle.distances(source,incoming,relation)[target];await actor.bfs_start(BigInt(source),BigInt(target),incoming,option(relation),oracle.vertices);
 const first=await actor.bfs_step(1,1,1);assert.ok(first.work<=1&&first.batches<=1&&first.edges_loaded<=1);
 if(keep)await keep();let r=first;
 for(let i=0;i<4096&&r.status===0;i++){r=await actor.bfs_step(budget,4,256);assert.ok(r.work<=budget&&r.batches<=4&&r.edges_loaded<=256);}
 assert.equal(r.status,truth<0?2:1);assert.equal(scalar(r.distance),truth<0?null:BigInt(truth));return {source,target,incoming,relation,truth,final:r};
}
async function measureMixed(session,id,actor,oracle,{label,kind,shape,samples},rows) {
 // Each logical step contains two distinct physical updates.
 const mixedReplies=[],mixedInputs=[];const mixed=await traceCall(session,{canisterId:id,label:`${label}-mixed`,expectedCalls:samples*2,invoke:async()=>{for(let step=0;step<samples;step++){const changes=mixedChanges(oracle,step),prior=changes.map(c=>oracle.apply(c)),r=await actor.mutate(changes.map(c=>({...c,edge:apiEdge(c.edge)})),false);assert.deepEqual(r.previous.map(scalar),prior);assert.equal(BigInt(r.revision),oracle.revision);const call=makeCall(actor,oracle,{method:'lookup',count:32},step*7919+17),read=await call.invoke();call.check(read);mixedInputs.push({changes,lookup:call.input});mixedReplies.push({mutation:r,lookup:read});}return mixedReplies;}});
 const executions=mixed.summary.rows.filter(x=>x.category==='replicated');assert.equal(executions.length,samples*2);rows.push({kind,layout:KINDS[kind],shape,name:'mixed-upsert-remove-read',samples,logicalMutationsPerStep:8,logicalLookupsPerStep:32,physicalUpdatesPerStep:2,inputs:mixedInputs,replies:mixedReplies,instructions:stats(executions.map(x=>x.instructions)),summary:mixed.summary,tracePath:mixed.tracePath});await validateGraph(actor,oracle);
}
export function measurementProtocol(args) {return args['screen-only']?{name:'bounded-performance-screen-v1',lifecycle:'Omitted: full BFS completion, KEEP upgrades, rollback, growth, contract rejection and drop/reuse. These require separately completed full lifecycle runs.',bfs:'Constructor plus bounded progress only; no complete-search cost claim.',mixed:'One isolated zero-weight edge is prepared before measured mutation/read steps.'}:{name:'full-lifecycle-v1'};}
export function parseArguments(argv) {const args={samples:32,vertices:512};for(let i=0;i<argv.length;i++){const name=argv[i].replace(/^--/,'');assert.ok(['artifact','reject-artifact','io-artifact','out','pocket-ic','samples','vertices','kinds','shapes','self-test','skip-profiles','all-neighbors','screen-only'].includes(name),`Unknown option ${argv[i]}`);if(['self-test','skip-profiles','all-neighbors','screen-only'].includes(name))args[name]=true;else args[name]=argv[++i];}args.samples=Number(args.samples);args.vertices=Number(args.vertices);assert.ok(args.samples>=1&&args.samples<=32);assert.ok(args.vertices>=32&&args.vertices<=16384);return args;}
export async function main(argv=process.argv.slice(2)) {
 const args=parseArguments(argv);if(args['self-test']){console.log(JSON.stringify(selfTest(),json,2));return;}
 for(const name of ['artifact','reject-artifact','out'])assert.ok(args[name],`Missing --${name}`);
 const output=resolve(args.out);await mkdir(output);const rows=[],profiles=[],lifecycle=[],setup=[],diagnostic=[],guestPolicyObservations=[];let session,normal,reject,io,provenance;
 const recordPolicyObservation=async(state,context)=>{const record={...context,...state,collection_policy:Array.from(state.collection_policy),policyHex:Buffer.from(state.collection_policy).toString('hex'),scope:'Guest-reported graph contract; diagnostic identity only (zero when no graph is selected).'};guestPolicyObservations.push(record);await appendFile(join(output,'guest-policy-observations.ndjson'),JSON.stringify(record,json)+'\n');};
 try {
  provenance=await sourceReceipt();await save(join(output,'sources.json'),provenance);
  normal=await loadArtifact(args.artifact,'primary',checkInterface);reject=await loadArtifact(args['reject-artifact'],'reject-contract',checkInterface);if(args['io-artifact'])io=await loadArtifact(args['io-artifact'],'io-counts',checkInterface);
  assert.ok(!normal.receipt.features.includes('io-counts'));assert.ok(reject.receipt.features.includes('reject-contract'));if(io)assert.ok(io.receipt.features.includes('io-counts'));
  await save(join(output,'artifacts.json'),{normal:normal.receipt,reject:reject.receipt,io:io?.receipt});
  session=await createSession({outputDir:output,binaryPath:args['pocket-ic']??'/home/devbox/.local/bin/pocket-ic'});
  const kinds=args.kinds?args.kinds.split(',').map(Number):[0,1,2,3],shapes=args.shapes?args.shapes.split(','):TOPOLOGIES;
  for(const kind of kinds)for(const shape of shapes) {
   assert.ok(KINDS[kind]&&TOPOLOGIES.includes(shape));assert.ok(topology(shape,args.vertices).length<=65536,'Dataset exceeds admitted edge build bound; use a smaller dense graph');const label=`${KINDS[kind]}-${shape}`,id=await session.pic.createCanister({cycles:100_000_000_000_000_000n});
   await session.pic.installCode({canisterId:id,wasm:normal.wasm,arg:normal.init});const actor=createWireActor({pic:session.pic,canisterId:id,interface:normal.iface});
   const upgrade=async artifact=>{const before=await actor.status();await session.pic.upgradeCanister({canisterId:id,wasm:artifact.wasm,arg:artifact.init,upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});checkInstalled(await inspectCanister(session,id),artifact);const after=await actor.status();await recordPolicyObservation(after,{label,phase:'after-successful-upgrade',wasmSha256:artifact.receipt.wasmSha256});assert.deepEqual(after,before,'KEEP changed graph status');};
   const empty=await inspectCanister(session,id,{label:`${label}-empty`});checkInstalled(empty,normal);await recordPolicyObservation(await actor.status(),{label,phase:'installed-before-population',wasmSha256:normal.receipt.wasmSha256});const began=Date.now();let oracle,entries;const populationCalls=kind===0?1:1+Math.ceil(topology(shape,args.vertices).length/128);const population=await traceCall(session,{canisterId:id,label:`${label}-population`,expectedCalls:populationCalls,invoke:async()=>{({oracle,entries}=await populate(actor,kind,shape,args.vertices));return {admittedEdges:entries.length};}});const graphState=await validateGraph(actor,oracle,{all:args['all-neighbors']});await recordPolicyObservation(graphState,{label,phase:'populated',wasmSha256:normal.receipt.wasmSha256});const populated=await inspectCanister(session,id,{label:`${label}-populated`});
   setup.push({label,entries:entries.length,empty,populated,graphState,sourceEdgeSha256:sha(JSON.stringify(entries)),replicatedPopulationCalls:populationCalls,populationInstructions:population.summary.groups.replicated.instructions,populationSummary:population.summary,populationTrace:population.tracePath,hostPopulationMillis:Date.now()-began,scope:'Complete constructor/build and mutable seed update totals captured together, including request handling, preparation, sorting and writes. Observer queries are separate trace groups. Host time also includes exact validation and is diagnostic.'});
   for(const row of matrix()) {
    const warm=makeCall(actor,oracle,row,17);warm.check(await warm.invoke());const inputs=[],replies=[];
    const measurement=await traceCall(session,{canisterId:id,label:`${label}-${row.name}`,expectedCalls:args.samples,invoke:async()=>{for(let sample=0;sample<args.samples;sample++){const call=makeCall(actor,oracle,row,17+sample*7919);const r=await call.invoke();call.check(r);inputs.push(call.input);replies.push(r);}return replies;}});
    const executions=executionRows(measurement,row.method,args.samples);const result={kind,layout:KINDS[kind],shape,...row,samples:args.samples,logicalQueriesPerCall:row.count??1,inputs,replies,instructions:stats(executions.map(x=>x.instructions)),bodyCounter0:stats(replies.map(x=>x.measurement.body_instructions)),heapPageInstructions:stats(executions.map(x=>x.pageAccessInstructions)),accessedHeapRegions:stats(executions.map(x=>x.accessedPages)),dirtyHeapRegions:stats(executions.map(x=>x.dirtyPages)),cycles:measurement.metadata.cycleDebit,hostWindowMillis:measurement.hostMillis,tracePath:measurement.tracePath,scope:'Complete fresh update executions including request/reply, scratch, preparation and page charges. Body Counter0 is separate; no no-op subtraction; software IO disabled.'};rows.push(result);await appendFile(join(output,'rows.ndjson'),JSON.stringify(result,json)+'\n');
   }
   const bfsSource=0,bfsTarget=args.vertices-1;const bfsSetup=await traceCall(session,{canisterId:id,label:`${label}-bfs-constructor`,expectedCalls:1,invoke:()=>actor.bfs_start(BigInt(bfsSource),BigInt(bfsTarget),false,null,oracle.vertices)});executionRows(bfsSetup,'bfs_start',1);setup.push({label,name:'BFS-constructor',summary:bfsSetup.summary,tracePath:bfsSetup.tracePath});
   await actor.bfs_step(32,1,32);await actor.bfs_start(BigInt(bfsSource),BigInt(bfsTarget),false,null,oracle.vertices);const bfsReplies=[];const bfsMeasured=await traceCall(session,{canisterId:id,label:`${label}-bfs-progress`,expectedCalls:args.samples,invoke:async()=>{for(let sample=0;sample<args.samples;sample++){const r=await actor.bfs_step(32,1,32);assert.ok(r.work<=32&&r.batches<=1&&r.edges_loaded<=32);if(r.status!==0)assert.equal(r.status,2);bfsReplies.push(r);}return bfsReplies;}});const bfsExecutions=executionRows(bfsMeasured,'bfs_step',args.samples);rows.push({kind,layout:KINDS[kind],shape,name:'bounded-BFS-progress',samples:args.samples,logicalQueriesPerCall:null,budgetPerCall:{work:32,batches:1,edges:32},replies:bfsReplies,instructions:stats(bfsExecutions.map(x=>x.instructions)),summary:bfsMeasured.summary,tracePath:bfsMeasured.tracePath,scope:'Fresh update executions along one retained bounded search trajectory after explicit restart; each reply preserves actual work/status. Constructor is captured separately. Terminal rows are visible, not assumed to perform traversal.'});
   if(!args['skip-profiles'])for(const name of ['lookup-scalar-distant','scan-hot']) {
    const row=matrix().find(r=>r.name===name),call=makeCall(actor,oracle,row,17);const control=await traceCall(session,{canisterId:id,label:`${label}-${name}-profile-control`,expectedCalls:1,invoke:call.invoke});call.check(control.value);const profiled=await traceCall(session,{canisterId:id,label:`${label}-${name}-profile`,expectedCalls:1,profile:true,invoke:call.invoke});call.check(profiled.value);profiles.push({label,name,profile:extractPaperProfile(profiled),control:control.summary,profiled:profiled.summary,observerInstructionDelta:BigInt(profiled.summary.groups.replicated.instructions)-BigInt(control.summary.groups.replicated.instructions),controlTrace:control.tracePath,profileTrace:profiled.tracePath});
   }
   if(args['screen-only']) {
    if(kind!==0) {
     const change={remove:false,edge:{source:args.vertices-1,target:0,relation:0,weight:0}},expected=oracle.apply(change),changed=await actor.mutate([{...change,edge:apiEdge(change.edge)}],false);assert.deepEqual(changed.previous.map(scalar),[expected]);assert.equal(BigInt(changed.revision),oracle.revision);
     await measureMixed(session,id,actor,oracle,{label,kind,shape,samples:args.samples},rows);
    }
    await recordPolicyObservation(await actor.status(),{label,phase:'bounded-screen-complete',wasmSha256:normal.receipt.wasmSha256});await deleteOwnedCanister(session,id);continue;
   }
   await upgrade(normal);await validateGraph(actor,oracle);lifecycle.push({label,name:'populated-same-artifact-KEEP',status:'PASS'});
   const bfs=await finishBfs(actor,oracle,0,args.vertices-2,{keep:()=>upgrade(normal)});lifecycle.push({label,name:'bounded-BFS-pending-KEEP',status:'PASS',bfs});
   lifecycle.push({label,name:'BFS-unreachable-isolated-target',status:'PASS',bfs:await finishBfs(actor,oracle,0,args.vertices-1)});
   if(kind!==0) {
    await actor.bfs_start(0n,BigInt(args.vertices-2),false,null,args.vertices);await actor.bfs_step(1,1,1);
    const change={remove:false,edge:{source:args.vertices-1,target:0,relation:0,weight:0}},state=await actor.status();await assert.rejects(()=>actor.mutate([{...change,edge:apiEdge(change.edge)}],true),/graph mutation rollback probe/);assert.deepEqual(await actor.status(),state);await validateGraph(actor,oracle);lifecycle.push({label,name:'update-trap-rollback',status:'PASS'});
    const expected=oracle.apply(change),changed=await actor.mutate([{...change,edge:apiEdge(change.edge)}],false);assert.deepEqual(changed.previous.map(scalar),[expected]);assert.equal(BigInt(changed.revision),oracle.revision);await assert.rejects(()=>actor.bfs_step(256,4,256));await validateGraph(actor,oracle);lifecycle.push({label,name:'mutation-invalidates-traversal',status:'PASS'});
    await measureMixed(session,id,actor,oracle,{label,kind,shape,samples:args.samples},rows);
    const oldVertices=oracle.vertices,oldRevision=oracle.revision;await actor.grow(BigInt(oldVertices),false);assert.equal(BigInt((await actor.status()).revision),oldRevision);await assert.rejects(()=>actor.grow(BigInt(oldVertices-1),false));await actor.grow(BigInt(oldVertices+7),false);oracle.vertices+=7;oracle.revision++;oracle.checkState(await actor.status());await validateGraph(actor,oracle);lifecycle.push({label,name:'growth-domain-noop-shrink-and-old-edges',status:'PASS'});
    const saved=await actor.status();await assert.rejects(()=>actor.reset(kind,BigInt(args.vertices),true,true),/graph reset rollback probe/);assert.deepEqual(await actor.status(),saved);await validateGraph(actor,oracle);lifecycle.push({label,name:'drop-reuse-reset-trap-rollback',status:'PASS'});
   } else {const saved=await actor.status();await assert.rejects(()=>actor.freeze(BigInt(args.vertices),true,entries.map(apiEdge),true),/graph freeze rollback probe/);assert.deepEqual(await actor.status(),saved);await validateGraph(actor,oracle);lifecycle.push({label,name:'frozen-replacement-trap-rollback',status:'PASS'});}
   await assert.rejects(()=>upgrade(reject),/root catalog rejected[\s\S]*CanisterCalledTrap/);await validateGraph(actor,oracle);lifecycle.push({label,name:'contract-reject-before-open',status:'PASS'});
   if(io){await upgrade(io);const row=matrix().find(r=>r.name==='scan-hot'),call=makeCall(actor,oracle,row,17),measured=await traceCall(session,{canisterId:id,label:`${label}-diagnostic-io`,expectedCalls:1,invoke:call.invoke});call.check(measured.value);diagnostic.push({label,result:measured.value,summary:measured.summary,tracePath:measured.tracePath,scope:'Separate instrumented artifact; provider payload calls/bytes exclude allocation zeroing/growth and are not primary instruction totals.'});await upgrade(normal);}
   const reused=await actor.reset(1,BigInt(args.vertices),true,false);assert.equal(BigInt(reused.edges),0n);assert.equal(BigInt(reused.root_blocks),BigInt(reused.blocks));await upgrade(normal);assert.deepEqual(await actor.status(),reused);lifecycle.push({label,name:'committed-drop-reuse-KEEP',status:'PASS'});
   await save(join(output,`${label}-lifecycle.json`),lifecycle.filter(r=>r.label===label));await deleteOwnedCanister(session,id);
  }
  assert.deepEqual(await sourceReceipt(),provenance,'Harness changed during execution');const result={status:'PASS',protocol:measurementProtocol(args),serverSha256:PINNED_POCKET_IC_SHA256,samples:args.samples,vertices:args.vertices,artifacts:{normal:normal.receipt,reject:reject.receipt,io:io?.receipt},rows,profiles,setup,lifecycle,diagnostic,guestPolicyObservations,provenance};await save(join(output,'result.json'),result);console.log(JSON.stringify({status:'PASS',rows:rows.length,profiles:profiles.length,lifecycle:lifecycle.length},json,2));
 } catch(error) {await save(join(output,'failure.json'),{status:'FAIL',error:String(error),stack:error.stack,rows,profiles,setup,lifecycle,diagnostic,guestPolicyObservations});throw error;} finally {if(session)await session.shutdown();}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();
