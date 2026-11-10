// Derived from the shared frozen-artifact verifier at d01a3320.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile,readdir,stat} from 'node:fs/promises';
import {dirname,isAbsolute,join,relative,resolve} from 'node:path';
import {gunzipSync} from 'node:zlib';
import {encodeWireInit} from '../../tests/pocketic/wire-client.mjs';

const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
function guardPath(path) {assert.equal(typeof path,'string');}
function checkedBytes(record,bytes) {
  assert.ok(Number.isSafeInteger(record.bytes)&&record.bytes>=0);
  assert.match(record.sha256,/^[0-9a-f]{64}$/);
  assert.equal(bytes.length,record.bytes,`Length changed: ${record.path}`);
  assert.equal(sha(bytes),record.sha256,`Hash changed: ${record.path}`);
}

/** Match every embedded source to the original canonical absolute receipt. */
export function verifyArchivedSources(sources,archive) {
  assert.equal(archive.format,'cdk-rsx-exact-source-v1');
  assert.ok(isAbsolute(archive.recorded_build_root));
  const root=resolve(archive.recorded_build_root),expected=new Map(),actual=new Map();
  for(const record of sources) {
    guardPath(record.path);assert.ok(isAbsolute(record.path));
    assert.equal(resolve(record.path),record.path,'Noncanonical source receipt path');
    assert.ok(!expected.has(record.path),`Duplicate source receipt: ${record.path}`);
    expected.set(record.path,record);
  }
  for(const record of archive.files) {
    guardPath(record.path);assert.ok(record.path.length>0&&!isAbsolute(record.path));
    assert.ok(record.path.split('/').every(part=>part.length>0&&part!=='.'&&part!=='..'));
    assert.ok(!record.path.includes('\\'),'Ambiguous archive path');
    const path=resolve(root,record.path);
    assert.equal(relative(root,path),record.path,'Archive path escaped recorded root');
    assert.ok(!actual.has(path),`Duplicate archived source: ${path}`);
    const receipt=expected.get(path);assert.ok(receipt,`Unexpected archived source: ${path}`);
    assert.equal(record.bytes,receipt.bytes);assert.equal(record.sha256,receipt.sha256);
    const bytes=Buffer.from(record.contents_base64,'base64');
    assert.equal(bytes.toString('base64'),record.contents_base64,'Noncanonical archived base64');
    checkedBytes(record,bytes);actual.set(path,bytes);
  }
  assert.equal(actual.size,expected.size,'Missing archived source');
  return {root,files:actual};
}

/** Verify immutable canonical outputs and embedded source, without live inputs. */
export async function verifyFrozenArtifact(manifestPath) {
  guardPath(manifestPath);assert.ok(manifestPath.endsWith('.manifest.json'));
  const manifest=JSON.parse(await readFile(manifestPath,'utf8'));
  assert.equal(manifest.format,'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.sourceUnchangedDuringBuild,true);
  const directory=dirname(resolve(manifestPath)),outputs=new Map();
  for(const record of manifest.outputs) {
    guardPath(record.path);assert.ok(isAbsolute(record.path));assert.equal(resolve(record.path),record.path);assert.equal(dirname(resolve(record.path)),directory,'Output is outside immutable artifact directory');
    assert.ok(!outputs.has(record.path),`Duplicate artifact output: ${record.path}`);
    const bytes=await readFile(record.path);checkedBytes(record,bytes);outputs.set(record.path,bytes);
  }
  const stem=resolve(manifestPath).slice(0,-'.manifest.json'.length);
  const needed=suffix=>{const bytes=outputs.get(stem+suffix);assert.ok(bytes,`Missing canonical output ${suffix}`);return bytes;};
  for(const suffix of ['.wasm','.raw.wasm','.wire.json','.wire.ts','.memory.json','.inspect.json','.toolchain.txt','.build.json','.metadata.json.gz','.source-before.json','.source-archive.json.gz','.wasm-tool','.wire.runtime.mts','.wire.codec.mts','.wire.runtime.mjs','.wire.codec.mjs'])needed(suffix);
  assert.equal(sha(needed('.wasm')),manifest.wasmSha256);
  assert.deepEqual(JSON.parse(needed('.source-before.json')),manifest.sources);
  const archive=JSON.parse(gunzipSync(needed('.source-archive.json.gz')));
  assert.equal(archive.commit,manifest.commit);
  const archived=verifyArchivedSources(manifest.sources,archive);
  assert.deepEqual(JSON.parse(needed('.build.json')),manifest.canonicalBuild);
  assert.deepEqual(manifest.features,manifest.canonicalBuild.features);
  return {manifest,outputs,filesChecked:outputs.size+archived.files.size,sourceFiles:archived.files.size};
}

export async function loadArtifact(path,label,validateInterface) {
  path=resolve(path);let manifest;
  if((await stat(path)).isDirectory()) {const names=(await readdir(path)).filter(name=>name.endsWith('.manifest.json'));assert.equal(names.length,1);manifest=join(path,names[0]);}
  else {assert.ok(path.endsWith('.wasm'));manifest=path.slice(0,-5)+'.manifest.json';}
  const checked=await verifyFrozenArtifact(manifest),stem=manifest.slice(0,-'.manifest.json'.length);
  const wasmPath=stem+'.wasm',ifacePath=stem+'.wire.json',wasm=checked.outputs.get(wasmPath),wireBytes=checked.outputs.get(ifacePath),iface=JSON.parse(wireBytes);
  validateInterface(iface);
  return {wasm,iface,init:encodeWireInit(iface,[]),receipt:{label,manifestPath:manifest,manifestSha256:sha(await readFile(manifest)),wasmPath,wasmSha256:sha(wasm),interfacePath:ifacePath,interfaceSha256:sha(wireBytes),filesChecked:checked.filesChecked,sourceFiles:checked.sourceFiles,sourceVerification:'Immutable canonical archive bytes match every original source receipt; live checkout is not an artifact input after build.',commit:checked.manifest.commit,features:checked.manifest.features}};
}
