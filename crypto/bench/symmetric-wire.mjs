#!/usr/bin/env node
// Every key, nonce, AAD, ciphertext and tag arrives in the measured update.
import assert from 'node:assert/strict';
import {appendFile,mkdir,readFile,unlink,writeFile} from 'node:fs/promises';
import {dirname,join,resolve} from 'node:path';
import {performance} from 'node:perf_hooks';
import {parseArgs} from 'node:util';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession,traceCall,inspectCanister} from '../../bench/minima-graph/measurement.mjs';
import {encodeWireArgs,decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {loadArtifact,sha} from './artifacts.mjs';
import {execution,profile,symbolize} from './profile.mjs';
import {ALGORITHMS,BACKENDS,BUFFERS,WIDTHS,seal,population,request,validate} from './symmetric-wire-vectors.mjs';
const HERE=dirname(fileURLToPath(import.meta.url)),json=(_,v)=>typeof v==='bigint'?v.toString():v instanceof Uint8Array?{encoding:'base64',bytes:v.length,base64:Buffer.from(v).toString('base64')}:v;
const save=(p,v)=>writeFile(p,JSON.stringify(v,json,2)+'\n',{flag:'wx'});
const HELP=`node crypto/bench/symmetric-wire.mjs --artifact DIR --out NEW_DIR --pocket-ic BINARY
  --algorithms chachapoly,xchachapoly,aes128gcm,aes256gcm,aes128gcmsiv,aes256gcmsiv,ascon
  --sizes 32,128,256,512,2048 --batches 100  (diagnostic1..500 supported)
  --populations distinct-keys,one-key       Every record has distinct input/nonce
  --backends reference,optimized           Optional cohort,cohort-poly2 for ChaCha
  --layouts records,packed --buffers inplace  Optional record-copy,shared-scratch
  --patterns valid,invalid,mixed --samples 1 --profiles 0 --controls 1
  --seed TEXT --corpus PATH --symbolize auto|none|PATH
All incoming encoded bytes count in the whole update. No setup/key cache.
Replies carry every authenticated plaintext or complete zeroed failure body.
Body includes fresh context construction/drop, scratch allocation/copies and
input-buffer cleanup. Wire decode/reply remain in authoritative whole totals.\n`;
const list=(raw,allowed)=>{const values=raw.split(',');assert.ok(values.length&&new Set(values).size===values.length&&values.every(v=>allowed.includes(v)),`Invalid selection:${raw}`);return values;};
const numbers=(raw,max)=>{const v=raw.split(',').map(Number);assert.ok(v.length&&new Set(v).size===v.length&&v.every(n=>Number.isInteger(n)&&n>=1&&n<=max));return v;};
export async function main(argv=process.argv.slice(2)){
  const {values:o}=parseArgs({args:argv,strict:true,options:{artifact:{type:'string'},out:{type:'string'},'pocket-ic':{type:'string'},
    algorithms:{type:'string',default:'chachapoly,xchachapoly,aes128gcm,aes256gcm,aes128gcmsiv,aes256gcmsiv,ascon'},
    sizes:{type:'string',default:'32,128,256,512,2048'},batches:{type:'string',default:'100'},populations:{type:'string',default:'distinct-keys,one-key'},
    backends:{type:'string',default:'reference,optimized'},layouts:{type:'string',default:'records,packed'},buffers:{type:'string',default:'inplace'},
    patterns:{type:'string',default:'valid,invalid,mixed'},samples:{type:'string',default:'1'},profiles:{type:'string',default:'0'},controls:{type:'string',default:'1'},
    seed:{type:'string',default:'symmetric-wire-20261025'},corpus:{type:'string'},symbolize:{type:'string',default:'auto'},help:{type:'boolean'}}});
  if(o.help){console.log(HELP);return;}
  assert.ok(o.artifact&&o.out&&o['pocket-ic'],HELP);
  const algorithms=list(o.algorithms,Object.keys(ALGORITHMS)),sizes=numbers(o.sizes,1024*1024),batches=numbers(o.batches,500);
  const populations=list(o.populations,['distinct-keys','one-key']),backends=list(o.backends,Object.keys(BACKENDS)),layouts=list(o.layouts,['records','packed']),buffers=list(o.buffers,Object.keys(BUFFERS)),patterns=list(o.patterns,['valid','invalid','mixed']);
  assert.ok(/^\d+$/.test(o.samples)&&Number(o.samples)>=1&&Number(o.samples)<=32);assert.ok(['0','1'].includes(o.profiles));assert.ok(['0','1'].includes(o.controls));
  assert.ok(!backends.some(b=>BACKENDS[b]>=2)||algorithms.every(a=>a==='chachapoly'),'cohort backends currently require chachapoly');
  assert.ok(!backends.some(b=>BACKENDS[b]>=2)||buffers.every(b=>b==='inplace'),'cohort backends use decoded buffers in place');
  const output=resolve(o.out);await mkdir(dirname(output),{recursive:true});await mkdir(output);
  const rows=[],diagnostics=[];let session;
  try{
    const begin=performance.now(),corpora=o.corpus?JSON.parse(await readFile(resolve(o.corpus),'utf8')):[];
    if(!o.corpus)for(const algorithm of algorithms)for(const count of batches)for(const size of sizes)for(const p of populations){
      const bytes=count*(size+33+32+24+16);assert.ok(bytes<=2*1024*1024,`Requested cohort does not fit2MiB:${algorithm}N${count}len${size}`);
      corpora.push({id:`${algorithm}-n${count}-l${size}-${p}`,value:population(ALGORITHMS[algorithm],count,size,p==='one-key',o.seed)});
    }
    // Revalidate archived ciphertexts independently before server startup.
    for(const c of corpora){
      const v=c.value;assert.ok(Number.isInteger(v.algorithm)&&v.algorithm>=0&&v.algorithm<=6);assert.ok(Number.isInteger(v.count)&&v.count>=1&&v.count<=500);assert.ok(Number.isInteger(v.size)&&v.size>=1&&v.size<=1024*1024);assert.equal(typeof v.shared,'boolean');assert.equal(v.rows.length,v.count);
      const [keyLen,nonceLen]=WIDTHS[v.algorithm];
      for(const r of v.rows){
        for(const field of ['key','nonce','aad','plain','body','tag'])assert.match(r[field],/^(?:[0-9a-f]{2})*$/);
        assert.equal(r.key.length,keyLen*2);assert.equal(r.nonce.length,nonceLen*2);assert.equal(r.body.length,v.size*2);assert.equal(r.plain.length,v.size*2);assert.equal(r.tag.length,32);
        const expected=seal(v.algorithm,Buffer.from(r.key,'hex'),Buffer.from(r.nonce,'hex'),Buffer.from(r.aad,'hex'),Buffer.from(r.plain,'hex'));
        assert.equal(expected.body.toString('hex'),r.body,'Independent archived ciphertext verification');assert.equal(expected.tag.toString('hex'),r.tag,'Independent archived tag verification');
      }
      assert.equal(new Set(v.rows.map(r=>r.key)).size,v.shared?1:v.count);assert.equal(new Set(v.rows.map(r=>r.nonce)).size,v.count);
    }
    const corpusBytes=Buffer.from(JSON.stringify(corpora)+'\n');await writeFile(join(output,'generated-corpus.json'),corpusBytes,{flag:'wx'});
    const sources=Object.fromEntries(await Promise.all(['symmetric-wire.mjs','symmetric-wire-vectors.mjs','profile.mjs','artifacts.mjs','../../cdk-rsx/ver1/tools/wire-client.mjs','../../bench/minima-graph/measurement.mjs','../../bench/minima/measurement.mjs','../../bench/minima/pic-http.mjs'].map(async name=>{const path=resolve(HERE,name),bytes=await readFile(path);return [name,{path,bytes:bytes.length,sha256:sha(bytes)}];})));
    await save(join(output,'host-receipt.json'),{argv,options:o,node:process.version,sources,corpusSha256:sha(corpusBytes),clientGenerationMillis:performance.now()-begin,
      oracle:'OpenSSL ChaCha20-Poly1305/AES-GCM; local HChaCha +OpenSSL for XChaCha; public BigInt RFC8452 POLYVAL +OpenSSL AES for GCM-SIV; CC0-derived final Ascon BigInt reference checked against retained official KATs.'});
    const artifact=await loadArtifact(o.artifact);await save(join(output,'artifact.json'),artifact.receipt);
    session=await createSession({outputDir:output,binaryPath:resolve(o['pocket-ic'])});
    const id=await session.pic.createCanister({cycles:10_000_000_000_000_000n}),transport=gzipSync(artifact.wasm);
    await save(join(output,'installation.json'),{transport:'gzip',transportSha256:sha(transport),canonicalWasmSha256:artifact.receipt.wasmSha256});
    await session.pic.installCode({canisterId:id,wasm:transport,arg:artifact.init});
    const installed=await inspectCanister(session,id,{label:'installed'});assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'),sha(transport));
    await writeFile(join(output,'rows.jsonl'),'',{flag:'wx'});
    async function measured(label,method,bytes,profiling=false){
      let response;
      const raw=await traceCall(session,{canisterId:id,label,expectedCalls:1,profile:profiling,invoke:async()=>{response=await session.pic.updateCall({canisterId:id,method,arg:bytes});return decodeWireResponse(artifact.iface,method,response);}});
      const turn=execution(raw,method);assert.equal(turn.module_hash,artifact.receipt.wasmSha256);
      const responsePath=join(output,`${label}.reply.wire`);await writeFile(responsePath,response,{flag:'wx'});
      return {raw,value:{reply:raw.value,requestBytes:bytes.length,requestSha256:sha(bytes),responseBytes:response.length,responseSha256:sha(response),responsePath,instructions:turn.instructions,heapPageInstructions:turn.page_access_instructions,
        hostMillis:raw.hostMillis,cycleDebit:raw.metadata.cycleDebit,attempt:turn.attempt,disposition:turn.disposition,executionAccounting:turn.executionAccounting,tracePath:raw.tracePath}};
    }
    for(const algorithm of algorithms)for(const count of batches)for(const size of sizes)for(const p of populations)for(const backendName of backends)for(const layout of layouts)for(const bufferName of buffers){
      const cohort=corpora.find(c=>c.id===`${algorithm}-n${count}-l${size}-${p}`)?.value;assert.ok(cohort,'Archived corpus missing requested cohort');
      assert.equal(cohort.algorithm,ALGORITHMS[algorithm]);assert.equal(cohort.count,count);assert.equal(cohort.size,size);assert.equal(cohort.shared,p==='one-key');
      const backend=BACKENDS[backendName],buffer=BUFFERS[bufferName],packed=layout==='packed',method=packed?'fresh_open_symmetric_packed':'fresh_open_symmetric';
      const label=`r${String(rows.length).padStart(4,'0')}`,row={algorithm,logicalOperations:count,messageBytes:size,population:p,backend:backendName,backendId:backend,layout,buffer:bufferName,samples:[],control:null};
      const encode=(pattern,control=false)=>encodeWireArgs(artifact.iface,method,[request(cohort,{backend,buffer,pattern,packed,control})]);
      if(o.controls==='1'){
        const bytes=encode('valid',true);assert.ok(bytes.length<=2*1024*1024);const result=await measured(`${label}-control`,method,bytes);validate(result.value.reply,cohort,{backend,buffer,packed,control:true});row.control=result.value;
      }
      for(const pattern of patterns){
        const bytes=encode(pattern);assert.ok(bytes.length<=2*1024*1024);const requestPath=join(output,`${label}-${pattern}.wire`);await writeFile(requestPath,bytes,{flag:'wx'});
        for(let sample=0;sample<Number(o.samples);sample++){
          const result=await measured(`${label}-${pattern}-s${sample}`,method,bytes);validate(result.value.reply,cohort,{backend,buffer,pattern,packed});
          row.samples.push({pattern,sample,requestPath,...result.value,perActualRecord:{numerator:result.value.instructions,denominator:count}});
        }
        if(o.profiles==='1'&&diagnostics.length===0&&count<=100&&size<=2048){
          const reference=await measured(`${label}-reference`,method,bytes),captured=await measured(`${label}-profile`,method,bytes,true);
          validate(reference.value.reply,cohort,{backend,buffer,pattern,packed});validate(captured.value.reply,cohort,{backend,buffer,pattern,packed});
          diagnostics.push({row:label,pattern,reference:reference.value,captured:captured.value,profile:profile(captured.raw),source:await symbolize(artifact,captured.raw.tracePath,join(output,'source-open.json'),o.symbolize),observerInstructionDelta:BigInt(captured.value.instructions)-BigInt(reference.value.instructions)});
        }
      }
      rows.push(row);await appendFile(join(output,'rows.jsonl'),JSON.stringify(row,json)+'\n');const first=row.samples[0];console.log(`${algorithm}N${count}len${size} ${p} ${backendName}/${layout}/${bufferName}:whole${first.instructions} body${first.reply.stats.body_instructions} ingress${first.requestBytes}B`);
    }
    await inspectCanister(session,id,{label:'finished'});
    await save(join(output,'results.json'),{status:'PASS',primaryLogicalOperations:100,rows,diagnostics,
      scope:'Every ciphertext/tag/nonce/AAD/key arrives in its actual measured Wire update; replies return every plaintext or wiped failure body. No setup, prior-call secret cache, page/control subtraction or extrapolation. Body includes key contexts, scratch allocation/copies, destructors and input cleanup; authoritative whole endpoints include Wire decode/reply.'});
    console.log(`PASS:${rows.length} actual incoming symmetric-open rows;${output}`);
  }catch(error){await save(join(output,'failure.json'),{error:String(error.stack??error),rows,diagnostics});throw error;}
  finally{if(session){await session.shutdown();const directory=join(output,'session'),stopped=JSON.parse(await readFile(join(directory,'shutdown.json'))),binary=join(directory,'pocket-ic');if(stopped.exitCode===0&&sha(await readFile(binary))===session.receipt.binarySha256){await unlink(binary);await save(join(directory,'closed-binary-removal.json'),{reason:'Owned server stopped; redundant executable removed',sha256:session.receipt.binarySha256});}}}
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)main().catch(error=>{console.error(error.stack??error);process.exitCode=1;});
