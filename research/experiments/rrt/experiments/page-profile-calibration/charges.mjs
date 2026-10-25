import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {resolve, join} from 'node:path';
import {pathToFileURL, fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import assert from 'node:assert/strict';

const args = Object.fromEntries(process.argv.slice(2).map(a => {
  const at = a.indexOf('='); assert.ok(at > 2, 'Use --key=value');
  return [a.slice(2, at), a.slice(at + 1)];
}));
const root = resolve(args.repository), artifact = resolve(args.artifact), output = resolve(args.output);
assert.ok(output.startsWith('/srv/shared/code/icrustmem/rrt/tmp/page-profile/'));
await mkdir(output, {recursive: false});
const {createSession} = await import(pathToFileURL(join(root, 'rrt/bench/chat-rsx/bench/session.mjs')));
const {owner} = await import(pathToFileURL(join(root, 'rrt/bench/chat-rsx/bench/support.mjs')));
const require = createRequire(join(root, 'rrt/bench/chat-rsx/package.json'));
const {IDL} = require('@icp-sdk/core/candid');
const {Principal} = require('@icp-sdk/core/principal');
const json = x => JSON.stringify(x, (_, v) => typeof v === 'bigint' ? v.toString() : v, 2) + '\n';
const pin = async path => {const b = await readFile(path); return {path, bytes: b.length,
  sha256: createHash('sha256').update(b).digest('hex')};};

const load = (a, n = 1) => [0n, BigInt(a), BigInt(n), 0n];
const fill = (a, n = 1) => [1n, BigInt(a), BigInt(n), 0n];
const copy = (a, b, n) => [2n, BigInt(a), BigInt(n), BigInt(b)];
const init = (a, n) => [3n, BigInt(a), BigInt(n), 0n];
const stableRead = (a, n = 1) => [4n, BigInt(a), BigInt(n), 65536n];
const stableWrite = (a, n = 1) => [5n, BigInt(a), BigInt(n), 65536n];
const scalarRead = a => [6n, BigInt(a), 0n, 0n];
const scalarWrite = a => [7n, BigInt(a), 0n, 0n];
const pairs = (a, b, c) => [a, a, b, b, c, c];
const cases = [
  {name: 'heap_read_1B_4K_64K', work: pairs(load(65536), load(69632), load(131072))},
  {name: 'heap_write_1B_4K_64K', work: pairs(fill(65536), fill(69632), fill(131072))},
  {name: 'heap_read_4K_and_boundaries', work: pairs(load(65536, 4096), load(69628, 8), load(131068, 8))},
  {name: 'heap_read_then_write', work: [load(65536), load(65536), fill(65536), fill(65536), load(65536), load(65536)]},
  {name: 'heap_fill_4K', work: pairs(fill(65536, 4096), fill(69632, 4096), fill(131072, 4096))},
  {name: 'heap_copy_4K', work: pairs(copy(65536, 196608, 4096), copy(69632, 200704, 4096), copy(131072, 262144, 4096))},
  {name: 'heap_copy_identical', work: pairs(copy(65536, 65536, 4096), copy(69632, 69632, 4096), copy(131072, 131072, 4096))},
  {name: 'heap_copy_overlapping', work: pairs(copy(65536, 65537, 4096), copy(73728, 73729, 4096), copy(131072, 131073, 4096))},
  {name: 'heap_init_4K', work: pairs(init(65536, 4096), init(69632, 4096), init(131072, 4096))},
  {name: 'stable_read_first_repeat_4K_64K', warm: 65536, work: pairs(stableRead(0), stableRead(4096), stableRead(65536))},
  {name: 'stable_write_4K_64K', warm: 65536, work: pairs(stableWrite(0), stableWrite(4096), stableWrite(65536))},
  {name: 'stable_read_then_write', warm: 65536, work: [stableRead(0), stableRead(0), stableWrite(0), stableWrite(0), stableRead(0), stableRead(0)]},
  {name: 'stable_mixed_read_64K_boundary', warm: 65536, work: [stableRead(65532), stableRead(65532, 8), stableRead(65532, 8), stableRead(0), stableRead(0, 8), stableRead(0, 8)]},
  {name: 'scalar_read8_unaligned_boundaries', work: pairs(scalarRead(69628), scalarRead(73724), scalarRead(131068))},
  {name: 'scalar_write8_unaligned_boundaries', work: pairs(scalarWrite(69628), scalarWrite(73724), scalarWrite(131068))},
  {name: 'zero_length_bulk', work: pairs(copy(65536, 131072, 0), fill(196608, 0), init(262144, 0))},
  {name: 'read_lengths_zero_one_4096', work: pairs(load(65536, 0), load(65536, 1), load(65536, 4096))},
  {name: 'heap_read_above_4GiB', high: true, work: pairs(load(65536), load(4295032832n), load(4295036928n))},
  {name: 'heap_write_above_4GiB', high: true, work: pairs(fill(65536), fill(4295032832n), fill(4295036928n))},
];
const selected = args.only ? cases.filter(x => args.only.split(',').includes(x.name)) : cases;
assert.ok(selected.length > 0, 'No selected cases');
if (args.only) assert.equal(selected.length, args.only.split(',').length, 'Unknown or duplicate case');

const launch = {command: process.argv, startedAt: new Date().toISOString(),
  wasm: await pin(artifact), server: await pin(resolve(args['pocket-ic'])),
  sources: await Promise.all([fileURLToPath(import.meta.url), join(root, 'rrt/bench/chat-rsx/bench/session.mjs')].map(pin)),
  scope: 'Uninstrumented original WAT body Counter0 spans. Argument copy, heap prewarm and reply buffer are outside spans. Adjacent first/repeat pairs execute identical work; stable helper branches can differ. These are actual charged instructions, not a logical-page fee formula.'};
await writeFile(join(output, 'launch.json'), json(launch));
console.log(json(launch));
const session = await createSession({binary: resolve(args['pocket-ic']), subnets: 1});
const results = [];
try {
  const pic = session.pic;
  const subnet = (await pic.getTopology()).find(x => x.type === 'Application');
  const canisterId = await pic.createCanister({sender: owner, controllers: [owner],
    cycles: 1_000_000_000_000_000_000n, targetSubnetId: subnet.id});
  if (selected.some(x => x.high)) {
    const type = IDL.Record({canister_id: IDL.Principal,
      settings: IDL.Record({wasm_memory_limit: IDL.Opt(IDL.Nat)})});
    await pic.client.updateCall({canisterId: Principal.managementCanister(), sender: owner,
      effectivePrincipal: {canisterId}, method: 'update_settings',
      payload: new Uint8Array(IDL.encode([type], [{canister_id: canisterId,
        settings: {wasm_memory_limit: [6442450944n]}}]))});
  }
  await pic.installCode({sender: owner, canisterId, wasm: new Uint8Array(await readFile(artifact)),
    arg: new Uint8Array(), targetSubnetId: subnet.id});
  const update = (method, payload = new Uint8Array()) => pic.client.updateCall({canisterId, sender: owner, method, payload});
  if (selected.some(x => x.high)) await update('grow_high');
  await update('noop'); // One untimed no-op after committed installation, none between measured calls.
  for (const item of selected) {
    for (let entry = 0; entry < 2; entry++) {
      const data = new Uint8Array(200), view = new DataView(data.buffer);
      [BigInt(item.warm ?? 0), ...item.work.flat()].forEach((x, i) => view.setBigUint64(i * 8, x, true));
      const reply = await update('measure', data);
      assert.equal(reply.body.length, 64);
      const raw = new DataView(reply.body.buffer, reply.body.byteOffset, reply.body.byteLength);
      const values = Array.from({length: 8}, (_, i) => raw.getBigUint64(i * 8, true));
      const spans = values.slice(2);
      const row = {case: item.name, entry, work: item.work, warmHeapAddress: item.warm ?? 0,
        checksum: values[0], memoryPages: values[1], bodyInstructions: spans,
        pairedFirstMinusRepeat: [spans[0] - spans[1], spans[2] - spans[3], spans[4] - spans[5]]};
      results.push(row); console.log(json({case: row.case, entry, bodyInstructions: spans,
        pairedFirstMinusRepeat: row.pairedFirstMinusRepeat}));
    }
  }
  await writeFile(join(output, 'results.json'), json({launch, canister: canisterId.toText(), results,
    scope: 'First/repeat differences establish metering behavior for these exact uninstrumented operations; stable first/repeat takes different runtime helper paths. No runtime configuration or charged-page size is inferred solely from logical page counts.'}));
} finally {await session.shutdown();}
await writeFile(join(output, 'process.json'), json({exit: 0, finishedAt: new Date().toISOString(), results: results.length}));
