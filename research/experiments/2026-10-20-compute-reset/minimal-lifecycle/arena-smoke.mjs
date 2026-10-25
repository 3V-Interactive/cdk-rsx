// Actual IC lifecycle gate for separately built arena-probe. Host checkout and
// artifacts are selected at runtime; no CARGO_MANIFEST_DIR cache identity.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {spawnSync} from 'node:child_process';
import {resolve, join} from 'node:path';
import {pathToFileURL} from 'node:url';
const option = (name, fallback) => process.argv.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const source = resolve(option('source-root', '/srv/shared/code/icrustmem'));
const artifact = resolve(option('artifact'));
const output = resolve(option('output'));
assert.ok(output.startsWith('/srv/shared/code/icrustmem/rrt/tmp/perf-round12/minimal-runtime/'));
const binary = resolve(option('pocket-ic'));
const tool = resolve(option('wasm-tool', join(artifact, 'cdk-rsx-wasm')));
const {createSession} = await import(pathToFileURL(join(source, 'rrt/bench/chat-rsx/bench/session.mjs')));
const {createWireActor, encodeWireInit} = await import(pathToFileURL(join(source, 'ver1/tools/wire-client.mjs')));
const {verifyBuild} = await import(pathToFileURL(join(source, 'rrt/bench/chat-rsx/scripts/verify-build.mjs')));
await verifyBuild(join(artifact, 'manifest.json'));
const iface = JSON.parse(await readFile(join(artifact, 'reactor_cell.wire.json'), 'utf8'));
const wasm = await readFile(join(artifact, 'reactor_cell.wasm'));
const raw = await readFile(join(artifact, 'reactor_cell.raw.wasm'));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
await mkdir(output, {recursive: false});
// Append a new custom section to the raw artifact. This changes its exact
// artifact identity without rebuilding or altering business/runtime functions.
// Canonical cdk-rsx-wasm parses, transforms and validates the new artifact.
function uleb(n) { const out = []; do {let byte = n & 127; n >>>= 7; out.push(byte | (n ? 128 : 0));} while (n); return Buffer.from(out); }
const name = Buffer.from('static-root:changed-artifact-test');
const payload = Buffer.concat([uleb(name.length), name, Buffer.from([1])]);
const changedRaw = Buffer.concat([raw, Buffer.from([0]), uleb(payload.length), payload]);
const changedRawPath = join(output, 'changed.raw.wasm'), changedPath = join(output, 'changed.wasm');
await writeFile(changedRawPath, changedRaw);
const command = [tool, 'prepare', changedRawPath, changedPath, '--wire-interface', join(artifact, 'reactor_cell.wire.json'), '--static-root'];
const transformed = spawnSync(command[0], command.slice(1), {encoding: 'utf8'});
assert.equal(transformed.status, 0, transformed.stderr);
const changed = await readFile(changedPath);
const session = await createSession({binary, subnets: 1});
const checks = {};
let rejection, rollbackTrap;
try {
  const pic = session.pic;
  const canisterId = await pic.createCanister({cycles: 100_000_000_000_000n});
  const init = encodeWireInit(iface, [7n]);
  await pic.installCode({canisterId, wasm: gzipSync(wasm), arg: init});
  const actor = createWireActor({pic, canisterId, interface: iface});
  const empty = await actor.state(); assert.equal(empty.len, 0n); assert.equal(empty.revision, 7n);
  const populated = await actor.replace(128, 100n); assert.equal(populated.len, 128n); assert.equal(populated.aliases, true);
  const cleared = await actor.replace(0, 0n); assert.equal(cleared.len, 0n);
  const before = await actor.replace(128, 101n); assert.equal(before.len, 128n); assert.equal(before.aliases, true);
  checks.populate_drop_reuse = true;
  const keep = bytes => pic.upgradeCanister({canisterId, wasm: gzipSync(bytes), arg: init,
    upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
  await keep(wasm);
  assert.deepEqual(await actor.state(), before); checks.identical_artifact_keep_preserves_native_containers_and_rc_aliases = true;
  const appended = await actor.replace(192, 222n); assert.equal(appended.revision, before.revision + 1n); assert.equal(appended.aliases, true);
  checks.post_keep_allocate_free_and_write = true;
  try {await keep(changed);} catch (error) {rejection = String(error);}
  assert.ok(rejection, 'Different artifact must be rejected before native state interpretation');
  assert.deepEqual(await actor.state(), appended); checks.changed_raw_artifact_rejected_atomically = true;
  try {await actor.trap_after_replace(256, 999n);} catch (error) {rollbackTrap = String(error);}
  assert.ok(rollbackTrap); assert.deepEqual(await actor.state(), appended);
  const after = await actor.replace(64, 333n); assert.equal(after.revision, appended.revision + 1n); assert.equal(after.aliases, true);
  checks.late_trap_restores_native_state_allocator_and_continuation = true;
  await keep(wasm); assert.deepEqual(await actor.state(), after); checks.second_keep_after_rollback_and_reuse = true;
  await writeFile(join(output, 'result.json'), JSON.stringify({checks, wasm_sha256: hash(wasm), raw_sha256: hash(raw), changed_raw_sha256: hash(changedRaw), changed_wasm_sha256: hash(changed), transform_command: command, server: {path: binary, sha256: hash(await readFile(binary))}, tool: {path: tool, sha256: hash(await readFile(tool))}, rejection, rollbackTrap, final: after}, (_, value) => typeof value === 'bigint' ? value.toString() : value, 2) + '\n');
} finally {await session.shutdown();}
console.log(JSON.stringify(checks));
