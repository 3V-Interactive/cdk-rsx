import assert from 'node:assert/strict';
import {readFile, writeFile, access} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

// Read-only artifact/source qualification. This tool never builds or starts IC.
const [sourceArgument, outputArgument] = process.argv.slice(2);
assert.ok(sourceArgument && outputArgument);
const root = resolve(sourceArgument), output = resolve(outputArgument);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const hosts = {
  'bench/minima/run.mjs': '0623a34392e96cf0477aa581160af8cc7988075c051979abfe83dcee097ab5dc',
  'bench/minima/sketches.mjs': 'ff553e93eb2ed17dabc82546a07559847709ee515da546e6648ed952ae7ba5cb',
  'bench/minima/measurement.mjs': '29c902f72830312cd1d4f09e6369ef521b779f094b7f48af291653a597413843',
};
for (const [name, wanted] of Object.entries(hosts)) {
  assert.equal(sha(await readFile(root + '/' + name)), wanted, name);
}
const pic = '/home/devbox/.local/bin/pocket-ic';
const picSha256 = '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f';
assert.equal(sha(await readFile(pic)), picSha256);
assert.equal(sha(await readFile(root + '/rrt/bench/chat-rsx/node_modules/@dfinity/pic/package.json')),
  '70fe041b17675a04d51517332e7ce8bd15541ea7445225bc0be4c170b2cfc3e0');
await access(root + '/playground');
const {loadArtifact, matrix, profileCases, selfTest} = await import(pathToFileURL(root + '/bench/minima/run.mjs'));
selfTest();
assert.equal(profileCases(matrix()).length, 17);
const artifacts = [];
for (const variant of ['core', 'core-reject']) {
  const directory = output + '/' + variant;
  const marker = await readFile(directory + '/minima-bench-canister.SHA256SUMS');
  const loaded = await loadArtifact({artifact: directory}, variant);
  const manifest = JSON.parse(await readFile(loaded.receipt.manifestPath));
  const canonical = manifest.canonicalBuild;
  assert.equal(canonical.debug_artifacts, true);
  assert.equal(canonical.target, 'wasm64-unknown-unknown');
  assert.equal(canonical.toolchain, 'nightly-2026-10-15');
  assert.deepEqual(canonical.profile, {lto: 'thin', codegen_units: 1, opt_level: 3, panic: 'abort'});
  assert.equal(canonical.debug.debuginfo, 2);
  assert.equal(canonical.debug.strip, 'none');
  assert.deepEqual(loaded.receipt.features, variant === 'core' ? [] : ['reject-contract']);
  assert.deepEqual(canonical.feature_options, variant === 'core' ? [] : ['--features', 'reject-contract']);
  artifacts.push({variant, ...loaded.receipt, completionMarkerSha256: sha(marker),
    canonicalBuild: canonical, compiler: manifest.compiler});
}
assert.notEqual(artifacts[0].wasmSha256, artifacts[1].wasmSha256);
const classes = artifacts.map(artifact => {
  const canonical = structuredClone(artifact.canonicalBuild);
  for (const key of ['features', 'feature_options', 'raw_wasm_sha256', 'build_seconds', 'debug']) delete canonical[key];
  return canonical;
});
assert.deepEqual(classes[0], classes[1]);
const receipt = {status: 'PASS', completedAt: new Date().toISOString(), artifacts,
  qualifiedHostHashes: hosts, qualifiedSavedReplyRecorder: true,
  strictCurrentSourceFreshness: true, sourceRoot: root, pinnedPicSha256: picSha256,
  bothCompletionMarkersPresent: true,
  normalRejectClassEqualExceptExplicitFeaturesAndArtifactHashes: true,
  preflightToolSha256: sha(await readFile(new URL(import.meta.url))), operatorBuilds: 0};
await writeFile(output + '/core-artifact-preflight.json', JSON.stringify(receipt, null, 2) + '\n', {flag: 'wx'});
console.log(JSON.stringify({status: 'PASS', artifacts: artifacts.map(
  ({variant, wasmSha256, filesChecked, commit}) => ({variant, wasmSha256, filesChecked, commit}))}));
