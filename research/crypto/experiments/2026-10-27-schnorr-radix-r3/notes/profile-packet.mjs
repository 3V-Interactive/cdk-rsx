import assert from 'node:assert/strict';
import {readFile,mkdir,writeFile,unlink} from 'node:fs/promises';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {gzipSync} from 'node:zlib';
const {values:o}=parseArgs({options:{root:{type:'string'},artifact:{type:'string'},out:{type:'string'},binary:{type:'string'},request:{type:'string'},method:{type:'string'}}});
const root=resolve(o.root),out=resolve(o.out);await mkdir(out);
const get=path=>import(pathToFileURL(join(root,path)).href);
const {createSession,traceCall}=await get('bench/minima-graph/measurement.mjs');
const {loadArtifact,sha}=await get('crypto/bench/artifacts.mjs');
const {encodeWireArgs,decodeWireResponse}=await get('cdk-rsx/ver1/tools/wire-client.mjs');
const {execution,profile}=await get('crypto/bench/profile.mjs');
const save=(name,value)=>writeFile(join(out,name),JSON.stringify(value,(_,v)=>typeof v==='bigint'?String(v):v,2)+'\n',{flag:'wx'});
const artifact=await loadArtifact(o.artifact),request=await readFile(o.request);
await save('artifact.json',artifact.receipt);await writeFile(join(out,'request.wire'),request,{flag:'wx'});
await save('host-receipt.json',{argv:process.argv,node:process.version,toolSha256:sha(await readFile(new URL(import.meta.url))),requestSha256:sha(request),method:o.method,root,source:'Already independently qualified full request; no input, key or result staging'});
let session;
try {
 session=await createSession({outputDir:out,binaryPath:resolve(o.binary)});
 const id=await session.pic.createCanister({cycles:10000000000000000n});await session.pic.installCode({canisterId:id,wasm:gzipSync(artifact.wasm),arg:artifact.init});
 async function call(label,method,bytes,enabled=false){
  const c=await traceCall(session,{canisterId:id,label,expectedCalls:1,profile:enabled,invoke:async()=>decodeWireResponse(artifact.iface,method,await session.pic.updateCall({canisterId:id,method,arg:bytes}))});
  return {capture:c,row:execution(c,method)};
 }
 const primer=await call('primer','noop',encodeWireArgs(artifact.iface,'noop',[]));assert.equal(primer.capture.value,null);
 const ref=await call('reference',o.method,request),captured=await call('captured',o.method,request,true);
 for(const c of [ref,captured]) {assert.equal(c.row.module_hash,artifact.receipt.wasmSha256);assert.equal(c.capture.value.ok,true);assert.equal(c.capture.value.verified,true);assert.equal(c.capture.value.logical_operations,100);}
 const p=profile(captured.capture);assert.equal(ref.row.instructions,captured.row.instructions);
 await save('profile.json',p);await save('summary.json',{status:'PASS',reference:ref.row.instructions,profiled:captured.row.instructions,observerInstructionDelta:0,requestSha256:sha(request),reply:captured.capture.value,ledger:p.ledger,scope:'Full incoming request, no key/result cache; costs include page fees. Profile totals allocate prepaid blocks, not source lines.'});
 // Wasm name-section indices are the exact canonical module function indices.
 const a=artifact.wasm,names=new Map();function leb(pos){let v=0,s=0,x;do{x=a[pos++];v+=(x&127)*2**s;s+=7;}while(x&128);return [v,pos];}function str(pos){let n;[n,pos]=leb(pos);return [a.subarray(pos,pos+n).toString('utf8'),pos+n];}
 for(let pos=8;pos<a.length;){const kind=a[pos++];let size;[size,pos]=leb(pos);const end=pos+size;if(kind===0){let name,q;[name,q]=str(pos);if(name==='name')while(q<end){const sub=a[q++];let n;[n,q]=leb(q);const stop=q+n;if(sub===1){let count,t;[count,t]=leb(q);for(let i=0;i<count;i++){let index,name;[index,t]=leb(t);[name,t]=str(t);names.set(index,name);}}q=stop;}}pos=end;}
 const costs=new Map();for(const row of [...p.blocks,...p.dynamicCharges])costs.set(row.function_index,(costs.get(row.function_index)??0n)+BigInt(row.instructions));
 const totals=[...costs].map(([functionIndex,instructions])=>({functionIndex,instructions:String(instructions),name:names.get(functionIndex)??null})).sort((a,b)=>Number(BigInt(b.instructions)-BigInt(a.instructions)));
 assert.equal(totals.reduce((s,r)=>s+BigInt(r.instructions),0n),BigInt(p.ledger.static_instructions)+BigInt(p.ledger.dynamic_instructions));
 await save('functions.json',{canonicalWasmSha256:artifact.receipt.wasmSha256,serverBinarySha256:session.receipt.binarySha256,functions:totals,scope:'Static prepaid-block and dynamic charges only; API/page charges remain separate. Function-name attribution, no DWARF/source-line claim.'});
 console.log('PASS',ref.row.instructions,totals.slice(0,6));
}finally{if(session){await session.shutdown();const stopped=JSON.parse(await readFile(join(out,'session/shutdown.json')));if(stopped.exitCode===0){await unlink(join(out,'session/pocket-ic'));await save('session/closed-binary-removal.json',{sha256:session.receipt.binarySha256,reason:'Owned server closed'});}}}
