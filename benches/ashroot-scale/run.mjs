#!/usr/bin/env node
// Owned local IC calibration. No canister code, identity waiver or migration job.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir,readFile,readdir,writeFile} from 'node:fs/promises';
import {dirname,join,resolve,relative,isAbsolute} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {spawnSync} from 'node:child_process';
import {gzipSync,gunzipSync} from 'node:zlib';
import {calibrate} from './calibration.mjs';
import {json} from './oracle.mjs';
import {transport} from './wire.mjs';
const here=dirname(fileURLToPath(import.meta.url)),option=name=>process.argv.find(a=>a.startsWith(`--${name}=`))?.slice(name.length+3);
const required=name=>{assert.ok(option(name),`Missing --${name}=...`);return resolve(option(name));};
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const git=(path,...args)=>{const r=spawnSync('git',['-C',path,...args],{encoding:'utf8'});assert.equal(r.status,0,r.stderr);return r.stdout.trim();};
export function assertPair(source,target){for(const field of['target','toolchain','compiler_path','host'])assert.equal(target.canonicalBuild[field],source.canonicalBuild[field],`Upgrade ${field} differs`);
  assert.deepEqual(target.canonicalBuild.rustflags,source.canonicalBuild.rustflags,'Upgrade compiler flags differ');
  assert.deepEqual(target.canonicalBuild.profile,source.canonicalBuild.profile,'Upgrade profile differs');
  assert.equal(target.canonicalBuild.compatibility.status,'approved');assert.equal(source.canonicalBuild.compatibility.status,'approved');
  const sourceFacts=source.canonicalBuild.compatibility.context_inputs,targetFacts=structuredClone(target.canonicalBuild.compatibility.context_inputs);
  assert.ok(sourceFacts&&targetFacts,'Complete approved producer context inputs required');
  assert.equal(source.package,'ashroot-scale-canister');assert.equal(target.package,source.package);
  const sourceApps=sourceFacts.packages.filter(p=>p.name===source.package);assert.equal(sourceApps.length,1,'Exact application package identity required');
  const oldApp=sourceApps[0],newApps=targetFacts.packages.filter(p=>p.name===oldApp.name&&p.version===oldApp.version);assert.equal(newApps.length,1);
  const newApp=newApps[0],added=newApp.features.filter(f=>!oldApp.features.includes(f)),removed=oldApp.features.filter(f=>!newApp.features.includes(f));
  assert.deepEqual(added,['v2'],'Only declared application v2 feature may differ');assert.deepEqual(removed,[]);
  const delta={package:{name:oldApp.name,version:oldApp.version},sourceFeatures:oldApp.features.slice(),targetFeatures:newApp.features.slice(),addedFeatures:added,removedFeatures:removed};
  newApp.features=newApp.features.filter(f=>f!=='v2');
  assert.deepEqual(targetFacts,sourceFacts,'Producer inputs differ beyond declared application v2 feature');
  assert.ok(!source.features.includes('v2'));assert.ok(target.features.includes('v2'));
  assert.deepEqual(target.features.filter(f=>f!=='v2').sort(),source.features.slice().sort(),'Upgrade schema axes differ');
  return{sourceContext:source.canonicalBuild.compatibility.context,targetContext:target.canonicalBuild.compatibility.context,explicitAllowedDiff:delta,scope:'Paired-build applicability only. Actual Wasm identities, SDK admission and declared migration guards are unchanged.'};}
