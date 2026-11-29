#!/usr/bin/env node
import assert from 'node:assert/strict';
import {appendFile, mkdir, readFile, readdir, stat, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {verifyFrozenArtifact} from '../../nyxus-graph/artifacts.mjs';
import {createSession, traceCall, Principal, PINNED_POCKET_IC_SHA256} from '../../minima-graph/measurement.mjs';
import {logicalExecutions} from '../../minima-writes/executions.mjs';
import {tripwireContract, decodeTripwire} from '../tripwire-codec.mjs';
import {COUNTS, KINDS, PROFILES, REPETITIONS, digest, checkReply, evaluate, statistics} from './oracles.mjs';

const HERE=dirname(fileURLToPath(import.meta.url)), CODECS=['wire','tripwire'];
const json=(_,value)=>typeof value==='bigint'?value.toString():value;
const save=(path,value)=>writeFile(path,JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const bytes=value=>Uint8Array.from(Buffer.from(value,'hex'));

async function loadArtifact(path, codec) {
  path=resolve(path);
  if((await stat(path)).isDirectory()) {const names=(await readdir(path)).filter(n=>n.endsWith('.manifest.json')); assert.equal(names.length,1); path=join(path,names[0]);}
  else if(path.endsWith('.wasm')) path=path.slice(0,-5)+'.manifest.json';
  const checked=await verifyFrozenArtifact(path), stem=path.slice(0,-'.manifest.json'.length);
  const get=suffix=>{const value=checked.outputs.get(stem+suffix); assert.ok(value,`Missing ${suffix}`); return value;};
  const iface=JSON.parse(get('.wire.json')), inspect=JSON.parse(get('.inspect.json'));
  const raw=Object.keys(inspect.raw_methods).filter(n=>!n.startsWith('<cdk-rsx internal>')).sort();
  const applicationMethods=iface.methods.filter(method=>method.name!=='set_dispatch_paused');
  assert.deepEqual(applicationMethods.map(v=>v.name).sort(),codec==='wire'?['order_fixed','order_variable','snapshot']:['snapshot']);
  assert.deepEqual(raw,codec==='tripwire'?['order_fixed','order_variable']:[]);
  assert.deepEqual([...checked.manifest.features].sort(),['default',codec].sort());
  const runtime=await import(pathToFileURL(stem+'.wire.runtime.mjs').href);
  const methods=new Map(iface.methods.map(method=>[method.name,runtime.createMethodCodec(method,iface.types)]));
  const constructor=Object.hasOwn(iface,'constructor')&&iface.constructor;
  const init=!constructor||constructor.request.k==='unit'?new Uint8Array():runtime.createPayloadCodec({schema:constructor.request,
    bytes:constructor.requestBytes,nodes:constructor.requestNodes,depth:constructor.requestDepth},iface.types).encode([null]);
  const snapshotArgs=iface.methods.find(method=>method.name==='snapshot').request.k==='unit'?null:[];
  const wasm=get('.wasm');
  return {wasm, methods, init, snapshotArgs, moduleHash:digest(wasm).sha256,
    receipt:{codec,manifestPath:path,manifest:digest(await readFile(path)),preparedWasm:digest(wasm),
      commit:checked.manifest.commit,features:checked.manifest.features,sourceFiles:checked.sourceFiles,filesChecked:checked.filesChecked}};
}

async function sources() {
  const names=['run.mjs','oracles.mjs','oracles.test.mjs','README.md','../tripwire-codec.mjs',
    '../../nyxus-graph/artifacts.mjs','../../minima-graph/measurement.mjs','../../minima/measurement.mjs',
    '../../minima/pic-http.mjs','../../minima-writes/executions.mjs','../../../tests/pocketic/binary.mjs',
    '../../../tests/pocketic/package.json','../../../tests/pocketic/package-lock.json'];
  return Object.fromEntries(await Promise.all(names.map(async name=>[name,digest(await readFile(resolve(HERE,name)))])));
}
function cohorts(rows) {
  return KINDS.flatMap(kind=>PROFILES.flatMap(profile=>COUNTS.flatMap(count=>CODECS.map(codec=>{
    const selected=rows.filter(r=>r.kind===kind&&r.profile===profile&&r.count===count&&r.codec===codec);
    assert.equal(selected.length,REPETITIONS);
    return {kind,profile,count,codec,...Object.fromEntries(['instructions','bodyInstructions','heapPageFees','accessedHeapRegions','dirtyHeapRegions','requestBytes','replyBytes']
      .map(field=>[field,statistics(selected.map(r=>r[field]))]))};
  }))));
}

export async function main(argv=process.argv.slice(2)) {
  const args={};
  for(let i=0;i<argv.length;i++) {const key=argv[i].replace(/^--/,''); assert.ok(['wire','tripwire','packets','out','pocket-ic'].includes(key)); args[key]=argv[++i];}
  for(const key of ['wire','tripwire','packets','out']) assert.ok(args[key],`Missing --${key}`);
  const output=resolve(args.out); await mkdir(output);
  const rows=[],qualification=[],warmup=[],order=[]; let session;
  try {
    const source=await sources(); await save(join(output,'sources.json'),source);
    const packetBytes=await readFile(resolve(args.packets)), fixtures=JSON.parse(packetBytes);
    assert.equal(fixtures.format,'tripwire-nested-lists-fixtures-v1');
    await save(join(output,'packets.receipt.json'),{path:resolve(args.packets),...digest(packetBytes)});
    const response=tripwireContract(fixtures.response);
    const loaded=Object.fromEntries(await Promise.all(CODECS.map(async codec=>[codec,await loadArtifact(args[codec],codec)])));
    await save(join(output,'artifacts.json'),Object.fromEntries(CODECS.map(codec=>[codec,loaded[codec].receipt])));
    const owner=Principal.fromUint8Array(Uint8Array.of(17)), stranger=Principal.fromUint8Array(Uint8Array.of(99));
    process.env.CDK_RSX_BENCH_TMPDIR??='/dev/shm/twtyped';
    session=await createSession({outputDir:output,...(args['pocket-ic']?{binaryPath:args['pocket-ic']}:{})});
    const canisters={}, states=Object.fromEntries(CODECS.map(c=>[c,{revision:0n,units:0n,total:0n,digest:0n}]));
    const decode=(codec,method,raw)=>codec==='wire'?loaded[codec].methods.get(method).decodeResponse(raw):decodeTripwire(response,raw);
    const call=async(codec,test,sender=owner)=>{
      const request=bytes(test[`${codec}_hex`]);
      const raw=new Uint8Array(await session.pic.updateCall({canisterId:canisters[codec],sender,method:test.method,arg:request}));
      return {request,raw,report:decode(codec,test.method,raw)};
    };
    const snapshot=async codec=>{
      const selected=loaded[codec].methods.get('snapshot');
      const raw=await session.pic.queryCall({canisterId:canisters[codec],sender:owner,method:'snapshot',arg:selected.encodeRequest(loaded[codec].snapshotArgs)});
      return {...selected.decodeResponse(new Uint8Array(raw))};
    };
    for(const codec of CODECS) {
      const canisterId=await session.pic.createCanister({sender:owner,controllers:[owner],cycles:100_000_000_000_000_000n});
      canisters[codec]=canisterId;
      await session.pic.installCode({canisterId,sender:owner,wasm:loaded[codec].wasm,arg:loaded[codec].init});
      const test=fixtures.warmup, result=await call(codec,test);
      checkReply(test,result.report,states[codec]);
      warmup.push({codec,request:digest(result.request),reply:digest(result.raw),included:false});
    }
    await save(join(output,'warmup.json'),warmup);
    for(let kindIndex=0;kindIndex<KINDS.length;kindIndex++) for(let profileIndex=0;profileIndex<PROFILES.length;profileIndex++)
      for(let countIndex=0;countIndex<COUNTS.length;countIndex++) for(let repetition=0;repetition<REPETITIONS;repetition++) {
        const kind=KINDS[kindIndex],profile=PROFILES[profileIndex],count=COUNTS[countIndex];
        const selected=fixtures.cases.filter(t=>t.kind===kind&&t.reject===(profile==='reject')&&t.count===count&&t.repetition===repetition);
        assert.equal(selected.length,1); const test=selected[0];
        const codecOrder=(kindIndex+profileIndex+countIndex+repetition)%2===0?CODECS:[...CODECS].reverse();
        order.push({kind,profile,count,repetition,codecs:codecOrder});
        for(const codec of codecOrder) {
          let result;
          const captured=await traceCall(session,{canisterId:canisters[codec],label:`${kind}-${profile}-n${count}-r${repetition}-${codec}`,expectedCalls:1,
            invoke:async()=>{result=await call(codec,test);}});
          const expected=checkReply(test,result.report,states[codec]);
          const measured=logicalExecutions(captured,{method:test.method,calls:1,moduleHash:loaded[codec].moduleHash});
          assert.equal(measured.attemptAccounting.physicalAttempts,1);
          const execution=measured.perCall[0];
          assert.ok(result.report.body_instructions<execution.instructions);
          assert.equal(execution.heapPageFees,80_000n*(execution.accessedHeapRegions+execution.dirtyHeapRegions));
          const row={kind,profile,count,repetition,codec,method:test.method,expected,report:result.report,
            request:digest(result.request),reply:digest(result.raw),requestBytes:result.request.length,replyBytes:result.raw.length,
            instructions:execution.instructions,bodyInstructions:result.report.body_instructions,heapPageFees:execution.heapPageFees,
            accessedHeapRegions:execution.accessedHeapRegions,dirtyHeapRegions:execution.dirtyHeapRegions,
            tracePath:captured.tracePath,rawTrace:{sha256:captured.metadata.rawSha256,bytes:captured.metadata.rawBytes},
            cycleDebit:captured.metadata.cycleDebit,attemptAccounting:measured.attemptAccounting};
          rows.push(row); await appendFile(join(output,'rows.ndjson'),JSON.stringify(row,json)+'\n');
          console.log(`${kind} ${profile} ${count} r${repetition} ${codec}: ${execution.instructions}`);
        }
      }
    // Functional probes follow the measured cohorts, adding no measured warmups.
    for(const codec of CODECS) {
      for(const test of fixtures.cases.filter(t=>t.count===0&&t.repetition===0)) {
        const result=await call(codec,test); checkReply(test,result.report,states[codec]);
        qualification.push({codec,name:test.name,status:'PASS',report:result.report});
      }
      assert.deepEqual(await snapshot(codec),states[codec]);
      const unauthorized=fixtures.cases.find(t=>t.kind==='variable'&&!t.reject&&t.count===128&&t.repetition===0);
      const before=await snapshot(codec), result=await call(codec,unauthorized,stranger);
      assert.equal(result.report.accepted,false); assert.equal(result.report.code,1);
      assert.deepEqual(await snapshot(codec),before);
      qualification.push({codec,name:'actual-caller-authorization',status:'PASS',before,after:await snapshot(codec)});
    }
    for(const test of fixtures.malformed) {
      const before=await snapshot('tripwire'); let observed, raw;
      try {
        raw=await session.pic.updateCall({canisterId:canisters.tripwire,sender:owner,method:test.method,arg:bytes(test.hex)});
      } catch(error) {
        if(test.expected_code!==null) throw error;
        assert.match(String(error),/Tripwire request rejected:/,'Expected generated Tripwire admission refusal');
        observed={trap:String(error)};
      }
      if(raw!==undefined) {
        const report=decodeTripwire(response,new Uint8Array(raw));
        assert.notEqual(test.expected_code,null,`${test.name} should fail outer admission`);
        assert.equal(report.accepted,false); assert.equal(report.code,test.expected_code); observed={report};
      }
      const after=await snapshot('tripwire'); assert.deepEqual(after,before,`${test.name} changed state`);
      qualification.push({codec:'tripwire',name:test.name,status:'PASS',before,after,...observed});
    }
    assert.equal(rows.length,256); assert.deepEqual(await sources(),source);
    assert.deepEqual(digest(await readFile(resolve(args.packets))),digest(packetBytes));
    await save(join(output,'order.json'),order); await save(join(output,'qualification.json'),qualification);
    const result={status:'PASS',serverSha256:PINNED_POCKET_IC_SHA256,recordedPhysicalUpdates:rows.length,
      warmupPhysicalUpdates:warmup.length,cohorts:cohorts(rows),rows,qualification,states,
      scope:'Authenticated synchronous order validation, selected get plus full iteration, exact total/tax/full-field digest, one persisted commit. Whole-call instructions/page fees are primary; body counters exclude endpoint admission/decode/reply/cleanup and include instrumentation. Separate codec images, one excluded warmup each.'};
    await save(join(output,'result.json'),result); return result;
  } catch(error) {
    await save(join(output,'failure.json'),{error:String(error),stack:error.stack,rowsCompleted:rows.length,lastCompleted:rows.at(-1),qualification,warmup});
    throw error;
  } finally {if(session) await session.shutdown();}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url) await main();
