import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {resolve,join} from 'node:path';
import {spawnSync} from 'node:child_process';
import {pathToFileURL} from 'node:url';
const root='/srv/shared/code/newstack';
const {loadArtifact,sha}=await import(pathToFileURL(join(root,'crypto/bench/artifacts.mjs')));
const [directory,out]=process.argv.slice(2);
assert.ok(directory&&out);
const a=await loadArtifact(directory),m=a.manifest;
const mismatches=[];
for(const source of m.sources){
  try{const bytes=await readFile(source.path);if(bytes.length!==source.bytes||sha(bytes)!==source.sha256)mismatches.push(source.path);}
  catch{mismatches.push(source.path);}
}
assert.deepEqual(mismatches,[],'Private source changed after capture');
const run=(cwd,...args)=>{const r=spawnSync('git',['-C',cwd,...args],{encoding:'utf8'});assert.equal(r.status,0,r.stderr);return r.stdout.trim();};
const sdk=join(root,'cdk-rsx');
assert.equal(run(sdk,'rev-parse','HEAD'),'33f54b62b46a6693ff6e193a752e052eaa124884');
assert.equal(run(sdk,'status','--short','--untracked-files=no'),'');
const clang=join(root,'crypto/tmp/toolchains/clang-21/bin/clang');
assert.equal(sha(await readFile(clang)),'8758596b1a21c89c35e28e4c5aa6865714ba987ef506e7adf5582c3e64527b72');
const features=['dalek-serial32','ed25519-simd128','mlkem-simd128','mlkem-simd128-q15','wasm-schnorr-msm-simd','x25519-simd128'];
assert.deepEqual([...m.features].sort(),features);
const memory=JSON.parse(await readFile(join(resolve(directory),'crypto-bench.memory.json')));
assert.ok(memory.data_end<memory.static_limit);
const receipt={status:'PASS',...a.receipt,sourceUnchangedDuringBuild:m.sourceUnchangedDuringBuild,
  currentSourceFiles:m.sources.length,currentSourceMismatches:mismatches,sdkCommit:run(sdk,'rev-parse','HEAD'),
  sdkTrackedClean:true,clangSha256:sha(await readFile(clang)),privateHead:m.commit,memory,
  verifiedAt:new Date().toISOString(),scope:'Every canonical output and archived source verified by the standard loader; all current captured source files match; compiler/SDK/feature/headroom pins verified. Actual IC qualification and independent compiled review remain separate.'};
await writeFile(out,JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});
console.log(JSON.stringify({status:'PASS',wasmSha256:a.receipt.wasmSha256,files:m.sources.length,out}));
