import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';

const source='/srv/shared/code/newstack/playground/tripwire-compact-20261029/integration';
const evidence='/srv/shared/code/newstack/research/experiments/2026-10-29-tripwire-compact/ic-a';
const artifactRoot=join(source,'rrt/tmp/tripwire-compact-ic-a');
const binary='/srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic';
const serverSha='6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6';
const load=relative=>import(pathToFileURL(join(source,relative)));
const {createSession}=await load('tests/pocketic/session.mjs');
const {createWireActor,encodeWireInit}=await load('tests/pocketic/wire-client.mjs');
const {verifyFrozenArtifact}=await load('bench/nyxus-graph/artifacts.mjs');
const {encodeTripwire,decodeTripwire}=await load('bench/protocols/tripwire-codec.mjs');
const {layoutContracts}=await load('bench/protocols/tripwire-path/codecs.mjs');
const pathOracle=await load('bench/protocols/tripwire-path/oracles.mjs');
const {parseLayout,encodeUpload,decodeAck,pattern}=await load('bench/protocols/tripwire-storage/codec.mjs');
const twentyCodec=await load('bench/protocols/tripwire-20/codecs.mjs');
const twentyOracle=await load('bench/protocols/tripwire-20/oracles.mjs');
const sha=raw=>createHash('sha256').update(raw).digest('hex');
const digest=raw=>({bytes:raw.length,sha256:sha(raw)});
const json=(_,value)=>typeof value==='bigint'?value.toString():value;
const save=(name,value)=>writeFile(join(evidence,name),JSON.stringify(value,json,2)+'\n',{flag:'wx'});
const checks=[],requests=[],rejections=[],artifacts=[];
const record=(name,detail={})=>{checks.push({name,...detail});console.log(name);};
assert.equal(sha(await readFile(binary)),serverSha);
assert.ok(!process.env.RRT_PIC_SERVER_URL,'Run with a private owned server');
assert.equal(process.env.RRT_PIC_STATE_DIR,'/dev/shm/twca-smoke');
let session;
async function image(family){
  const stem=join(artifactRoot,family,'tripwire_'+family);
  const verified=await verifyFrozenArtifact(stem+'.manifest.json');
  assert.equal(verified.manifest.commit,'98534b453104890c534132b38c8785d20baa0eb0');
  assert.deepEqual(verified.manifest.features,['default','tripwire']);
  const wasm=verified.outputs.get(stem+'.wasm'),iface=JSON.parse(verified.outputs.get(stem+'.wire.json'));
  const layoutBytes=await readFile(join(evidence,family+'-layout.json'));
  artifacts.push({family,manifestPath:stem+'.manifest.json',manifest:digest(await readFile(stem+'.manifest.json')),wasm:digest(wasm),layout:digest(layoutBytes),filesChecked:verified.filesChecked,sourceFiles:verified.sourceFiles,sourceCommit:verified.manifest.commit});
  const canisterId=await session.pic.createCanister({cycles:100_000_000_000_000_000n});
  const init=encodeWireInit(iface,[]);
  await session.pic.installCode({canisterId,wasm:gzipSync(wasm),arg:init});
  return {canisterId,wasm,iface,init,layout:JSON.parse(layoutBytes),runtime:await import(pathToFileURL(stem+'.wire.runtime.mjs'))};
}
async function update(image,method,arg){
  const raw=new Uint8Array(await session.pic.updateCall({canisterId:image.canisterId,method,arg}));
  requests.push({method,request:digest(arg),reply:digest(raw)});
  return raw;
}
async function rejected(image,method,arg,pattern){
  await assert.rejects(()=>session.pic.updateCall({canisterId:image.canisterId,method,arg}),error=>{
    const message=String(error);rejections.push({method,request:digest(arg),message});
    return !pattern||pattern.test(message);
  });
}
try{
  session=await createSession({binary,subnets:1});
  const path=await image('path'),layout=layoutContracts(path.layout);
  for(const [method,length,user] of [['compute',0,42n],['compute',32,42n],['compute',1048576,42n],['prefix16',1048576,42n],['reject',1048576,0n]]){
    const input={user_id:user,nonce:0xffff_ffff_ffff_ffffn,body:pattern(length,17)},raw=await update(path,method,encodeTripwire(layout.request,input));
    const selected=method==='reject'?new Uint8Array():method==='prefix16'?input.body.subarray(0,16):input.body;
    assert.deepEqual(decodeTripwire(layout.response,raw),pathOracle.sample(input.nonce,selected,method!=='reject'));
    record(`path ${method} ${length} returns every expected field`);
  }
  const empty=encodeTripwire(layout.request,{user_id:0n,nonce:73n,body:new Uint8Array()});
  const tooMuchBody=new Uint8Array(empty.length+1048577);tooMuchBody.set(empty);
  assert.deepEqual(decodeTripwire(layout.response,await update(path,'reject',tooMuchBody)),pathOracle.sample(73n,new Uint8Array(),false));
  record('path early business rejection leaves an over-bound body unselected');
  await rejected(path,'compute',tooMuchBody,/selected body descriptor|Limit/);
  await rejected(path,'compute',empty.subarray(0,layout.request.fixed_len-1),/Tripwire request rejected/);
  await rejected(path,'reject',new Uint8Array(2*1024*1024+1));
  record('path selected-body bound, fixed-area truncation and oversized-message admission reject');

  const twenty=await image('20'),selected=twentyCodec.codecs(twenty.iface,twenty.layout,twenty.runtime).tripwire;
  for(const method of twentyOracle.METHODS){
    const test=twentyOracle.scenario(method,7),raw=await update(twenty,method,selected.encode(method,test.input));
    twentyOracle.validateResponse(test,selected.decode(method,raw));
    if(method==='case15')assert.deepEqual(raw,test.expected.data);
    if(method==='case04')assert.deepEqual(raw,new TextEncoder().encode(test.expected));
    record(`twenty ${method} full logical roundtrip`);
  }
  const contracts=twentyCodec.tripwireContracts(twenty.layout),triple=contracts.get('case10').request;
  const malformed=encodeTripwire(triple,twentyOracle.scenario('case10',7).input);
  const boundary=triple.fields.find(field=>field.name==='middle').boundary_offset;
  new DataView(malformed.buffer).setUint32(boundary,0xffff_ffff,true);
  await rejected(twenty,'case10',malformed,/middle field|Bounds/);
  record('twenty selected middle boundary outside exact source rejects');

  const storage=await image('storage'),upload=parseLayout(storage.layout);
  const actor=createWireActor({pic:session.pic,canisterId:storage.canisterId,interface:storage.iface});
  const retained=new Map();
  async function verify(engine,expected,id=7n){
    const result=new Uint8Array(expected.length);
    if(!expected.length){const out=await actor['read_'+engine]({request_id:id,start:0,len:0});assert.equal(out.found,true);assert.equal(out.total,0n);assert.equal(out.data.length,0);}
    for(let at=0;at<expected.length;at+=65536){
      const len=Math.min(65536,expected.length-at),out=await actor['read_'+engine]({request_id:id,start:at,len});
      assert.equal(out.found,true);assert.equal(out.total,BigInt(expected.length));assert.equal(out.data.length,len);result.set(out.data,at);
    }
    assert.deepEqual(result,expected);
    return digest(result);
  }
  for(const engine of ['nyxus','hylix']){
    for(const [size,seed] of [[1048576,41],[4097,93]]){
      const body=pattern(size,seed),input={request_id:7n,user_id:42n,body};
      assert.deepEqual(decodeAck(upload,await update(storage,'upload_'+engine,encodeUpload(upload,input))),{accepted:true,request_id:7n,len:BigInt(size)});
      const exact=await verify(engine,body);retained.set(engine,body);
      record(`storage ${engine} ${size} insert/replacement has exact complete readback`,{stored:exact});
    }
    const header=encodeUpload(upload,{request_id:7n,user_id:0n,body:new Uint8Array()}),oversized=new Uint8Array(header.length+1048577);oversized.set(header);
    assert.deepEqual(decodeAck(upload,await update(storage,'upload_'+engine,oversized)),{accepted:false,request_id:7n,len:0n});
    await verify(engine,retained.get(engine));
    record(`storage ${engine} early rejection skips over-bound body and preserves prior owner`);
    new DataView(oversized.buffer).setBigUint64(upload.request.fields.find(field=>field.name==='user_id').offset,42n,true);
    await rejected(storage,'upload_'+engine,oversized,/bounded upload body|Limit/);
    await rejected(storage,'upload_'+engine,header.subarray(0,upload.request.fixed_len-1),/Tripwire request rejected/);
    await verify(engine,retained.get(engine));
    record(`storage ${engine} selected bound and truncation leave prior owner unchanged`);
    const zero={request_id:8n,user_id:42n,body:new Uint8Array()};
    assert.deepEqual(decodeAck(upload,await update(storage,'upload_'+engine,encodeUpload(upload,zero))),{accepted:true,request_id:8n,len:0n});
    await verify(engine,zero.body,8n);assert.equal(await actor['delete_'+engine](8n),true);
    record(`storage ${engine} empty payload is stored and retired`);
  }
  await session.pic.upgradeCanister({canisterId:storage.canisterId,wasm:gzipSync(storage.wasm),arg:storage.init,upgradeModeOptions:{skip_pre_upgrade:[],wasm_memory_persistence:[{keep:null}]}});
  for(const engine of ['nyxus','hylix']){
    await verify(engine,retained.get(engine));
    record(`storage ${engine} same-artifact KEEP preserves every stored byte`);
    await rejected(storage,'upload_'+engine+'_trap',encodeUpload(upload,{request_id:7n,user_id:42n,body:pattern(65537,223)}),/intentional storage rollback/);
    await verify(engine,retained.get(engine));
    record(`storage ${engine} real post-Store-frame trap rolls back replacement`);
  }
  await save('fixture-smoke-result.json',{status:'PASS',checks,requests,rejections,artifacts,server:{path:binary,sha256:serverSha},ownedInstance:session.pic.client.instancePath,runner:digest(await readFile(import.meta.filename)),scope:'Actual Tripwire-only wasm64 smoke: logical roundtrips, lazy early rejection, selected-range/admission failures, exact Nyxus/Hylix storage readback, same-artifact KEEP and real trap rollback. No performance comparison or IC copy syscall counter; direct/no-copy properties are source and native-spy qualified separately.'});
}catch(error){
  await save('fixture-smoke-failure.json',{error:String(error),stack:error.stack,checks,requests,rejections,artifacts});throw error;
}finally{if(session)await session.shutdown();}
