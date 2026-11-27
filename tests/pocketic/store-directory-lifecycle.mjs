// Actual Store directory retirement/refill through the unchanged Shop API.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {resolve, join, relative, isAbsolute} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';

const option = name => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value);};
const source = required('source-root'), output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !isAbsolute(within), 'Output must be inside selected source tests/tmp');
const load = path => import(pathToFileURL(join(source, path)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createSession} = await load('tests/pocketic/session.mjs');
const {createWireActor, encodeWireInit} = await load('tests/pocketic/wire-client.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const stringify = value => JSON.stringify(value, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const checks = [], snapshots = [];
const pass = name => {checks.push(name); console.log(name);};
const compare = (left, right) => left < right ? -1 : left > right ? 1 : 0;
const CAPACITY = 32, ITEM_IDS = [11n, 29n], TAX = 725;
let session;
await mkdir(output, {recursive: false});

try {
  const stem = required('shop'), {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.package, 'shop-canister');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
  assert.deepEqual(manifest.features, []);
  const wasm = await readFile(stem + '.wasm');
  assert.equal(sha(wasm), manifest.wasmSha256);
  for (const suffix of ['wasm', 'wire.json', 'memory.json', 'inspect.json']) {
    const path = stem + '.' + suffix;
    const expected = manifest.outputs.find(record => resolve(record.path) === path);
    assert.ok(expected, `Selected ${suffix} must belong to the verified artifact stem`);
    assert.equal(sha(await readFile(path)), expected.sha256);
  }
  const iface = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  assert.equal(iface.format, 'cdk-rsx-wire-v1');
  assert.equal(iface.encoding, 'postcard');
  assert.deepEqual(iface.constructor.request, {k: 'extension-tuple', items: [{k: 'unit'}], extensions: [], projected: true});
  const init = encodeWireInit(iface, []);
  assert.deepEqual(init, new Uint8Array());
  const methods = new Map(iface.methods.map(method => [method.name, method.mode]));
  for (const [name, mode] of [['open_branch', 'update'], ['close_branch', 'update'], ['put', 'update'],
    ['checkout', 'update'], ['set_tax', 'update'], ['branches', 'query'], ['item', 'query'], ['tax', 'query']]) {
    assert.equal(methods.get(name), mode, `Shop ${name} mode`);
  }

  session = await createSession({binary, subnets: 1});
  const {pic} = session;
  const id = await pic.createCanister({cycles: 100_000_000_000_000n});
  await pic.installCode({canisterId: id, wasm: gzipSync(wasm), arg: init});
  let app = createWireActor({pic, canisterId: id, interface: iface});
  const oracle = new Map(), retired = new Set();
  const ids = () => [...oracle.keys()].sort(compare);
  const verify = async phase => {
    assert.deepEqual(await app.branches(), ids(), `${phase}: exact branch keys`);
    assert.equal(await app.tax(), TAX);
    const rows = [];
    for (const branch of ids()) {
      const items = [];
      for (const item of ITEM_IDS) {
        const expected = oracle.get(branch).get(item), actual = await app.item(branch, item);
        assert.deepEqual(actual, {some: expected}, `${phase}: branch ${branch}, item ${item}`);
        items.push({item, ...actual.some});
      }
      assert.equal(await app.item(branch, 999_999n), null);
      rows.push({branch, items});
    }
    for (const branch of retired) {
      for (const item of ITEM_IDS) assert.equal(await app.item(branch, item), null, `${phase}: retired branch ${branch}`);
    }
    snapshots.push({phase, branches: ids(), retired: [...retired].sort(compare), values_sha256: sha(stringify(rows))});
  };
  const open = async (branch, epoch) => {
    assert.equal(await app.open_branch(branch), true);
    const items = new Map();
    for (const item of ITEM_IDS) {
      assert.equal(await app.item(branch, item), null, 'A new inventory must not inherit retired values');
      const expected = {price: branch * 3n + item * 5n + BigInt(epoch) * 1009n + 17n,
        stock: Number((branch + item) % 23n) + 10 + epoch};
      assert.equal(await app.put(branch, item, expected.price, expected.stock), true);
      items.set(item, expected);
    }
    oracle.set(branch, items);
    retired.delete(branch);
  };
  const close = async branch => {
    assert.equal(await app.close_branch(branch), true);
    oracle.delete(branch);
    retired.add(branch);
    assert.equal(await app.close_branch(branch), false);
    assert.equal(await app.put(branch, ITEM_IDS[0], 1n, 1), false);
  };
  const keep = async phase => {
    await pic.upgradeCanister({canisterId: id, wasm: gzipSync(wasm), arg: init,
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}});
    app = createWireActor({pic, canisterId: id, interface: iface});
    await verify(phase);
  };
  const full = async phase => {
    assert.equal(oracle.size, CAPACITY);
    assert.equal(await app.open_branch(999_999n), false, 'Capacity rejection must not allocate an inventory');
    assert.equal(await app.open_branch(ids()[0]), false, 'Duplicate key rejection must preserve its inventory');
    await verify(phase);
  };
  assert.deepEqual(await app.branches(), []);
  assert.equal(await app.set_tax(TAX), true);
  const original = Array.from({length: CAPACITY}, (_, index) => 100n + BigInt(index) * 7n);
  for (const branch of original) await open(branch, 0);
  await full('initial-32-branches');
  pass('earlier committed calls populate all 32 inventories; independent oracle verifies every item and capacity');

  // Keep higher/lower live entries around every retired interior identity.
  const firstRemoved = [3, 11, 18, 27].map(index => original[index]);
  for (const branch of firstRemoved) await close(branch);
  await verify('interior-retirements-committed');
  await keep('first-KEEP-with-retired-directory-entries');
  pass('committed interior branch retirement survives same-artifact KEEP with all survivors intact');

  for (let index = 0; index < firstRemoved.length; index++) await open(1000n + BigInt(index), 1);
  await full('first-refill-to-capacity');
  pass('separate post-KEEP calls refill the bounded directory and accept fresh item writes');

  const secondRemoved = [1, 4, 8, 13, 19, 23, 26, 29].map(index => ids()[index]);
  for (const branch of secondRemoved) await close(branch);
  await verify('second-interior-retirements-committed');
  await keep('second-KEEP-with-retired-directory-entries');
  // Reopen one old business key, then add new keys. Neither exposes Store IDs.
  await open(secondRemoved[0], 2);
  for (let index = 1; index < secondRemoved.length; index++) await open(3000n + BigInt(index), 2);
  await full('second-refill-to-capacity');
  pass('a second retirement/KEEP/refill cycle preserves survivors and gives reopened business keys empty inventories');

  const branch = ids()[0], item = ITEM_IDS[0], before = oracle.get(branch).get(item);
  assert.equal(await app.checkout(branch, item, before.stock + 1), null);
  assert.deepEqual(await app.item(branch, item), {some: before});
  const total = before.price * 2n * BigInt(10_000 + TAX) / 10_000n;
  assert.deepEqual(await app.checkout(branch, item, 2), {some: total});
  oracle.get(branch).set(item, {...before, stock: before.stock - 2});
  await keep('final-full-directory-KEEP-after-checkout');
  pass('fresh checkout after directory reuse commits exact taxed stock change and survives another populated KEEP');

  await writeFile(join(output, 'result.json'), stringify({status: 'PASS', checks, snapshots,
    boundary: 'Public Shop business keys and item values across committed Store retirement, matching-candidate KEEP and refill; opaque directory slots/generations are not observed',
    update_trap_rollback: 'NOT_RUN: existing Shop API has no intentional trap endpoint',
    server: {path: binary, sha256: sha(await readFile(binary))}, ownedInstance: pic.client.instancePath,
    artifact: {commit: manifest.commit, wasm_sha256: manifest.wasmSha256, files_checked: filesChecked,
      target: manifest.canonicalBuild.target}, runner_sha256: sha(await readFile(fileURLToPath(import.meta.url)))}));
} catch (error) {
  await writeFile(join(output, 'failure.json'), stringify({checks, snapshots, error: String(error.stack ?? error)}));
  throw error;
} finally {
  if (session) await session.shutdown();
}
