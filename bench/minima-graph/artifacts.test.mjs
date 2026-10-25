import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtemp,readFile,rm,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {gzipSync} from 'node:zlib';
import {archivedCollectionPolicy,verifyArchivedSources,verifyFrozenArtifact} from './artifacts.mjs';

const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
function fixture() {
  const root='/recorded/frozen/source/',files=[['src/lib.rs','first'],['src/nested/unreferenced.rs','second']];
  const sources=files.map(([path,text])=>({path:root+path,bytes:Buffer.byteLength(text),sha256:sha(text)}));
  const archive={format:'cdk-rsx-exact-source-v1',recorded_build_root:root,files:files.map(([path,text])=>({path,bytes:Buffer.byteLength(text),sha256:sha(text),contents_base64:Buffer.from(text).toString('base64')}))};
  return {sources,archive};
}
test('frozen source proof matches original absolute receipts without opening live files',()=>{
  const {sources,archive}=fixture(),checked=verifyArchivedSources(sources,archive);
  assert.equal(checked.files.size,2);assert.equal(checked.files.get(sources[0].path).toString(),'first');
});
test('archive proof rejects tampered, duplicate, missing and ambiguous source entries',()=>{
  const mutations=[
    ({archive})=>archive.files[0].contents_base64=Buffer.from('alter').toString('base64'),
    ({archive})=>archive.files.push({...archive.files[0]}),
    ({archive})=>archive.files.pop(),
    ({archive})=>archive.files[0].path='../src/lib.rs',
    ({archive})=>archive.files[0].path='src/../src/lib.rs',
    ({sources})=>sources.push({...sources[0]}),
  ];
  for(const mutate of mutations){const value=fixture();mutate(value);assert.throws(()=>verifyArchivedSources(value.sources,value.archive));}
});

test('package policy uses the SDK package closure across repository locations',()=>{
  const entries=[['ver1/crates/cdk-rsx-source-policy/Cargo.toml','macro manifest'],
    ['ver1/crates/cdk-rsx-source-policy/src/lib.rs','macro source'],
    ['ver1/crates/cdk-rsx-collections-minima/Cargo.toml','package manifest'],
    ['ver1/crates/cdk-rsx-collections-minima/src/lib.rs','package source']];
  const archive=prefix=>({files:new Map(entries.map(([path,value])=>[prefix+path,Buffer.from(value)]))});
  const original=archive('/recorded/sdk/'),separate=archive('/recorded/factory/cdk-rsx/');
  assert.equal(archivedCollectionPolicy(original),archivedCollectionPolicy(separate));
  separate.files.set('/another/ver1/crates/cdk-rsx-collections-minima/Cargo.toml',Buffer.from('duplicate package'));
  assert.throws(()=>archivedCollectionPolicy(separate),/one archived package source root/);
});

async function bundle(directory) {
  const sourceRoot='/recorded/graph/root/',contents={
    'ver1/crates/cdk-rsx-source-policy/Cargo.toml':'macro manifest',
    'ver1/crates/cdk-rsx-source-policy/src/lib.rs':'macro source',
    'ver1/crates/cdk-rsx-collections-minima/Cargo.toml':'package manifest',
    'ver1/crates/cdk-rsx-collections-minima/src/lib.rs':'package source',
  };
  const sources=Object.entries(contents).map(([path,text])=>({path:sourceRoot+path,bytes:Buffer.byteLength(text),sha256:sha(text)}));
  const archive={format:'cdk-rsx-exact-source-v1',recorded_build_root:sourceRoot,commit:'freeze',files:Object.entries(contents).map(([path,text])=>({path,bytes:Buffer.byteLength(text),sha256:sha(text),contents_base64:Buffer.from(text).toString('base64')}))};
  const stem=join(directory,'graph'),canonicalBuild={features:[]};
  const payloads={'.wasm':Buffer.from('prepared wasm'),'.raw.wasm':Buffer.from('raw wasm'),'.wire.json':Buffer.from('{}'),'.wire.ts':Buffer.from('generated'),'.memory.json':Buffer.from('{}'),'.inspect.json':Buffer.from('{}'),'.toolchain.txt':Buffer.from('pinned'),'.build.json':Buffer.from(JSON.stringify(canonicalBuild)),'.metadata.json.gz':gzipSync('{}'),'.source-before.json':Buffer.from(JSON.stringify(sources)),'.source-archive.json.gz':gzipSync(JSON.stringify(archive)),'.wasm-tool':Buffer.from('canonical tool'),'.wire.runtime.ts':Buffer.from('generated runtime'),'.wire.runtime.mjs':Buffer.from('generated runtime')};
  const outputs=[];
  for(const [suffix,bytes] of Object.entries(payloads)){const path=stem+suffix;await writeFile(path,bytes);outputs.push({path,bytes:bytes.length,sha256:sha(bytes)});}
  const manifest={format:'cdk-rsx-typed-root-artifacts-v1',sourceUnchangedDuringBuild:true,wasmSha256:sha(payloads['.wasm']),sources,outputs,commit:'freeze',features:[],canonicalBuild};
  await writeFile(stem+'.manifest.json',JSON.stringify(manifest));return {stem,manifest};
}
test('immutable artifact verification rejects changed outputs and a missing archived source output',async()=>{
  const directory=await mkdtemp(join(tmpdir(),'graph-artifact-test-'));
  try {
    const {stem,manifest}=await bundle(directory);
    const checked=await verifyFrozenArtifact(stem+'.manifest.json');assert.equal(checked.sourceFiles,4);assert.match(checked.archivedCollectionPolicy,/^[0-9a-f]{64}$/);
    const original=await readFile(stem+'.wasm');await writeFile(stem+'.wasm',Buffer.from('tampered wasm'));
    await assert.rejects(()=>verifyFrozenArtifact(stem+'.manifest.json'),/changed/);
    await writeFile(stem+'.wasm',original);manifest.outputs=manifest.outputs.filter(record=>!record.path.endsWith('.source-archive.json.gz'));
    await writeFile(stem+'.manifest.json',JSON.stringify(manifest));await assert.rejects(()=>verifyFrozenArtifact(stem+'.manifest.json'),/Missing canonical output/);
  } finally {await rm(directory,{recursive:true,force:true});}
});
