import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
const root='/srv/shared/code/newstack';
const {loadArtifact,sha}=await import(pathToFileURL(join(root,'crypto/bench/artifacts.mjs')));
const {encodeWireArgs}=await import(pathToFileURL(join(root,'cdk-rsx/ver1/tools/wire-client.mjs')));
const {BACKENDS,records,validateReply}=await import(pathToFileURL(join(root,'crypto/bench/schnorr-wire-vectors.mjs')));
const [out,...directories]=process.argv.slice(2);assert.ok(out&&directories.length);
const read=async p=>JSON.parse(await readFile(p,'utf8'));
const artifacts=new Map(),sets=[];
for(const directory of directories){
 const d=await read(join(directory,'results.json'));assert.equal(d.status,'PASS');
 const pin=await read(join(directory,'artifact.json'));
 if(!artifacts.has(pin.manifestPath))artifacts.set(pin.manifestPath,await loadArtifact(pin.manifestPath));
 const artifact=artifacts.get(pin.manifestPath),entries=[];
 if(d.results){
  const entry=(method,args,label)=>{const b=encodeWireArgs(artifact.iface,method,args);entries.push({method,label,bytes:b.length,sha256:sha(b),base64:Buffer.from(b).toString('base64'),scope:'Reconstructed from exact archived interface and retained parameter/reply metadata; staged runner did not retain raw transport bytes.'});};
  entry('noop',[],'unmeasured-primer');
  for(const item of d.results){
   const r=item.row;entry('setup',[r.case_id,r.message_len,r.batch,BigInt(r.seed),0,r.distinct],r.label+'-setup');
   const id=BigInt(item.setup.reply.fixture_id);entry('run',[id,2],r.label+'-control');
   for(const sample of item.samples)entry('run',[id,r.mode],r.label+'-s'+sample.sample);
  }
  sets.push({directory,kind:'STAGED metadata',entries,scope:'Actual full digests are retained and compared in the case to independent RustCrypto outside body timing. Returned checksums are supplemental; input generation/preparation is outside timed calls. Nominal setup bytes can differ from certificate-shaped actual bytes.'});
 }else{
  const corpus=await read(join(directory,'generated-corpus.json'));
  assert.equal(sha(await readFile(join(directory,'generated-corpus.json'))),'7ea88074ad0d67ec08049d27323a629f208d46a8b4514637eb2d15b1bafe2e42');
  const primer=await read(join(directory,'primer.json'));assert.equal(primer.method,'noop');assert.equal(primer.measured,false);assert.equal(primer.excludedFromSampleStatistics,true);assert.equal(primer.noSignatureOrKeyPreparation,true);
  assert.equal(primer.requestBytes,0);assert.equal(primer.requestBase64,'');
  for(const row of d.rows){
   assert.equal(row.backendId,BACKENDS[row.backend]);
   const population=corpus.populations.find(p=>p.id===row.population);assert.ok(population);
   for(const [control,list]of [[true,[row.control]],[false,row.samples]])for(const sample of list){
    const pattern=sample.pattern??'valid';
    const expected=encodeWireArgs(artifact.iface,'fresh_verify_schnorr',[records(population,row.logicalOperations,row.hintMode,pattern),row.backendId,control]);
    const actual=Buffer.from(sample.requestBase64,'base64');assert.deepEqual(actual,Buffer.from(expected));assert.equal(actual.length,sample.requestBytes);assert.equal(sha(actual),sample.requestSha256);
    // JSON retains Uint8Array bytes as numeric object keys, without .length.
    // Recover that exact carrier before reusing the live host validator.
    const verdict={...sample.reply};
    if(!Array.isArray(verdict.item_errors)){
     const keys=Object.keys(verdict.item_errors);assert.deepEqual(keys,Array.from({length:row.logicalOperations},(_,i)=>String(i)));
     verdict.item_errors=Uint8Array.from(keys.map(k=>verdict.item_errors[k]));
    }
    validateReply(verdict,row.logicalOperations,pattern,row.backendId,row.hintMode,{control});
    entries.push({method:'fresh_verify_schnorr',count:row.logicalOperations,backend:row.backendId,control,pattern,request_bytes:actual.length,request_sha256:sha(actual),trace:sample.tracePath,scope:'Every exact incoming byte compared to re-encoded fixed corpus and every returned verdict/counter validated.'});
   }
  }
  sets.push({directory,kind:'FULL incoming Schnorr',entries});
 }
}
await writeFile(out,JSON.stringify({status:'PASS',datasets:sets},null,2)+'\n',{flag:'wx'});
console.log(JSON.stringify({status:'PASS',datasets:sets.length,requests:sets.reduce((s,d)=>s+d.entries.length,0),out}));
