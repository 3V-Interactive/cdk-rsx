import assert from 'node:assert/strict';
import {mkdir,readFile,writeFile,unlink} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {parseArgs} from 'node:util';
import {gzipSync} from 'node:zlib';
const {values:o}=parseArgs({options:{root:{type:'string'},artifact:{type:'string'},out:{type:'string'},binary:{type:'string'},plan:{type:'string'}}});
const root=resolve(o.root),out=resolve(o.out);await mkdir(out);
const get=path=>import(pathToFileURL(join(root,path)).href);
const {createSession,traceCall}=await get('bench/minima-graph/measurement.mjs');
const {loadArtifact,sha}=await get('crypto/bench/artifacts.mjs');
const {encodeWireArgs,decodeWireResponse}=await get('cdk-rsx/ver1/tools/wire-client.mjs');
const {execution}=await get('crypto/bench/profile.mjs');
const save=(path,value)=>writeFile(join(out,path),JSON.stringify(value,(_,v)=>typeof v==='bigint'?String(v):v,2)+'\n',{flag:'wx'});
const artifact=await loadArtifact(o.artifact),plan=JSON.parse(await readFile(o.plan));
await save('artifact.json',artifact.receipt);
await save('host-receipt.json',{argv:process.argv,node:process.version,toolSha256:sha(await readFile(new URL(import.meta.url))),planSha256:sha(await readFile(o.plan)),scope:'Archived independently qualified complete packed requests; fresh canister per row, excluded noop, no prior queries or key/result staging. Whole-call costs include pages. Screening does not replace final query/proof/error qualification.'});
let session;const rows=[];
try{
 session=await createSession({outputDir:out,binaryPath:resolve(o.binary)});
 for(const item of plan){
  const id=await session.pic.createCanister({cycles:10000000000000000n});
  await session.pic.installCode({canisterId:id,wasm:gzipSync(artifact.wasm),arg:artifact.init});
  const request=await readFile(item.request);
  await writeFile(join(out,item.id+'.request.wire'),request,{flag:'wx'});
  async function call(label,method,bytes){
   let response;
   const capture=await traceCall(session,{canisterId:id,label,expectedCalls:1,invoke:async()=>{
    response=await session.pic.updateCall({canisterId:id,method,arg:bytes});
    return decodeWireResponse(artifact.iface,method,response);
   }});
   return {capture,row:execution(capture,method),response};
  }
  const primer=await call(item.id+'-primer','noop',encodeWireArgs(artifact.iface,'noop',[]));
  assert.equal(primer.capture.value,null);
  const measured=await call(item.id+'-verify',item.method,request),reply=measured.capture.value;
  assert.equal(measured.row.module_hash,artifact.receipt.wasmSha256);
  assert.equal(reply.ok,true);assert.equal(reply.verified,true);assert.equal(reply.logical_operations,100);assert.equal(reply.certificate_attempts,1);
  await writeFile(join(out,item.id+'.response.wire'),measured.response,{flag:'wx'});
  rows.push({...item,requestSha256:sha(request),responseSha256:sha(measured.response),canisterId:id.toText(),instructions:measured.row.instructions,pages:measured.row.page_access_instructions,deltaFromR3:Number(measured.row.instructions)-item.expected,reply,tracePath:measured.capture.tracePath,priorQueries:0});
  console.log(item.id,measured.row.instructions,Number(measured.row.instructions)-item.expected);
 }
 await save('summary.json',{status:'PASS',rows,scope:'13 fresh-canister valid-update screens; one complete100-signature request per canister; all requests originally independently qualified. Final correctness/error/query runs remain separately required.'});
}catch(error){await save('failure.json',{error:String(error.stack??error),rows});throw error;}
finally{if(session){await session.shutdown();const stopped=JSON.parse(await readFile(join(out,'session/shutdown.json')));if(stopped.exitCode===0){await unlink(join(out,'session/pocket-ic'));await save('session/closed-binary-removal.json',{sha256:session.receipt.binarySha256,reason:'Owned server closed'});}}}
