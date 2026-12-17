// Exercise the gateway embedded in the pinned local PocketIC server.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFile, writeFile} from 'node:fs/promises';
import {request} from 'node:http';
import {resolve} from 'node:path';
import {IDL} from '@icp-sdk/core/candid';
import {Principal} from '@icp-sdk/core/principal';
import {canisterStatus, createSession, pocketIcHashes} from '../session.mjs';

const [binary, output] = process.argv.slice(2);
assert.ok(binary && output && !process.env.RRT_PIC_SERVER_URL, 'expected a private PocketIC and output file');
const server = await pocketIcHashes(binary);
assert.equal(server.sha256, server.pin);
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const wat = await readFile(new URL('desk.wat', import.meta.url));
const wasm = execFileSync('wat2wasm', ['-', '--output=-'], {input: wat});
const wasmSha256 = sha256(wasm);
const headers = IDL.Vec(IDL.Tuple(IDL.Text, IDL.Text));
const body = IDL.Vec(IDL.Nat8);
const response = IDL.Record({status_code: IDL.Nat16, headers, body, upgrade: IDL.Opt(IDL.Bool)});
const input = IDL.Record({method: IDL.Text, url: IDL.Text, headers, body,
  certificate_version: IDL.Opt(IDL.Nat16)});
const reply = (upgrade, text) => IDL.encode([response], [{
  status_code: 200, headers: [], body: Buffer.from(text), upgrade: [upgrade],
}]);
const query = reply(true, 'claim=9');
const update = reply(false, 'accepted');
const sizes = Buffer.alloc(8);
sizes.writeUInt32LE(query.length);
sizes.writeUInt32LE(update.length, 4);
const arg = Buffer.concat([sizes, query, update]);
const sender = Principal.selfAuthenticating(Uint8Array.of(42));
const session = await createSession({binary: resolve(binary), stateDirectory: '/tmp', subnets: 1});
const {pic} = session;
const observations = [];

function post(port, canisterId) {
  return new Promise((resolve, reject) => {
    const req = request({hostname: '127.0.0.1', port, path: '/claim', method: 'POST',
      headers: {host: canisterId.toText() + '.localhost', 'x-claim': 'seven'},
      signal: AbortSignal.timeout(30000)}, async res => {
      try {
        const chunks = [];
        for await (const chunk of res) chunks.push(chunk);
        const text = Buffer.concat(chunks).toString();
        assert.equal(res.statusCode, 200, text);
        resolve(text);
      } catch (error) { reject(error); }
    });
    req.on('error', reject);
    req.end('claim=7');
  });
}

try {
  const canisterId = await pic.createCanister({sender, cycles: 100_000_000_000_000n});
  await pic.installCode({sender, canisterId, wasm, arg});
  assert.equal((await canisterStatus(pic, canisterId, sender)).moduleHash, wasmSha256);
  const {instancePath, serverClient} = pic.client;
  const instance = Number(instancePath.match(/^\/instances\/(\d+)$/)[1]);
  await serverClient.jsonPost({path: instancePath + '/auto_progress', body: {artificial_delay_ms: null}});
  const gateway = await serverClient.jsonPost({path: '/http_gateway', body: {
    ip_addr: '127.0.0.1', forward_to: {PocketIcInstance: instance},
  }});
  assert.ok(gateway.Created, JSON.stringify(gateway));
  for (const count of [1, 2]) {
    const text = await post(gateway.Created.port, canisterId);
    assert.equal(text, 'accepted');
    const data = await pic.queryCall({sender, canisterId, method: 'observation', arg: new Uint8Array()});
    const [sentinel, updates, caller, effects] = data;
    assert.equal(sentinel, 0);
    assert.equal(updates, count);
    assert.equal(effects, 1);
    assert.equal(caller, Principal.anonymous().toUint8Array()[0]);
    const [actual] = IDL.decode([input], data.slice(4));
    assert.equal(actual.method, 'POST');
    assert.equal(actual.url, '/claim');
    assert.deepEqual(actual.certificate_version, []);
    assert.deepEqual(actual.headers.find(([name]) => name === 'x-claim'), ['x-claim', 'seven']);
    const received = Buffer.from(actual.body).toString();
    assert.equal(received, 'claim=7');
    observations.push({sentinel, updates, effects, received, text, caller});
  }
} finally {
  await session.shutdown();
}
await writeFile(output, JSON.stringify({serverSha256: server.sha256, watSha256: sha256(wat),
  wasmSha256, observations}, null, 2) + '\n', {flag: 'wx'});
