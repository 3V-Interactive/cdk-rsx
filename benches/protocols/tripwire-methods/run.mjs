#!/usr/bin/env node
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {verifyFrozenArtifact} from '../../nyxus-graph/artifacts.mjs';
import {createSession, traceCall, PINNED_POCKET_IC_SHA256} from '../../minima-graph/measurement.mjs';
import {logicalExecutions} from '../../minima-writes/executions.mjs';
import {encodeWireInit} from '../../../tests/pocketic/wire-client.mjs';
import {contracts, assertRoundtrip, input, validate, digest, sha256, REPRESENTATIVE} from './oracles.mjs';
import {encodeTripwire} from '../tripwire-codec.mjs';

const HERE=dirname(fileURLToPath(import.meta.url));
const json=(_,value)=>typeof value==='bigint'?value.toString():value;
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const TOOLS={
  objdump:{name:'wasm-objdump',sha256:'b3b369698d79ee6f732748b7ad94ca5893c50fb1f39af61ffc136ab02ee0f9b4'},
  wat:{name:'wasm2wat',sha256:'3f203e7e44351bbbfba5f7423ea8bf59275511f0a97a33a3821946fc230743cc'},
};
async function tool(path,expected){
  path=resolve(path);const bytes=await readFile(path),version=spawnSync(path,['--version'],{encoding:'utf8'});
  assert.equal(version.status,0,version.stderr);assert.equal(version.stdout.trim(),'1.0.36');assert.equal(sha256(bytes),expected.sha256);
  return {path,name:expected.name,version:version.stdout.trim(),...digest(bytes)};
}
async function artifact(row){
  const manifestPath=resolve(row.manifest),checked=await verifyFrozenArtifact(manifestPath),stem=manifestPath.slice(0,-'.manifest.json'.length);
  const iface=JSON.parse(checked.outputs.get(stem+'.wire.json')),inspect=JSON.parse(checked.outputs.get(stem+'.inspect.json'));
  const layoutBytes=await readFile(resolve(row.layout)),layout=JSON.parse(layoutBytes),count=layout.method_count;
  assert.equal(layout.format,'tripwire-methods-layout-v1');assert.ok([0,1,10,100].includes(count));
  const expected=Array.from({length:count},(_,i)=>`method${String(i+1).padStart(3,'0')}`);
  assert.deepEqual(Object.keys(inspect.raw_methods).filter(name=>!name.startsWith('<cdk-rsx')).sort(),expected);
  assert.deepEqual(iface.methods.filter(method=>method.name!=='set_dispatch_paused'),[]);
  const logical=layout.methods.map(record=>({method:record.method,builder:record.builder,
    request:JSON.parse(record.request.descriptor).fields.map(({name,kind,bound})=>({name,kind,bound})),
    response:JSON.parse(record.response.descriptor).fields.map(({name,kind,bound})=>({name,kind,bound}))}));
  assert.equal(new Set(logical.map(record=>JSON.stringify(record.request.map(({kind,bound})=>({kind,bound}))))).size,count);
  const sdkSources=checked.manifest.sources.filter(record=>record.path.includes('/cdk-rsx/'))
    .map(record=>({path:record.path.split('/cdk-rsx/')[1],bytes:record.bytes,sha256:record.sha256})).sort((a,b)=>a.path.localeCompare(b.path));
  assert.ok(sdkSources.length);
  const generators=checked.manifest.sources.filter(record=>record.path.endsWith('/benches/protocols/tripwire-methods/build.rs'));
  assert.equal(generators.length,1,'canonical receipt must bind the checked-in API generator');
  return {row,stem,checked,iface,layout,count,wasm:checked.outputs.get(stem+'.wasm'),raw:checked.outputs.get(stem+'.raw.wasm'),
    receipt:{label:row.label,manifestPath,manifest:digest(await readFile(manifestPath)),layoutPath:resolve(row.layout),layout:digest(layoutBytes),
      factoryCommit:checked.manifest.commit,sdkCommit:row.sdkCommit,features:checked.manifest.features,methodCount:count,
      generator:generators[0],logicalContractSha256:sha256(Buffer.from(JSON.stringify(logical))),sdkSourceSetSha256:sha256(Buffer.from(JSON.stringify(sdkSources))),
      filesChecked:checked.filesChecked,sourceFiles:checked.sourceFiles,sourceProof:'Exact canonical outputs and complete archived source receipts verified; no live-source or relocated-source claim.'}};
}
function officialSections(text){
  const sections=[...text.matchAll(/^\s*(\w+) start=0x([0-9a-f]+) end=0x([0-9a-f]+) \(size=0x([0-9a-f]+)\)(?: count: (\d+)| "([^"]+)")?\s*$/gm)]
    .map(match=>({section:match[1],start:Number.parseInt(match[2],16),end:Number.parseInt(match[3],16),payloadBytes:Number.parseInt(match[4],16),
      ...(match[5]?{count:Number(match[5])}:{}),...(match[6]?{name:match[6]}:{})}));
  assert.ok(sections.length);for(const section of sections)assert.equal(section.end-section.start,section.payloadBytes);
  const code=sections.filter(section=>section.section==='Code');assert.equal(code.length,1);
  return {sections,codeSectionPayloadBytes:code[0].payloadBytes,functionBodies:code[0].count,
    customSectionPayloadBytes:sections.filter(section=>section.section==='Custom').reduce((sum,row)=>sum+row.payloadBytes,0),
    customSections:sections.filter(section=>section.section==='Custom')};
}
async function sizeOne(selected,objdump,wat,output){
  const result={...selected.receipt};
  for(const [variant,suffix,bytes] of [['raw','.raw.wasm',selected.raw],['prepared','.wasm',selected.wasm]]){
    const inspected=spawnSync(objdump.path,['-h',selected.stem+suffix],{encoding:'utf8',maxBuffer:16*1024*1024});
    assert.equal(inspected.status,0,inspected.stderr);const text=inspected.stdout+inspected.stderr,sections=officialSections(text);
    const receiptPath=join(output,`${selected.row.label}-${variant}.sections.txt`);await writeFile(receiptPath,text,{flag:'wx'});
    result[variant]={...digest(bytes),gzipLevel9Bytes:gzipSync(bytes,{level:9}).length,...sections,
      sectionFramingAndMagicBytes:bytes.length-sections.sections.reduce((sum,section)=>sum+section.payloadBytes,0),
      inspection:{path:receiptPath,...digest(Buffer.from(text))}};
    if(selected.count===100){
      const converted=spawnSync(wat.path,['--enable-all',selected.stem+suffix],{maxBuffer:128*1024*1024});assert.equal(converted.status,0,String(converted.stderr));
      const compressed=gzipSync(converted.stdout,{level:9}),path=join(output,`${selected.row.label}-${variant}.wat.gz`);
      await writeFile(path,compressed,{flag:'wx'});result[variant].wat={path,...digest(compressed),uncompressed:digest(converted.stdout)};
    }
  }
  return result;
}
async function hostSources(){
  const names=['run.mjs','oracles.mjs','../tripwire-codec.mjs','../../nyxus-graph/artifacts.mjs','../../minima-graph/measurement.mjs',
    '../../minima/measurement.mjs','../../minima/pic-http.mjs','../../minima-writes/executions.mjs','../../../tests/pocketic/binary.mjs',
    '../../../tests/pocketic/verify-build.mjs','../../../tests/pocketic/wire-client.mjs','../../../tests/pocketic/wire-runtime.mjs',
    '../../../tests/pocketic/.generated/wire-runtime.mjs','../../../tests/pocketic/.generated/wire-codec.mjs'];
  return Object.fromEntries(await Promise.all(names.map(async name=>{const path=resolve(HERE,name);return[name,{path,...digest(await readFile(path))}];})));
}
async function sizes(args){
  const output=resolve(args.out);await mkdir(output);
  const inputs=JSON.parse(await readFile(resolve(args.inputs),'utf8'));assert.ok(Array.isArray(inputs)&&inputs.length);
  const objdump=await tool(args['wasm-objdump'],TOOLS.objdump),wat=await tool(args.wasm2wat,TOOLS.wat),before=await hostSources(),rows=[];
  await save(join(output,'sources.json'),before);
  for(const row of inputs)rows.push(await sizeOne(await artifact(row),objdump,wat,output));
  for(const count of [1,10,100]){
    const selected=rows.filter(row=>row.methodCount===count);
    if(selected.length>1)assert.equal(new Set(selected.map(row=>row.logicalContractSha256)).size,1,'logical APIs differ between SDK controls');
  }
  for(const sdkCommit of new Set(rows.map(row=>row.sdkCommit))){
    const cohort=rows.filter(row=>row.sdkCommit===sdkCommit);
    assert.equal(new Set(cohort.map(row=>row.sdkSourceSetSha256)).size,1,'SDK source cohort differs between API populations');
    const empty=cohort.find(row=>row.methodCount===0);
    for(const row of cohort)if(empty)row.growthFromEmpty={
      rawBytes:row.raw.bytes-empty.raw.bytes,preparedBytes:row.prepared.bytes-empty.prepared.bytes,
      preparedCodeBytes:row.prepared.codeSectionPayloadBytes-empty.prepared.codeSectionPayloadBytes,
      preparedCustomPayloadBytes:row.prepared.customSectionPayloadBytes-empty.prepared.customSectionPayloadBytes,
    };
  }
  assert.deepEqual(await hostSources(),before);
  const result={status:'PASS',rows,tools:{objdump,wasm2wat:wat},scope:'Uncompressed raw/prepared complete images and official WABT Code/custom section payloads. The zero-method image measures the same empty typed Store root. Gzip level9 bytes describe transport compression only. Different SDK wire formats are size controls, with no compatibility decoder.'};
  await save(join(output,'sizes.json'),result);console.log(JSON.stringify(rows.map(row=>({label:row.label,methods:row.methodCount,raw:row.raw.bytes,prepared:row.prepared.bytes,code:row.prepared.codeSectionPayloadBytes,functions:row.prepared.functionBodies,custom:row.prepared.customSectionPayloadBytes})),null,2));
}
async function smoke(args){
  const output=resolve(args.out);await mkdir(output);const selected=await artifact({label:args.label??'compact',manifest:args.manifest,layout:args.layout,sdkCommit:args['sdk-commit']});
  assert.equal(selected.count,100);const layout=contracts(selected.layout),before=await hostSources(),checks=[],rows=[],rejections=[];let session;
  await save(join(output,'sources.json'),before);
  try{
    process.env.CDK_RSX_BENCH_TMPDIR??='/dev/shm/twm100';session=await createSession({outputDir:output,binaryPath:args['pocket-ic']});
    const canisterId=await session.pic.createCanister({cycles:100_000_000_000_000_000n});
    await session.pic.installCode({canisterId,wasm:gzipSync(selected.wasm),arg:encodeWireInit(selected.iface,[])});
    // One excluded startup call. Each API is then checked once, before matched
    // representative repeated whole-update captures.
    const first=layout.get('method001'),warm=input(first,0);
    validate(first,warm,new Uint8Array(await session.pic.updateCall({canisterId,method:first.method,arg:encodeTripwire(first.request,warm)})));
    for(const record of layout.values()){
      const {value,encoded}=assertRoundtrip(record,0),raw=new Uint8Array(await session.pic.updateCall({canisterId,method:record.method,arg:encoded}));
      validate(record,value,raw);checks.push({method:record.method,request:digest(encoded),reply:digest(raw)});
    }
    const reject=async(method,request,pattern)=>assert.rejects(()=>session.pic.updateCall({canisterId,method,arg:request}),error=>{
      const message=String(error);rejections.push({method,request:digest(request),message});return pattern.test(message);
    });
    await reject('method001',new Uint8Array(),/Tripwire request rejected/);
    await reject('method001',new Uint8Array(8193),/Tripwire request rejected/);
    const mixed=layout.get('method010'),invalidBool=encodeTripwire(mixed.request,input(mixed,0));
    invalidBool[mixed.request.fields.find(field=>field.kind==='bool').offset]=2;
    await reject(mixed.method,invalidBool,/boolean/);
    const last=layout.get('method100'),invalidBoundary=encodeTripwire(last.request,input(last,0));
    const boundary=last.request.fields.find(field=>field.kind==='bytes'&&field.boundary_offset!==null).boundary_offset;
    new DataView(invalidBoundary.buffer).setUint32(boundary,0xffff_ffff,true);
    await reject(last.method,invalidBoundary,/selected bytes/);
    for(const ordinal of REPRESENTATIVE)for(let repetition=0;repetition<8;repetition++){
      const method=`method${String(ordinal).padStart(3,'0')}`,record=layout.get(method),value=input(record,repetition+1),request=encodeTripwire(record.request,value);let reply;
      const captured=await traceCall(session,{canisterId,label:`${method}-r${repetition}`,expectedCalls:1,invoke:async()=>{reply=new Uint8Array(await session.pic.updateCall({canisterId,method,arg:request}));}});
      validate(record,value,reply);const measured=logicalExecutions(captured,{method,calls:1,moduleHash:sha256(selected.wasm)}),call=measured.perCall[0];
      assert.equal(call.committedHeapPageFees,80000n*(call.accessedHeapRegions+call.dirtyHeapRegions));
      rows.push({method,repetition,request:digest(request),reply:digest(reply),...call,cycleDebit:captured.metadata.cycleDebit,
        tracePath:captured.tracePath,traceReceiptPath:join(dirname(captured.tracePath),'receipt.json'),attemptAccounting:measured.attemptAccounting});
      console.log(`${method} r${repetition}: ${call.instructions} instructions, ${call.heapPageFees} page instructions`);
    }
    assert.deepEqual(await hostSources(),before);
    const result={status:'PASS',artifact:selected.receipt,serverSha256:PINNED_POCKET_IC_SHA256,excludedWarmup:1,roundtripChecks:checks,rejections,measuredUpdates:rows.length,rows,
      scope:'All100 compact request/reply contracts checked on actual wasm64 IC. Representative methods have eight matched variable-input complete replicated update captures, including SDK entry, all-field checksum, generated reply builder, cleanup and every discarded attempt. No body-only timers or performance extrapolation to applications.'};
    await save(join(output,'smoke.json'),result);
  }catch(error){await save(join(output,'failure.json'),{error:String(error),stack:error.stack,checks,rejections,rows});throw error;}
  finally{if(session)await session.shutdown();}
}
export async function main(argv=process.argv.slice(2)){
  const command=argv.shift(),args={};assert.ok(['sizes','smoke'].includes(command));
  for(let i=0;i<argv.length;i++){const key=argv[i].replace(/^--/,'');assert.ok(['out','inputs','wasm-objdump','wasm2wat','manifest','layout','pocket-ic','label','sdk-commit'].includes(key));assert.ok(argv[i+1]);args[key]=argv[++i];}
  assert.ok(args.out);if(command==='sizes'){for(const key of ['inputs','wasm-objdump','wasm2wat'])assert.ok(args[key]);await sizes(args);}
  else{for(const key of ['manifest','layout','pocket-ic','sdk-commit'])assert.ok(args[key]);await smoke(args);}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await main();