export async function main(){const hostRoot=resolve(join(here,'../..')),source=resolve(option('source-root')??hostRoot),output=required('output'),receiptPath=required('artifacts'),binary=required('pocket-ic');
  const inside=relative(here,output);assert.ok(inside.startsWith('..')||isAbsolute(inside),'Keep results outside benchmark/source closure');
  const population=Number(option('population')??100);assert.ok(Number.isInteger(population)&&population>=1&&population<=4090);
  const receipt=JSON.parse(await readFile(receiptPath,'utf8'));assert.equal(receipt.format,'ashroot-schema-scale-artifacts-v1');
  assert.ok(receipt.versions?.v1?.stem,'A canonical V1 artifact is required');
  const load=p=>import(pathToFileURL(join(hostRoot,p)));
  const{verifyBuild}=await load('tests/pocketic/verify-build.mjs');
  const{createSession,traceCall,inspectCanister,PINNED_POCKET_IC_SHA256,Principal}=await load('benches/minima-graph/measurement.mjs');
  assert.equal(PINNED_POCKET_IC_SHA256,'6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6');
  await mkdir(dirname(output),{recursive:true});await mkdir(output,{recursive:false});
  const save=async(name,value)=>{const path=join(output,name);await mkdir(dirname(path),{recursive:true});await writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});return path;};
  const record=async path=>{const bytes=await readFile(path);return{path,bytes:bytes.length,sha256:sha(bytes)};};
  async function hostInputs(){const paths=new Set([fileURLToPath(import.meta.url),join(here,'oracle.mjs'),join(here,'calibration.mjs'),join(here,'wire.mjs'),join(here,'key-vectors.json'),
      join(hostRoot,'tests/pocketic/package-lock.json'),join(hostRoot,'tests/pocketic/package.json')]);
    for(const folder of['tests/pocketic','benches/minima','benches/minima-graph'])for(const name of await readdir(join(hostRoot,folder)))if(name.endsWith('.mjs'))paths.add(join(hostRoot,folder,name));
    return Promise.all([...paths].sort().map(record));}
  const provenance={artifactReceipt:await record(receiptPath),artifactSource:receipt.source,configuration:receipt.configuration,
    hostSource:{root:hostRoot,newstackHead:git(hostRoot,'rev-parse','HEAD'),newstackStatus:git(hostRoot,'status','--short'),sdkHead:git(join(hostRoot,'cdk-rsx'),'rev-parse','HEAD'),sdkStatus:git(join(hostRoot,'cdk-rsx'),'status','--short')},
    canisterSource:{root:source,newstackHead:git(source,'rev-parse','HEAD'),newstackStatus:git(source,'status','--short'),sdkHead:git(join(source,'cdk-rsx'),'rev-parse','HEAD'),sdkStatus:git(join(source,'cdk-rsx'),'status','--short')},
    node:process.version,hostBefore:await hostInputs(),scope:'Exact verified canonical artifacts, artifact-owned SDK Wire codecs, owned pinned PocketIC. Uncompressed size is separate from execution work.'};
  const artifacts={};async function artifact(version){const stem=resolve(receipt.versions[version].stem),manifestPath=stem+'.manifest.json';
    const{manifest,filesChecked}=await verifyBuild(manifestPath);assert.equal(manifest.sourceUnchangedDuringBuild,true);
    assert.equal(manifest.package,'ashroot-scale-canister');
    assert.equal(resolve(manifest.canonicalBuild.manifest_path),join(source,'benches/ashroot-scale/Cargo.toml'),'Selected source root differs from actual artifact source');
    assert.equal(provenance.canisterSource.newstackHead,receipt.source.newstackHead,'Artifact factory identity changed');
    assert.equal(provenance.canisterSource.sdkHead,receipt.source.sdkHead,'Artifact SDK identity changed');assert.equal(manifest.canonicalBuild.target,'wasm64-unknown-unknown');
    assert.equal(manifest.canonicalBuild.compatibility.status,'approved','Canonical compatibility qualification required');
    const wasm=await readFile(stem+'.wasm');assert.equal(sha(wasm),manifest.wasmSha256);
    const iface=JSON.parse(await readFile(stem+'.wire.json','utf8')),runtime=await import(pathToFileURL(stem+'.wire.runtime.mjs'));
    // IC hashes the submitted raw-or-gzip module bytes. Capacity remains the
    // verified uncompressed prepared image; decompression must be exact.
    const submitted=gzipSync(wasm,{mtime:0});assert.deepEqual(gunzipSync(submitted),wasm);
    const value={version,stem,manifest,iface,runtime,wasm:submitted,submittedPayloadSha256:sha(submitted),uncompressedBytes:wasm.length,wasmSha256:sha(wasm)};
    artifacts[version]={stem,manifest:await record(manifestPath),filesChecked,wasmSha256:value.wasmSha256,submittedPayloadSha256:value.submittedPayloadSha256,uncompressedBytes:wasm.length,
      methods:iface.methods.length,declaredRustDtos:null,publishedWireDefinitions:Object.keys(iface.types).length,runtime:await record(stem+'.wire.runtime.mjs'),codec:await record(stem+'.wire.codec.mjs')};return value;}
  let session,id,active,client,ordinal=0;const measurements=[],phases=[],calls={queries:0,updates:0,requestBytes:0,responseBytes:0};
  const controller=Principal.anonymous();
  function bind(a){active=a;client=transport({pic:session.pic,canisterId:id,iface:a.iface,runtime:a.runtime,sender:controller,
    onCall:r=>{calls[r.mode==='update'?'updates':'queries']++;calls.requestBytes+=r.requestBytes;calls.responseBytes+=r.responseBytes;}});return client.app;}
  async function capture(label,invoke,{work={},expectedCalls=1,mode='update',expected}={}){const tag=`${String(ordinal++).padStart(5,'0')}.${label}`;
    const r=await traceCall(session,{canisterId:id,label:tag,invoke,profile:false,expectedCalls});
    if(expectedCalls!==null)assert.equal(r.summary.cacheOrNoWasmExecution,false,'Expected call did not execute guest Wasm');
    assert.equal(r.trace.server_binary_hash,PINNED_POCKET_IC_SHA256);assert.equal(r.summary.instructionTotalsComplete,true);assert.equal(r.summary.memoryDetailsComplete,true);
    for(const field of['runtime_costs_truncated','subnet_runtime_costs_truncated','runtime_cost_totals_incomplete','subnet_runtime_cost_totals_incomplete'])assert.equal(r.trace[field],false,field);
    if(mode==='update')assert.equal(r.summary.groups.query.executions,0,'Validation query leaked into update trace');
    else if(mode==='query'){assert.equal(r.summary.groups.replicated.executions,0);assert.ok(r.summary.groups.query.executions>=1,'Public API query was not executed');}
    const management=(r.trace.runtime_cost_totals??[]).filter(e=>e.unit==='execution_instructions'&&e.kind==='debit');
    const guest=r.summary.groups.replicated.instructions+r.summary.groups.query.instructions;
    const row={label,mode,artifact:active.version,completedExternalCalls:1,completedWork:work,expected,
      guestInstructions:guest,managementInstructionDebits:management,totalExecutionInstructions:guest+management.reduce((n,e)=>n+BigInt(e.amount),0n),
      apiInstructions:r.value?.api_instructions??null,frameInstructions:r.value?.frame_instructions??null,
      executionSummary:r.summary,hostMillis:r.hostMillis,cycleDebit:r.metadata.cycleDebit,
      trace:{path:r.tracePath,receipt:join(dirname(r.tracePath),'receipt.json'),rawSha256:r.metadata.rawSha256,traceGzipSha256:r.metadata.gzipSha256}};
    measurements.push(row);await save(`measurements/${tag}.json`,row);return r.value;}
  try{const first=await artifact('v1');let second=null;if(receipt.versions.v2){second=await artifact('v2');provenance.upgradePair=assertPair(first.manifest,second.manifest);
      assert.deepEqual(first.iface,second.iface,'Public Wire contract changed across migration');assert.equal(artifacts.v1.runtime.sha256,artifacts.v2.runtime.sha256);assert.equal(artifacts.v1.codec.sha256,artifacts.v2.codec.sha256);}
    session=await createSession({outputDir:output,binaryPath:binary});
    id=await session.pic.createCanister({sender:controller,controllers:[controller],cycles:1_000_000_000_000_000n});
    bind(first);await session.pic.installCode({canisterId:id,sender:controller,wasm:first.wasm,arg:client.init});
    const app=client.app,info=await app.info();artifacts.v1.declaredRustDtos=info.named_dtos??null;
    const installed=await inspectCanister(session,id,{sender:controller,label:'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'),first.submittedPayloadSha256);
    const result=await calibrate({app,info,iface:first.iface,configuration:receipt.configuration,population,
      invoke:(req,meta)=>capture(meta.label,()=>client.app.run(req),{...meta,mode:'update'}),
      invokeQuery:(name,args,meta)=>capture(meta.label,()=>client.call(name,args),{...meta,mode:'query'}),
      upgrade:second?async({work})=>{await capture('single-keep-upgrade',()=>session.pic.upgradeCanister({canisterId:id,sender:controller,wasm:second.wasm,
        arg:transport({pic:session.pic,canisterId:id,iface:second.iface,runtime:second.runtime,sender:controller}).init,
        upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}}),{work,expectedCalls:null,mode:'upgrade'});
        const next=bind(second),nextInfo=await next.info(),status=await inspectCanister(session,id,{sender:controller,label:'upgraded'});
        artifacts.v2.declaredRustDtos=nextInfo.named_dtos??null;
        assert.equal(Buffer.from(status.status.module_hash[0]).toString('hex'),second.submittedPayloadSha256);return{app:next,info:nextInfo,iface:second.iface};}:null,
      onPhase:async(label,world)=>{const state=await save(`states/${label}.json`,{version:world.version,tables:world.inspect(),primary:world.tables.map((_,table)=>({table,rows:world.primary(table)})),expectedIndexes:world.tables.map((_,table)=>({table,indexes:world.indexes(table)}))});
        phases.push({label,state:await record(state),resources:await inspectCanister(session,id,{sender:controller,label})});}});
    for(const artifact of Object.values(artifacts)){assert.equal(sha(await readFile(artifact.manifest.path)),artifact.manifest.sha256,'Artifact manifest changed during run');
      const checked=await verifyBuild(artifact.manifest.path);artifact.filesCheckedAfter=checked.filesChecked;}
    provenance.hostAfter=await hostInputs();assert.deepEqual(provenance.hostAfter,provenance.hostBefore,'Host inputs changed during run');
    const guestInstructions=measurements.reduce((n,row)=>n+row.guestInstructions,0n),externalCalls=measurements.reduce((n,row)=>n+row.completedExternalCalls,0);
    await save('result.json',{format:'ashroot-schema-scale-run-v1',status:'PASS',coverage:result.coverage,capabilities:result.capabilities,checks:result.checks,population,
      provenance,artifacts,measurements,phases,completedWork:{measuredExternalCalls:externalCalls,ordinaryUpdates:result.completedCalls,transportCalls:calls},
      instructionTotals:{guestInstructions,scope:'Only traced calls. Validation queries and management inspection are excluded; per-call management instruction debits remain explicit.'},
      capacity:{unit:'uncompressed bytes',artifacts:Object.fromEntries(Object.entries(artifacts).map(([v,a])=>[v,a.uncompressedBytes])),gzipUsedForCapacity:false}});
    console.log(JSON.stringify({status:'PASS',coverage:result.coverage,tables:info.tables,measuredExternalCalls:externalCalls,guestInstructions},json));
  }catch(error){await save('failure.json',{format:'ashroot-schema-scale-run-v1',status:'FAIL',provenance,artifacts,measurements,phases,error:String(error.stack??error),failedMeasurement:error.measurement?{tracePath:error.measurement.tracePath,summary:error.measurement.summary,metadata:error.measurement.metadata}:null});throw error;
  }finally{if(session)await session.shutdown();}}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();
