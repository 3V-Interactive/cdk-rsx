import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {basename, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {verifyBuild} from './verify-build.mjs';

/** Load the original generated bindings and constructor from one prepared image. */
export async function loadGeneratedArtifact(path, {requireCompletion = false} = {}) {
  const stem = resolve(path);
  const manifestPath = stem + '.manifest.json';
  const suffixes = ['.wasm', '.wire.json', '.wire.ts', '.wire.runtime.mjs', '.wire.codec.mjs'];
  const {manifest, filesChecked, manifestSha256, outputs} = await verifyBuild(manifestPath,
    suffixes.map(suffix => stem + suffix));
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  if (requireCompletion) {
    const completion = await readFile(stem + '.SHA256SUMS', 'utf8');
    assert.ok(completion.split('\n').includes(`${manifestSha256}  ${basename(manifestPath)}`),
      'Canonical completion checksum must cover the verified manifest');
  }
  const hashes = Object.fromEntries(suffixes.map(suffix => [suffix, outputs.get(stem + suffix).sha256]));
  assert.equal(hashes['.wasm'], manifest.wasmSha256);
  const wasm = outputs.get(stem + '.wasm').bytes;
  const descriptor = JSON.parse(outputs.get(stem + '.wire.json').bytes);
  const wire = await import(pathToFileURL(stem + '.wire.ts'));
  const {createPayloadCodec} = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const init = descriptor.constructor;
  const constructor = createPayloadCodec({schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth, allocation: init.requestAllocation}, descriptor.types);
  return {stem, manifest, manifestSha256, filesChecked, hashes, wasm, descriptor, wire, createPayloadCodec, constructor};
}

/** Send using the supplied artifact's generated methods. */
export async function callGenerated(pic, canisterId, sender, method, args) {
  const request = {canisterId, sender, method: method.methodName, arg: method.encodeRequest(args)};
  const reply = method.mode === 'update' ? await pic.updateCall(request) : await pic.queryCall(request);
  return method.decodeResponse(reply);
}
