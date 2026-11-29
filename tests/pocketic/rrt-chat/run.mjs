import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {mkdir, open, readFile} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {parseArgs} from 'node:util';
import {pathToFileURL} from 'node:url';
import {Principal} from '@icp-sdk/core/principal';
import {createSession} from '../session.mjs';
import {verifyBuild} from '../verify-build.mjs';

const {values} = parseArgs({options: {
  artifact: {type: 'string'}, 'pocket-ic': {type: 'string'}, result: {type: 'string'},
}});
for (const name of ['artifact', 'pocket-ic', 'result']) assert.ok(values[name], `Missing --${name}=...`);
assert.ok(!process.env.RRT_PIC_SERVER_URL, 'Use the pinned local PocketIC server');
const stem = resolve(values.artifact);
const binary = resolve(values['pocket-ic']);
const result = resolve(values.result);
const owner = Principal.selfAuthenticating(Uint8Array.of(1));
const member = Principal.selfAuthenticating(Uint8Array.of(2));
const report = {status: 'FAIL', checks: {}};
let session;

// Chat uses a numbered canister DCID with even object numbers for users and odd
// object numbers for channels. The demo derives its two keys from its local IDs.
function objectAddress(canister, object) {
  const bytes = canister.toUint8Array();
  assert.equal(bytes.length, 10);
  assert.deepEqual(bytes.slice(8), Uint8Array.of(1, 1));
  const number = new DataView(bytes.buffer, bytes.byteOffset, 8).getBigUint64(0);
  const width = Math.ceil(number.toString(2).length / 8);
  return (((object << BigInt(width * 8)) | number) << 3n) | BigInt(width - 1);
}

function ok(reply) {
  assert.equal(reply.tag, 'ok', String(reply.value));
  return reply.value;
}

await mkdir(dirname(result), {recursive: true});
const resultFile = await open(result, 'wx');
try {
  const pin = JSON.parse(await readFile(new URL('../../../benches/ci/config.json', import.meta.url))).pocketIcSha256;
  const binaryHash = createHash('sha256');
  for await (const bytes of createReadStream(binary)) binaryHash.update(bytes);
  report.serverSha256 = binaryHash.digest('hex');
  assert.equal(report.serverSha256, pin, 'PocketIC differs from its repository pin');

  const {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.package, 'rrt-chat-canister');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  const wasm = await readFile(stem + '.wasm');
  assert.equal(createHash('sha256').update(wasm).digest('hex'), manifest.wasmSha256);
  report.artifact = {wasmSha256: manifest.wasmSha256, filesChecked};

  const wire = await import(pathToFileURL(stem + '.wire.ts'));
  const {createPayloadCodec} = await import(pathToFileURL(stem + '.wire.runtime.mjs'));
  const {constructor: init, types} = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  const constructor = createPayloadCodec({schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth}, types);
  // The constructor takes one Rust tuple. Principal fields hold raw bytes.
  const arg = constructor.encode([[owner.toUint8Array(), 64n, 1_000_000_000n, 10n, 1_900_000n, 40n]]);

  session = await createSession({binary, subnets: 1, stateDirectory: '/tmp'});
  const {pic} = session;
  async function install() {
    const canisterId = await pic.createCanister({sender: owner, controllers: [owner], cycles: 100_000_000_000_000n});
    await pic.installCode({canisterId, sender: owner, wasm, arg});
    return canisterId;
  }
  async function call(canisterId, sender, name, ...args) {
    const method = wire[name];
    const request = {canisterId, sender, method: method.methodName, arg: method.encodeRequest(args)};
    const reply = method.mode === 'update' ? await pic.updateCall(request) : await pic.queryCall(request);
    return method.decodeResponse(reply);
  }
  function keep(canisterId) {
    return pic.upgradeCanister({canisterId, sender: owner, wasm,
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  }

  const source = await install();
  const target = await install();
  assert.equal(await call(source, owner, 'admin_configure', [target.toUint8Array()]), true);
  assert.equal(await call(target, owner, 'admin_configure', [source.toUint8Array()]), true);
  const user = objectAddress(source, 2n);
  const channel = objectAddress(target, 1n);
  const principal = member.toUint8Array();
  assert.equal(ok(await call(source, owner, 'admin_populate_users', [{id: user, principal}])), 1n);
  assert.equal(ok(await call(target, owner, 'admin_populate_channels', [{id: channel}])), 1n);
  assert.equal(ok(await call(target, owner, 'admin_populate_memberships', [{user, channel, principal}])), 1n);

  async function settle(id) {
    for (let round = 0; round < 32; round++) {
      await pic.advanceTime(600);
      await pic.tick(1);
      const status = await call(source, member, 'workflow_status', id);
      if (status.tag === 'Failed') assert.fail(status.value);
      assert.ok(['Pending', 'Done'].includes(status.tag), `Unexpected workflow status ${status.tag}`);
      if (status.tag === 'Done') {
        const rows = await Promise.all([source, target].map(id => call(id, owner, 'stats')));
        const drained = rows.every(({pending, transport, scheduler}) => pending === 0n
          && ['incoming', 'outgoing', 'activeCalls', 'completions'].every(name => transport[name] === 0n)
          && scheduler.ready === 0n && scheduler.immediateArmed === 0n);
        if (drained) return status.value.sequence;
      }
    }
    throw new Error('Chat workflow did not finish and drain within 32 rounds');
  }

  const body = new TextEncoder().encode('Hello from the shared scheduler');
  const message = {sender: user, target: channel, nonce: 1n, body};
  assert.equal((await call(source, owner, 'send', message)).tag, 'err');
  assert.equal((await call(source, owner, 'set_dispatch_paused', true)).paused, true);
  const first = ok(await call(source, member, 'send', message));
  assert.equal((await call(source, member, 'workflow_status', first)).tag, 'Pending');
  await assert.rejects(keep(source), /KEEP requires full business and transport drain/);
  assert.equal((await call(source, member, 'workflow_status', first)).tag, 'Pending');
  assert.equal((await call(source, owner, 'set_dispatch_paused', false)).paused, false);
  assert.equal(await settle(first), 1n);
  assert.ok((await call(source, owner, 'stats')).metrics.sentBatches > 0n);
  const history = () => call(target, member, 'history', channel, 0n, 10n);
  const populated = await history();
  assert.equal(populated.length, 1);
  assert.equal(populated[0].sender, user);
  assert.deepEqual(populated[0].body, body);
  report.checks.workflow = {remoteDelivery: true, senderGuard: true, pendingKeepRejected: true};

  await keep(target);
  await keep(source);
  assert.deepEqual(await history(), populated);
  const retained = await call(source, member, 'workflow_status', first);
  assert.equal(retained.tag, 'Done');
  assert.equal(retained.value.sequence, 1n);
  const second = ok(await call(source, member, 'send', {...message, nonce: 2n}));
  assert.equal(await settle(second), 2n);
  assert.deepEqual((await history()).map(row => row.nonce), [1n, 2n]);
  report.checks.keep = {retainedHistory: true, retainedResult: true, freshDelivery: true};
  report.status = 'PASS';
  console.log('Chat delivered across two canisters and resumed after drained KEEP.');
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
    try { await resultFile.writeFile(JSON.stringify(report, null, 2) + '\n'); }
    finally { await resultFile.close(); }
  }
}
