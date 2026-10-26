// Scoped measurement: 100 different signatures, one record per physical update.
import assert from 'node:assert/strict';
import {appendFile,mkdir,readFile,unlink,writeFile} from 'node:fs/promises';
import {resolve,join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {parseArgs} from 'node:util';
import {gzipSync} from 'node:zlib';
import {createSession,traceCall,inspectCanister} from '../../bench/minima-graph/measurement.mjs';
import {encodeWireArgs,decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {loadArtifact,sha} from './artifacts.mjs';
import {execution} from './profile.mjs';
import {records,validateCorpus,validateReply} from './schnorr-wire-vectors.mjs';
const {values:opt}=parseArgs({strict:true,options:{artifact:{type:'string'},out:{type:'string'},corpus:{type:'string'},'pocket-ic':{type:'string'}}});
assert.ok(opt.artifact&&opt.out&&opt.corpus&&opt['pocket-ic']);
const output=resolve(opt.out),here=dirname(fileURLToPath(import.meta.url)),json=(_,v)=>typeof v==='bigint'?v.toString():v;
const save=(name,value)=>writeFile(join(output,name),JSON.stringify(value,json,2)+'\n',{flag:'wx'});
await mkdir(dirname(output),{recursive:true});await mkdir(output);
const rows=[];let session;
try{
 const corpusBytes=await readFile(resolve(opt.corpus));assert.equal(sha(corpusBytes),'7ea88074ad0d67ec08049d27323a629f208d46a8b4514637eb2d15b1bafe2e42');
 const corpus=JSON.parse(corpusBytes);validateCorpus(corpus,100,['many-keys-distinct']);
 const pop=corpus.populations.find(x=>x.id==='many-keys-distinct');assert.ok(pop&&pop.records.length>=100);
 await writeFile(join(output,'generated-corpus.json'),corpusBytes,{flag:'wx'});
 const sourceNames=[fileURLToPath(import.meta.url),'./schnorr-wire-vectors.mjs','./artifacts.mjs','./profile.mjs','../../bench/minima-graph/measurement.mjs','../../bench/minima/measurement.mjs','../../cdk-rsx/ver1/tools/wire-client.mjs'];
 const sources={};for(const name of sourceNames){const path=resolve(here,name),bytes=await readFile(path);sources[name]={path,bytes:bytes.length,sha256:sha(bytes)};}
 await save('host-receipt.json',{argv:process.argv.slice(2),node:process.version,sources,corpusSha256:sha(corpusBytes),scope:'100 distinct archived records, one fresh incoming record per physical update, backend0 individual with checked P+R hints. One traced noop preliminary update, excluded from sample statistics, performs no signature/key preparation. No aggregation, cryptographic warmup, profile calls or repetitions.'});
 const artifact=await loadArtifact(opt.artifact);await save('artifact.json',artifact.receipt);
 session=await createSession({outputDir:output,binaryPath:resolve(opt['pocket-ic'])});
 const id=await session.pic.createCanister({cycles:10_000_000_000_000_000n}),transport=gzipSync(artifact.wasm);
 await session.pic.installCode({canisterId:id,wasm:transport,arg:artifact.init});
 const installed=await inspectCanister(session,id,{label:'installed'});assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'),sha(transport));
 await save('installation.json',{canonicalWasmSha256:artifact.receipt.wasmSha256,transportSha256:sha(transport)});
 const primerRequest=encodeWireArgs(artifact.iface,'noop',[]);let primerResponse;
 const primerCapture=await traceCall(session,{canisterId:id,label:'unmeasured-primer-noop',expectedCalls:1,invoke:async()=>{primerResponse=await session.pic.updateCall({canisterId:id,method:'noop',arg:primerRequest});return decodeWireResponse(artifact.iface,'noop',primerResponse);}});
 assert.equal(primerCapture.value,null);const primerTurn=execution(primerCapture,'noop');assert.equal(primerTurn.module_hash,artifact.receipt.wasmSha256);
 await save('primer.json',{method:'noop',measured:false,excludedFromSampleStatistics:true,noSignatureOrKeyPreparation:true,reply:primerCapture.value,requestBytes:primerRequest.length,requestSha256:sha(primerRequest),requestBase64:Buffer.from(primerRequest).toString('base64'),responseBytes:primerResponse.length,responseSha256:sha(primerResponse),responseBase64:Buffer.from(primerResponse).toString('base64'),instructions:primerTurn.instructions,heapPageInstructions:primerTurn.page_access_instructions,executionAccounting:primerTurn.executionAccounting,attempt:primerTurn.attempt,disposition:primerTurn.disposition,tracePath:primerCapture.tracePath});
 await writeFile(join(output,'rows.jsonl'),'',{flag:'wx'});
 const seenPublicKeys=new Set();
 for(let index=0;index<100;index++){
  const input=records({...pop,records:[pop.records[index]]},1,'public-and-nonce-y','valid'),request=encodeWireArgs(artifact.iface,'fresh_verify_schnorr',[input,0,false]);let response;
  const publicKey=Buffer.from(input[0].public_x).toString('hex');assert.equal(seenPublicKeys.has(publicKey),false);seenPublicKeys.add(publicKey);
  const capture=await traceCall(session,{canisterId:id,label:`single-${String(index).padStart(3,'0')}`,expectedCalls:1,invoke:async()=>{response=await session.pic.updateCall({canisterId:id,method:'fresh_verify_schnorr',arg:request});return decodeWireResponse(artifact.iface,'fresh_verify_schnorr',response);}});
  const turn=execution(capture,'fresh_verify_schnorr');assert.equal(turn.module_hash,artifact.receipt.wasmSha256);validateReply(capture.value,1,'valid',0,'public-and-nonce-y');
  assert.equal(capture.value.aggregate_attempts,0);assert.equal(capture.value.individual_checks,1);assert.equal(capture.value.prior_call_preparation,false);assert.equal(capture.value.fallback_used,false);
  const row={index,logicalOperations:1,backend:0,hints:'public-and-nonce-y',requestBytes:request.length,requestSha256:sha(request),requestBase64:Buffer.from(request).toString('base64'),responseBytes:response.length,responseSha256:sha(response),responseBase64:Buffer.from(response).toString('base64'),reply:capture.value,instructions:turn.instructions,bodyInstructions:capture.value.body_instructions,heapPageInstructions:turn.page_access_instructions,executionAccounting:turn.executionAccounting,attempt:turn.attempt,disposition:turn.disposition,tracePath:capture.tracePath};
  rows.push(row);await appendFile(join(output,'rows.jsonl'),JSON.stringify(row,json)+'\n');
 }
 assert.equal(seenPublicKeys.size,100);
 const stats=field=>{const a=rows.map(r=>BigInt(r[field])),sum=a.reduce((x,y)=>x+y,0n);assert.ok(Number.isSafeInteger(Number(sum)));return{samples:100,sum:sum.toString(),mean:Number(sum)/100,min:a.reduce((x,y)=>x<y?x:y).toString(),max:a.reduce((x,y)=>x>y?x:y).toString()};};
 await inspectCanister(session,id,{label:'finished'});
 const result={status:'PASS',primerPath:'primer.json',primerExcludedFromSamples:true,corpusSha256:sha(corpusBytes),physicalCalls:100,distinctRecords:100,whole:stats('instructions'),body:stats('bodyInstructions'),pages:stats('heapPageInstructions'),rows,scope:'Each sample is one complete physical incoming call with one different signature. Arithmetic mean over actual100 calls, not amortized N100 timing. Whole/body/page views overlap.'};
 await save('results.json',result);console.log(JSON.stringify({status:'PASS',physicalCalls:100,whole:result.whole,body:result.body,pages:result.pages}));
}catch(error){await save('failure.json',{error:String(error.stack??error),rows});throw error;}
finally{if(session){await session.shutdown();const stopped=JSON.parse(await readFile(join(output,'session/shutdown.json'))),binary=join(output,'session/pocket-ic');if(stopped.exitCode===0&&sha(await readFile(binary))===session.receipt.binarySha256){await unlink(binary);await save('session/closed-binary-removal.json',{sha256:session.receipt.binarySha256,reason:'Owned server stopped'});}}}
