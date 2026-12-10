#!/usr/bin/env node
import assert from 'node:assert/strict';
import {appendFile,mkdir,readFile,readdir,stat,writeFile} from 'node:fs/promises';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {verifyFrozenArtifact} from '../../nyxus-graph/artifacts.mjs';
import {createSession,traceCall,PINNED_POCKET_IC_SHA256} from '../../minima-graph/measurement.mjs';
import {logicalExecutions} from '../../minima-writes/executions.mjs';
import {METHODS,codecs,layoutContracts,encodeTripwire,decodeTripwire} from './codecs.mjs';
import {LENGTHS,PROFILES,digest,pattern,sample,scenario,validate} from './oracles.mjs';
const HERE=dirname(fileURLToPath(import.meta.url)),CODECS=['wire','tripwire'];
const json=(_,value)=>typeof value==='bigint'?value.toString():value;
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
function stats(values){const items=values.map(BigInt),total=items.reduce((a,b)=>a+b,0n),count=BigInt(items.length);assert.ok(count>0n);const fraction=((total%count)*100_000_000n/count).toString().padStart(8,'0').replace(/0+$/,'');return{samples:items.length,total,min:items.reduce((a,b)=>a<b?a:b),max:items.reduce((a,b)=>a>b?a:b),mean:(total/count).toString()+(fraction?'.'+fraction:''),meanNumerator:total,meanDenominator:items.length};}
async function loadArtifact(path,codec){
 path=resolve(path);if((await stat(path)).isDirectory()){const names=(await readdir(path)).filter(name=>name.endsWith('.manifest.json'));assert.equal(names.length,1);path=join(path,names[0]);}else if(path.endsWith('.wasm'))path=path.slice(0,-5)+'.manifest.json';
 assert.ok(path.endsWith('.manifest.json'));const checked=await verifyFrozenArtifact(path),stem=path.slice(0,-'.manifest.json'.length);
 const get=suffix=>{const raw=checked.outputs.get(stem+suffix);assert.ok(raw,`Missing ${suffix}`);return raw;};
 const iface=JSON.parse(get('.wire.json')),inspect=JSON.parse(get('.inspect.json')),expected=[...METHODS].sort();
 const raw=Object.keys(inspect.raw_methods).filter(name=>!name.startsWith('<cdk-rsx internal>')).sort();
 const applicationMethods=iface.methods.filter(method=>method.name!=='set_dispatch_paused');
 assert.deepEqual(applicationMethods.map(method=>method.name).sort(),codec==='wire'?expected:[]);assert.deepEqual(raw,codec==='tripwire'?expected:[]);
 for(const method of applicationMethods){assert.equal(method.mode,'update');assert.equal(method.requestBytes,2*1024*1024);}
 for(const method of raw)assert.equal(inspect.raw_methods[method],'update');
 assert.deepEqual([...checked.manifest.features].sort(),['default',codec].sort());
 const wasm=get('.wasm'),runtimePath=stem+'.wire.runtime.mjs',constructor=Object.hasOwn(iface,'constructor')&&iface.constructor;
 let init=new Uint8Array();
 if(constructor&&constructor.request.k!=='unit'){
  const runtime=await import(pathToFileURL(runtimePath).href);
  init=runtime.createPayloadCodec({schema:constructor.request,bytes:constructor.requestBytes,nodes:constructor.requestNodes,depth:constructor.requestDepth},iface.types).encode([null]);}
 return{wasm,iface,init,moduleHash:digest(wasm).sha256,runtimePath,receipt:{codec,manifestPath:path,manifest:digest(await readFile(path)),preparedWasm:digest(wasm),rawWasm:digest(get('.raw.wasm')),commit:checked.manifest.commit,features:checked.manifest.features,filesChecked:checked.filesChecked,sourceFiles:checked.sourceFiles,rawMethods:inspect.raw_methods,sourceProof:'Exact canonical output hashes and frozen archived guest-source receipts verified; no live-source relocation claim.'}};
}
async function sources(){const files=['run.mjs','codecs.mjs','../tripwire-codec.mjs','oracles.mjs','oracles.test.mjs','CONTRACT.md','README.md','../../nyxus-graph/artifacts.mjs','../../minima-graph/measurement.mjs','../../minima/measurement.mjs','../../minima/pic-http.mjs','../../minima-writes/executions.mjs','../../../tests/pocketic/binary.mjs','../../../tests/pocketic/verify-build.mjs','../../../tests/pocketic/wire-client.mjs','../../../tests/pocketic/wire-runtime.mjs','../../../tests/pocketic/.generated/wire-runtime.mjs','../../../tests/pocketic/.generated/wire-codec.mjs','../../../tests/pocketic/package.json','../../../tests/pocketic/package-lock.json'];return Object.fromEntries(await Promise.all(files.map(async name=>{const path=resolve(HERE,name);return[name,{path,...digest(await readFile(path))}];})));}
function summarize(rows){const fields=['instructions','heapPageFees','accessPageFees','dirtyPageFees','accessedHeapRegions','dirtyHeapRegions','requestBytes','replyBytes'];return PROFILES.flatMap(profile=>LENGTHS.flatMap(length=>CODECS.map(codec=>{const selected=rows.filter(row=>row.profile===profile&&row.bodyBytes===length&&row.codec===codec);assert.equal(selected.length,8);return{profile,bodyBytes:length,codec,firstRecorded:selected[0],...Object.fromEntries(fields.map(field=>[field,stats(selected.map(row=>row[field]))]))};})));}
export async function hostSelfTest(layoutPath){
 for(const profile of PROFILES)for(let index=0;index<LENGTHS.length;index++){const test=scenario(profile,index,0);validate(test,test.expected);}
 if(layoutPath){const layout=layoutContracts(JSON.parse(await readFile(layoutPath,'utf8')));for(const profile of PROFILES)for(let index=0;index<LENGTHS.length;index++){const test=scenario(profile,index,7);assert.deepEqual(decodeTripwire(layout.request,encodeTripwire(layout.request,test.input)),test.input);assert.deepEqual(decodeTripwire(layout.response,encodeTripwire(layout.response,test.expected)),test.expected);}}
 return{status:'PASS',cohorts:24,layoutChecked:Boolean(layoutPath)};
}
export async function main(argv=process.argv.slice(2)){
 const args={};for(let index=0;index<argv.length;index++){const name=argv[index].replace(/^--/,'');assert.ok(['wire','tripwire','layout','out','pocket-ic','self-test'].includes(name));args[name]=name==='self-test'?true:argv[++index];}
 if(args['self-test']){console.log(JSON.stringify(await hostSelfTest(args.layout),json,2));return;}
 for(const name of['wire','tripwire','layout','out'])assert.ok(args[name],`Missing --${name}`);
 const output=resolve(args.out);await mkdir(output);const rows=[],warmup=[],order=[];let session,source;
 try{
  source=await sources();await save(join(output,'sources.json'),source);
  const loaded=Object.fromEntries(await Promise.all(CODECS.map(async codec=>[codec,await loadArtifact(args[codec],codec)])));
  const layoutBytes=await readFile(resolve(args.layout)),layout=JSON.parse(layoutBytes);await writeFile(join(output,'layout.json'),layoutBytes,{flag:'wx'});
  const selected=codecs(loaded.wire.iface,layout,await import(pathToFileURL(loaded.wire.runtimePath).href));
  await save(join(output,'artifacts.json'),{artifacts:Object.fromEntries(CODECS.map(codec=>[codec,loaded[codec].receipt])),layout:{path:resolve(args.layout),...digest(layoutBytes)},scope:'Separate Wire/Tripwire compute images; canonical archived sources and actual artifact Wire runtime. No Candid/storage or whole-application workload claim.'});
  process.env.CDK_RSX_BENCH_TMPDIR??='/dev/shm/twpath';session=await createSession({outputDir:output,...(args['pocket-ic']?{binaryPath:args['pocket-ic']}:{})});
  const canisters={};for(const codec of CODECS){const canisterId=await session.pic.createCanister({cycles:100_000_000_000_000_000n});canisters[codec]=canisterId;await session.pic.installCode({canisterId,wasm:loaded[codec].wasm,arg:loaded[codec].init});const input={user_id:42n,nonce:73n,body:pattern(32,239)},test={profile:'compute',length:32,repetition:-1,expected:sample(73n,input.body)},request=selected[codec].encode('compute',input),reply=new Uint8Array(await session.pic.updateCall({canisterId,method:'compute',arg:request}));validate(test,selected[codec].decode('compute',reply));warmup.push({codec,method:'compute',bodyBytes:32,seed:239,nonce:'73',request:digest(request),reply:digest(reply),included:false});}
  await save(join(output,'warmup.json'),warmup);
  for(let profileIndex=0;profileIndex<PROFILES.length;profileIndex++)for(let lengthIndex=0;lengthIndex<LENGTHS.length;lengthIndex++)for(let repetition=0;repetition<8;repetition++){
   const profile=PROFILES[profileIndex],test=scenario(profile,lengthIndex,repetition),codecOrder=(profileIndex+lengthIndex+repetition)%2===0?CODECS:[...CODECS].reverse();order.push({profile,bodyBytes:test.length,repetition,codecs:codecOrder});
   for(const codec of codecOrder){const request=selected[codec].encode(profile,test.input);assert.ok(request.length<=2*1024*1024);let reply;const captured=await traceCall(session,{canisterId:canisters[codec],label:`${profile}-n${test.length}-r${repetition}-${codec}`,expectedCalls:1,invoke:async()=>{reply=new Uint8Array(await session.pic.updateCall({canisterId:canisters[codec],method:profile,arg:request}));}});validate(test,selected[codec].decode(profile,reply));const measured=logicalExecutions(captured,{method:profile,calls:1,moduleHash:loaded[codec].moduleHash});assert.equal(measured.attemptAccounting.physicalAttempts,1);const call=measured.perCall[0],access=call.accessedHeapRegions,dirty=call.dirtyHeapRegions;assert.equal(call.heapPageFees,80_000n*(access+dirty));
    const row={profile,codec,bodyBytes:test.length,repetition,seed:test.seed,nonce:test.input.nonce.toString(),expected:test.expected,request:digest(request),reply:digest(reply),requestBytes:request.length,replyBytes:reply.length,
     instructions:call.instructions,heapPageFees:call.heapPageFees,accessPageFees:80_000n*access,dirtyPageFees:80_000n*dirty,accessedHeapRegions:access,dirtyHeapRegions:dirty,
     sourceProvenTripwireBodyCopyBytes:test.expectedBodyCopyBytes,copyScope:'Expected source-level Tripwire copy amount, qualified by separate native full-byte/SourceSpy tests; not an IC syscall counter.',
     wireArgumentInputStorage:codec==='wire'?(request.length<=128?'SDK stack scratch before owned body decode':'SDK owned input buffer before owned body decode'):null,
     consumerScope:test.consumerScope,semanticEquality:'PASS-all-reply-fields',tracePath:captured.tracePath,traceReceiptPath:join(dirname(captured.tracePath),'receipt.json'),rawTrace:{sha256:captured.metadata.rawSha256,bytes:captured.metadata.rawBytes},cycleDebit:captured.metadata.cycleDebit,attemptAccounting:measured.attemptAccounting,
     scope:'Complete physical replicated update: input/header admission and copies, minimal selected accesses, framed/typed reply, cleanup and actual page fees. No full-body scanning algorithm, observer queries or body-counter substitution.'};rows.push(row);await appendFile(join(output,'rows.ndjson'),JSON.stringify(row,json)+'\n');console.log(`${profile} ${test.length} r${repetition} ${codec}: ${call.instructions}`);
   }
  }
  assert.equal(rows.length,384);assert.deepEqual(await sources(),source,'Host sources changed during run');assert.deepEqual(digest(await readFile(resolve(args.layout))),digest(layoutBytes));await save(join(output,'order.json'),order);
  const result={status:'PASS',serverSha256:PINNED_POCKET_IC_SHA256,recordedPhysicalUpdates:rows.length,warmupPhysicalUpdates:warmup.length,cohorts:summarize(rows),rows,artifacts:Object.fromEntries(CODECS.map(codec=>[codec,loaded[codec].receipt])),scope:'Minimal input-path consumer; complete body prepared only for compute, no scanning/checksum application algorithm. Eight recorded repetitions after one excluded warmup per codec.'};await save(join(output,'result.json'),result);console.log(JSON.stringify({status:'PASS',recordedPhysicalUpdates:rows.length},json,2));return result;
 }catch(error){await save(join(output,'failure.json'),{error:String(error),stack:error.stack,rowsCompleted:rows.length,lastCompleted:rows.at(-1)??null,warmup});throw error;}finally{if(session)await session.shutdown();}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();
