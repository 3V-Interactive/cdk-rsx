// Install the prepared registry consumer and exercise its generated IC Wire client.
import assert from 'node:assert/strict';
import {createHash, createPublicKey, verify} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {mkdir, open, readFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {pathToFileURL} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from '../session.mjs';
import {verifyBuild} from '../verify-build.mjs';

const {values} = parseArgs({options: {
  artifact: {type: 'string'},
  'pocket-ic': {type: 'string'},
  result: {type: 'string'},
}});
for (const name of ['artifact', 'pocket-ic', 'result']) {
  assert.ok(values[name], `Missing --${name}=...`);
}
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use the pinned local PocketIC server');
const stem = resolve(values.artifact);
const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);
const sha = bytes => createHash('sha256').update(bytes).digest('hex');

// RFC 8032 section 7.1, TEST 2. Keep all private inputs out of the canister.
const publicKey = Buffer.from('3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c', 'hex');
const message = Uint8Array.of(0x72);
const signature = Buffer.from(
  '92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085' +
  'ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00', 'hex');
const valid = {public_key: [...publicKey], message, signature};
const wrongEquation = {...valid, message: Uint8Array.of(0x73)};
const invalidKey = {...valid, public_key: Array(32).fill(0)};
const invalidScalar = {...valid, signature: Buffer.concat([signature.subarray(0, 32), Buffer.alloc(32, 255)])};
const shortSignature = {...valid, signature: signature.subarray(0, 63)};

// Checked against the BLAKE3 archive's official vectors, with input[i] = i % 251.
const hashVectors = [
  [0, 'af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262'],
  [8192, 'aae792484c8efe4f19e2ca7d371d8c467ffb10748d8a5a1ae579948f718a2a63'],
];

await mkdir(dirname(result), {recursive: true});
const resultFile = await open(result, 'wx');
const report = {status: 'FAIL', artifact: {}, checks: {}};
let session;
try {
  const pin = JSON.parse(await readFile(new URL('../../../benches/ci/config.json', import.meta.url))).pocketIcSha256;
  const binaryHash = createHash('sha256');
  for await (const bytes of createReadStream(binary)) binaryHash.update(bytes);
  report.pocketIcSha256 = binaryHash.digest('hex');
  assert.equal(report.pocketIcSha256, pin);

  const manifestPath = stem + '.manifest.json';
  const {manifest, filesChecked} = await verifyBuild(manifestPath);
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  const wasm = await readFile(stem + '.wasm');
  assert.equal(sha(wasm), manifest.wasmSha256);
  const descriptor = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  const wire = await import(pathToFileURL(stem + '.wire.ts'));
  const {createPayloadCodec} = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const init = descriptor.constructor;
  const constructor = createPayloadCodec({schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth}, descriptor.types);
  report.artifact = {filesChecked, commit: manifest.commit, wasmSha256: manifest.wasmSha256,
    manifestSha256: sha(await readFile(manifestPath))};

  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  const sender = Principal.selfAuthenticating(Uint8Array.of(1));
  const canisterId = await pic.createCanister({
    sender, controllers: [sender], cycles: 100_000_000_000_000n,
  });
  await pic.installCode({canisterId, sender, wasm, arg: constructor.encode([null])});
  async function query(name, args) {
    const method = wire[name];
    assert.equal(method.mode, 'query');
    const reply = await pic.queryCall({canisterId, sender, method: method.methodName,
      arg: method.encodeRequest(args)});
    return method.decodeResponse(reply);
  }

  const spki = Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), publicKey]);
  const nodeKey = createPublicKey({key: spki, type: 'spki', format: 'der'});
  assert.equal(verify(null, valid.message, nodeKey, valid.signature), true);
  assert.equal(verify(null, wrongEquation.message, nodeKey, valid.signature), false);
  const batch = [valid, wrongEquation, invalidKey, invalidScalar];
  const expected = ['Accepted', 'WrongEquation', 'InvalidPublicKey', 'InvalidSignature'];
  for (const [index, item] of batch.entries()) {
    assert.equal((await query('verify_prepared', [item])).tag, expected[index]);
  }
  const simd = await query('verify_simd128', [batch]);
  assert.deepEqual(simd.some.map(verdict => verdict.tag), expected);
  assert.equal((await query('verify_prepared', [shortSignature])).tag, 'Bounds');
  assert.equal(await query('verify_simd128', [[valid, valid, valid, shortSignature]]), null);
  report.checks.ed25519 = {prepared: true, simd128: true, verdicts: expected, shortSignatureRefused: true};

  for (const [length, digest] of hashVectors) {
    const bytes = Uint8Array.from({length}, (_, index) => index % 251);
    const {some: answer} = await query('blake3_hash', [{bytes}]);
    assert.equal(Buffer.from(answer.digest).toString('hex'), digest);
    assert.equal(Buffer.from(answer.portable_digest).toString('hex'), digest);
    assert.equal(answer.simd_degree, 4, 'The wasm64 build must select the vendored BLAKE3 SIMD backend');
  }
  assert.equal(await query('blake3_hash', [{bytes: new Uint8Array(8193)}]), null);
  report.checks.blake3 = {inputBytes: hashVectors.map(([length]) => length), simdDegree: 4,
    selectedAndPortableMatchedKnownAnswers: true, oversizedRefused: true};
  report.status = 'PASS';
  console.log('Crypto release consumer passed BLAKE3 wasm64 SIMD and prepared/SIMD Ed25519 checks.');
} catch (error) {
  report.error = String(error.stack ?? error);
  throw error;
} finally {
  try {
    await session?.shutdown();
  } catch (error) {
    report.status = 'FAIL';
    report.cleanupError = String(error);
    throw error;
  } finally {
    try {
      await resultFile.writeFile(JSON.stringify(report, null, 2) + '\n');
    } finally {
      await resultFile.close();
    }
  }
}
