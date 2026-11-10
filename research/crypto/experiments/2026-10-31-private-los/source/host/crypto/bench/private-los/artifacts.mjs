// Canonical artifact bootstrap reused verbatim from ../garbled-circuit/run.mjs.
// Result-local copies retain exact verified SDK bytes and the factory adapter.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir,readFile,readdir,stat,writeFile} from 'node:fs/promises';
import {basename,dirname,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
const ROOT=resolve(dirname(fileURLToPath(import.meta.url)),'../../..');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const save=(path,value)=>writeFile(path,JSON.stringify(value,null,2)+'\n',{flag:'wx'});
export async function localTools(output,path) {
  path=resolve(path);
  let manifestPath;
  if ((await stat(path)).isDirectory()) {
    const names=(await readdir(path)).filter(name=>name.endsWith('.manifest.json'));
    assert.equal(names.length,1);manifestPath=join(path,names[0]);
  } else manifestPath=path.endsWith('.manifest.json')?path:path.replace(/\.wasm$/,'.manifest.json');
  const manifest=JSON.parse(await readFile(manifestPath,'utf8'));
  const stem=manifestPath.slice(0,-'.manifest.json'.length);
  const generated=join(output,'.generated');await mkdir(generated);
  const hashes={};
  // Bootstrap only the two recorded SDK codec outputs, checking their exact
  // manifest hashes before importing. The factory verifier then checks every
  // output and archived source using its unchanged implementation.
  // The generated runtime imports its original artifact-specific codec name.
  // Retain that exact name instead of rewriting either verified SDK output.
  for (const [suffix,name] of [['.wire.runtime.mjs','wire-runtime.mjs'],['.wire.codec.mjs',basename(stem)+'.wire.codec.mjs']]) {
    const path=stem+suffix,record=manifest.outputs.find(record=>record.path===path);
    assert.ok(record,`Missing canonical ${suffix}`);
    const bytes=await readFile(path);assert.equal(bytes.length,record.bytes);assert.equal(sha(bytes),record.sha256);
    await writeFile(join(generated,name),bytes,{flag:'wx'});hashes[name]=sha(bytes);
  }
  const adapter=await readFile(join(ROOT,'tests/pocketic/wire-client.mjs'));
  await writeFile(join(generated,'wire-client.mjs'),adapter,{flag:'wx'});hashes.adapter_sha256=sha(adapter);
  const original=await readFile(join(ROOT,'bench/minima-graph/artifacts.mjs'),'utf8');
  const from="from '../../tests/pocketic/wire-client.mjs'",to="from './wire-client.mjs'";
  assert.equal(original.split(from).length,2);
  const adapted=original.replace(from,to);
  await writeFile(join(generated,'artifacts.mjs'),adapted,{flag:'wx'});
  hashes.artifact_helper_original_sha256=sha(original);hashes.artifact_helper_local_sha256=sha(adapted);
  hashes.artifact_helper_change='Only Wire adapter import path remapped to result-local unmodified factory adapter.';
  await save(join(output,'host-codec.json'),hashes);
  const [artifacts,wire]=await Promise.all(['artifacts.mjs','wire-client.mjs'].map(name=>import(pathToFileURL(join(generated,name)).href)));
  return {...artifacts,...wire,artifactPath:stem+'.wasm'};
}
