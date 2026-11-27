// Actual optional table/index integrity, mixed stable ownership and checked KEEP.
import assert from 'node:assert/strict';
import {mkdir, readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {isAbsolute, join, relative, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';

const option = name => process.argv.find(value => value.startsWith(`--${name}=`))?.slice(name.length + 3);
const required = name => {const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value);};
const source = resolve(option('source-root') ?? fileURLToPath(new URL('../../', import.meta.url)));
const output = required('output'), binary = required('pocket-ic');
const within = relative(join(source, 'tests/tmp'), output);
assert.ok(within && !within.startsWith('..') && !isAbsolute(within), 'Select a fresh output inside factory tests/tmp');
const load = name => import(pathToFileURL(join(source, name)));
const {verifyBuild} = await load('tests/pocketic/verify-build.mjs');
const {createWireActor, encodeWireInit} = await load('tests/pocketic/wire-client.mjs');
const {createSession, traceCall, inspectCanister, PINNED_POCKET_IC_SHA256} = await load('benches/minima-graph/measurement.mjs');
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const json = (_, value) => typeof value === 'bigint' ? value.toString() : value;
const save = (name, value) => writeFile(join(output, name), JSON.stringify(value, json, 2) + '\n', {flag: 'wx'});
const row = (a, b, score, name) => ({a: BigInt(a), b: BigInt(b), score: BigInt(score), name: BigInt(name)});
const compare = (a, b) => a < b ? -1 : a > b ? 1 : 0;
const byId = (a, b) => compare(a[0], b[0]);
const byPair = (a, b) => compare(a[0], b[0]) || compare(a[1], b[1]);
const checks = [], failures = [], measurements = [], artifacts = {}, migrations = [], installQuotaRetries = [];
const variants = ['native', 'mixed', 'manual-native'].filter(name => option(name));
assert.ok(variants.length, 'Supply --native and/or --mixed (optional manual control companions)');
const count = Number(option('rows') ?? 32);
assert.ok(Number.isInteger(count) && count >= 2 && count <= 1024);
const pass = name => {checks.push(name); console.log(name);};
await mkdir(output, {recursive: false});

async function artifact(name) {
  const stem = required(name), {manifest, filesChecked} = await verifyBuild(stem + '.manifest.json');
  assert.equal(manifest.format, 'cdk-rsx-typed-root-artifacts-v1');
  assert.equal(manifest.package, 'ashroot-probe-canister');
  assert.equal(manifest.sourceUnchangedDuringBuild, true);
  assert.equal(manifest.canonicalBuild.runtime, 'typed-root');
  assert.equal(manifest.canonicalBuild.target, 'wasm64-unknown-unknown');
  const wasm = await readFile(stem + '.wasm');
  assert.equal(sha(wasm), manifest.wasmSha256, `${name}: prepared hash differs`);
  const raw = await readFile(stem + '.raw.wasm').catch(error => error.code === 'ENOENT' ? null : Promise.reject(error));
  const inspection = JSON.parse(await readFile(stem + '.inspect.json', 'utf8'));
  const iface = JSON.parse(await readFile(stem + '.wire.json', 'utf8'));
  assert.deepEqual(iface.constructor.request, {k: 'extension-tuple', items: [{k: 'unit'}], extensions: [], projected: true});
  const methods = new Map(iface.methods.map(method => [method.name, method.mode]));
  for (const name of ['seed', 'insert', 'replace', 'remove', 'clear', 'trap_after_change']) assert.equal(methods.get(name), 'update');
  assert.equal(methods.get('snapshot'), 'query');
  assert.equal(methods.get('version'), 'query');
  const gzip = gzipSync(wasm, {mtime: 0});
  return {stem, manifest, filesChecked, wasm, iface, gzip,
    size: {prepared: wasm.length, raw: raw?.length ?? null, gzip: gzip.length,
      operators: inspection.operators, simdOperators: inspection.simd_operators,
      codeSectionBytes: null, codeSectionScope: 'Not exported by canonical inspection; no handwritten Wasm parser used.'}};
}

function initial(rows = count) {
  const maps = Array.from({length: 4}, () => new Map());
  for (let id = 1n; id <= BigInt(rows); id++) {
    maps[0].set(id, row(20n + id % 70n, id % 7n, id % 97n, id));
    maps[1].set(10_000n + id, row(id, 0, id * 3n, 10_000n + id));
    maps[2].set(20_000n + id, row(id, 10_000n + id, id * 5n, 20_000n + id));
    maps[3].set(30_000n + id, row(20_000n + id, 0, id * 7n, 30_000n + id));
  }
  return maps;
}

function expected(maps, version = 1) {
  const [people, cars, passes, locks] = maps.map(map => [...map.entries()].sort(byId));
  return {people, cars, passes, locks,
    scores: people.map(([id, value]) => [value.score, id]).sort((a, b) => compare(b[0], a[0]) || compare(a[1], b[1])),
    names: people.map(([id, value]) => [value.name, id]).sort(byPair),
    countries: people.map(([id, value]) => [[value.b, value.score], id]).sort((a, b) => compare(a[0][0], b[0][0]) || compare(a[0][1], b[0][1]) || compare(a[1], b[1])),
    ages: version >= 2 ? people.map(([id, value]) => [value.a, id]).sort(byPair) : [],
    car_owners: cars.map(([id, value]) => [value.a, id]).sort(byPair),
    pass_owners: passes.map(([id, value]) => [value.a, id]).sort(byPair),
    pass_cars: passes.map(([id, value]) => [value.b, id]).sort(byPair),
    lock_passes: locks.map(([id, value]) => [value.a, id]).sort(byPair)};
}

async function rejected(name, pattern, operation) {
  let message;
  try {await operation();} catch (error) {message = String(error);}
  assert.ok(message, `${name}: unexpectedly succeeded`);
  assert.match(message, pattern, `${name}: rejected for a different reason`);
  failures.push({name, message});
}

let session;
async function withInstallQuota(label, operation) {
  for (let attempt = 0; ; attempt++) {
    try {return await operation();} catch (error) {
      if (!String(error).includes('CanisterInstallCodeRateLimited') || attempt >= 3) throw error;
      // Normal scheduler rounds repay install-code debit. Keep the subnet's
      // limits unchanged and retry only this exact, temporary platform refusal.
      installQuotaRetries.push({label, attempt: attempt + 1, schedulerRounds: 100, error: String(error)});
      await session.pic.tick(100);
    }
  }
}
try {
  for (const variant of variants) {
    artifacts[variant] = await artifact(variant);
    for (const suffix of ['reject', 'restore-trap', 'v2', 'v2-engine', 'v2-unique-age', 'v2-restore-trap', 'v2-engine-restore-trap']) if (option(`${variant}-${suffix}`)) {
      const name = `${variant}-${suffix}`;
      artifacts[name] = await artifact(name);
      assert.deepEqual(artifacts[name].iface, artifacts[variant].iface, `${name}: exact same public protocol required`);
    }
  }
  await save('inputs.json', {count, variants, loaderEnvironment: {
    ldLibraryPathPresent: Object.hasOwn(process.env, 'LD_LIBRARY_PATH'),
    ldPreloadPresent: Object.hasOwn(process.env, 'LD_PRELOAD')},
    scope: 'Earlier committed seed; exact complete snapshots and stable-image comparisons; body counters separate from whole traced executions.'});
  session = await createSession({outputDir: output, binaryPath: binary});
  assert.equal(session.receipt.binarySha256, PINNED_POCKET_IC_SHA256);
  for (const variant of variants) {
    const normal = artifacts[variant], maps = initial();
    const id = await session.pic.createCanister({cycles: 100_000_000_000_000n});
    await session.pic.installCode({canisterId: id, wasm: normal.gzip, arg: encodeWireInit(normal.iface, [])});
    let app = createWireActor({pic: session.pic, canisterId: id, interface: normal.iface});
    assert.equal(await app.version(), 1n, 'Normal/control artifact must be frozen V1');
    let ordinal = 0;
    const capture = async (label, invoke) => {
      const measured = await traceCall(session, {canisterId: id, label: `${variant}.${String(ordinal++).padStart(3, '0')}.${label}`, invoke, expectedCalls: 1});
      assert.equal(measured.summary.missingExecutionRows, 0);
      measurements.push({variant, label, result: measured.value,
        bodyInstructions: measured.value?.body_instructions ?? null,
        instructions: measured.summary.groups.replicated.instructions,
        includedPageInstructions: measured.summary.groups.replicated.pageAccessInstructions,
        memoryCoverage: measured.summary.memoryDetailsComplete,
        accounting: measured.summary.groups,
        attempts: measured.summary.rows,
        cycleDebit: measured.metadata.cycleDebit, trace: measured.tracePath,
        scope: 'Actual complete physical updates plus distinct in-body counter; page charges already included; no harness subtraction.'});
      return measured.value;
    };
    const assertCurrent = async () => assert.deepEqual(await app.snapshot(), expected(maps));
    const stableImage = async () => Buffer.from(await session.pic.getStableMemory(id));
    const assertUnchanged = async (label, code, invoke) => {
      const before = await app.snapshot(), stable = await stableImage();
      const result = await capture(label, invoke);
      assert.equal(result.code, code, label);
      assert.equal(result.changed, 0n, label);
      assert.deepEqual(await app.snapshot(), before, label);
      assert.deepEqual(await stableImage(), stable, label);
      await assertCurrent();
    };
    const success = async (label, changed, invoke, update) => {
      const result = await capture(label, invoke);
      assert.equal(result.code, 0, label);
      assert.equal(result.changed, BigInt(changed), label);
      update?.();
      await assertCurrent();
    };
    await capture('seed', () => app.seed(count));
    await assertCurrent();
    const seededStable = await stableImage();
    for (let i = 0; i < 3; i++) await assertCurrent();
    assert.deepEqual(await stableImage(), seededStable);
    pass(`${variant}: primary rows and every secondary/reverse index match an independent oracle; repeated queries preserve stable bytes`);

    await assertUnchanged('duplicate-primary', 1, () => app.insert(0, 1n, maps[0].get(1n)));
    await assertUnchanged('unique-conflict', 3, () => app.insert(0, 900_001n, row(31, 2, 5, 2)));
    await assertUnchanged('missing-parent', 4, () => app.insert(1, 900_002n, row(999_999, 0, 5, 900_002)));
    await assertUnchanged('missing-replace', 2, () => app.replace(0, 900_003n, row(31, 2, 5, 900_003)));
    await assertUnchanged('replace-unique-conflict', 3, () => app.replace(0, 1n, {...maps[0].get(1n), name: 2n}));
    await assertUnchanged('replace-missing-parent', 4, () => app.replace(1, 10_001n, {...maps[1].get(10_001n), a: 999_999n}));
    pass(`${variant}: expected primary, unique and foreign-key failures leave all rows/indexes/stable bytes unchanged`);

    await success('replace-unchanged-projections', 1, () => app.replace(0, 1n, maps[0].get(1n)));
    let next = {...maps[0].get(1n), score: 123_456n};
    await success('replace-score', 1, () => app.replace(0, 1n, next), () => maps[0].set(1n, next));
    next = {...maps[0].get(1n), b: 99n, name: 777_777n};
    await success('replace-country-name', 1, () => app.replace(0, 1n, next), () => maps[0].set(1n, next));
    const car = {...maps[1].get(10_001n), a: 2n};
    await success('move-foreign-reference', 1, () => app.replace(1, 10_001n, car), () => maps[1].set(10_001n, car));
    const resetCar = {...car, a: 1n};
    await success('restore-foreign-reference', 1, () => app.replace(1, 10_001n, resetCar), () => maps[1].set(10_001n, resetCar));
    pass(`${variant}: ordinary replacements maintain exactly changed indexes and moving foreign keys updates both reverse neighborhoods`);

    const beforeTrap = await app.snapshot(), stableBeforeTrap = await stableImage();
    await rejected(`${variant}: update rollback`, /intentional Ashroot three-engine update rollback/, () => app.trap_after_change());
    assert.deepEqual(await app.snapshot(), beforeTrap);
    assert.deepEqual(await stableImage(), stableBeforeTrap);
    const upgrade = image => withInstallQuota(`${variant}: KEEP ${image.manifest.wasmSha256}`, () => session.pic.upgradeCanister({canisterId: id, wasm: image.gzip,
      arg: encodeWireInit(image.iface, []),
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}}));
    await upgrade(normal);
    app = createWireActor({pic: session.pic, canisterId: id, interface: normal.iface});
    await assertCurrent();
    assert.deepEqual(await stableImage(), stableBeforeTrap);
    if (artifacts[`${variant}-reject`]) {
      await rejected(`${variant}: wrong contract`, /root catalog rejected/, () => upgrade(artifacts[`${variant}-reject`]));
      await assertCurrent();
      assert.deepEqual(await stableImage(), stableBeforeTrap);
    }
    if (artifacts[`${variant}-restore-trap`]) {
      await rejected(`${variant}: restore rollback`, /intentional Ashroot three-engine update rollback/, () => upgrade(artifacts[`${variant}-restore-trap`]));
      await assertCurrent();
      assert.deepEqual(await stableImage(), stableBeforeTrap);
    }
    pass(`${variant}: update traps and populated KEEP preserve the complete rows/indexes and stable image`);

    const limits = [10_000, 100_000, 4_000_000];
    await assertUnchanged('nested-restrict', 5, () => app.remove(0, 1n, ...limits));
    await success('remove-restriction', 1, () => app.remove(3, 30_001n, ...limits), () => maps[3].delete(30_001n));
    await assertUnchanged('cascade-row-bound', 6, () => app.remove(0, 1n, 2, 100_000, 4_000_000));
    await assertUnchanged('cascade-edge-bound', 6, () => app.remove(0, 1n, 10_000, 1, 4_000_000));
    await assertUnchanged('cascade-byte-bound', 6, () => app.remove(0, 1n, 10_000, 100_000, 1));
    await success('diamond-cascade', 3, () => app.remove(0, 1n, ...limits), () => {
      maps[0].delete(1n); maps[1].delete(10_001n); maps[2].delete(20_001n);
    });
    await assertUnchanged('remove-missing', 2, () => app.remove(0, 1n, ...limits));
    pass(`${variant}: nested restrictions preflight before mutation, all work bounds refuse unchanged, diamond cascades delete each row exactly once`);

    await assertUnchanged('clear-row-bound', 6, () => app.clear(1, 100_000, 4_000_000));
    const left = maps.reduce((sum, map) => sum + map.size, 0);
    await success('clear-domain', left, () => app.clear(...limits), () => maps.forEach(map => map.clear()));
    await capture('seed-after-clear', () => app.seed(count));
    const rebuilt = initial();
    for (let i = 0; i < maps.length; i++) maps[i] = rebuilt[i];
    await assertCurrent();
    await upgrade(normal);
    app = createWireActor({pic: session.pic, canisterId: id, interface: normal.iface});
    await assertCurrent();
    pass(`${variant}: complete-domain clear, fresh repopulation and a second populated KEEP remain writable and coherent`);
    await save(`${variant}-snapshot.json`, await app.snapshot());
    await save(`${variant}-resources.json`, await inspectCanister(session, id, {label: `${variant}-final`}));
    if (artifacts[`${variant}-reject`]) {
      const different = artifacts[`${variant}-reject`];
      const fresh = await session.pic.createCanister({cycles: 100_000_000_000_000n});
      await session.pic.installCode({canisterId: fresh, wasm: different.gzip, arg: encodeWireInit(different.iface, [])});
      const freshApp = createWireActor({pic: session.pic, canisterId: fresh, interface: different.iface});
      await freshApp.seed(count);
      assert.deepEqual(await freshApp.snapshot(), expected(initial()));
      pass(`${variant}: deliberately different interpretation is valid on a fresh installation`);
    }

    // Use independent earlier-populated source canisters for changed-schema
    // evidence; none of these runs is relabelled as the ordinary cost cohort.
    const freshSource = async (rows = count) => {
      const canister = await session.pic.createCanister({cycles: 100_000_000_000_000n});
      await session.pic.installCode({canisterId: canister, wasm: normal.gzip, arg: encodeWireInit(normal.iface, [])});
      const sourceApp = createWireActor({pic: session.pic, canisterId: canister, interface: normal.iface});
      await sourceApp.seed(rows);
      assert.equal(await sourceApp.version(), 1n);
      assert.deepEqual(await sourceApp.snapshot(), expected(initial(rows)));
      return {canister, sourceApp};
    };
    const changeImage = (canister, image) => withInstallQuota(`${variant}: migration ${image.manifest.wasmSha256}`, () => session.pic.upgradeCanister({canisterId: canister,
      wasm: image.gzip, arg: encodeWireInit(image.iface, []),
      upgradeModeOptions: {skip_pre_upgrade: [], wasm_memory_persistence: [{keep: null}]}}));
    for (const suffix of ['v2', 'v2-engine']) {
      const target = artifacts[`${variant}-${suffix}`];
      if (!target) continue;
      assert.ok(!variant.startsWith('manual'), 'Manual controls do not declare Ashroot migrations');
      if (suffix === 'v2-engine') assert.equal(variant, 'mixed', 'Engine-switch predecessor is mixed V1');
      const {canister, sourceApp} = await freshSource();
      const current = initial();
      const sourceStable = Buffer.from(await session.pic.getStableMemory(canister));
      const trapped = artifacts[`${variant}-${suffix}-restore-trap`];
      if (trapped) {
        await rejected(`${variant}: ${suffix} late conversion rollback`, /intentional Ashroot three-engine update rollback/, () => changeImage(canister, trapped));
        assert.equal(await sourceApp.version(), 1n);
        assert.deepEqual(await sourceApp.snapshot(), expected(current));
        assert.deepEqual(Buffer.from(await session.pic.getStableMemory(canister)), sourceStable);
      }
      await changeImage(canister, target);
      let converted = createWireActor({pic: session.pic, canisterId: canister, interface: target.iface});
      assert.equal(await converted.version(), 2n);
      assert.deepEqual(await converted.snapshot(), expected(current, 2));
      const targetStable = Buffer.from(await session.pic.getStableMemory(canister));
      for (let attempt = 0; attempt < 3; attempt++) assert.deepEqual(await converted.snapshot(), expected(current, 2));
      assert.deepEqual(Buffer.from(await session.pic.getStableMemory(canister)), targetStable);
      await rejected(`${variant}: ${suffix} rejects undeclared downgrade`, /root catalog rejected/, () => changeImage(canister, normal));
      assert.equal(await converted.version(), 2n);
      assert.deepEqual(await converted.snapshot(), expected(current, 2));
      await changeImage(canister, target);
      converted = createWireActor({pic: session.pic, canisterId: canister, interface: target.iface});
      assert.deepEqual(await converted.snapshot(), expected(current, 2));
      const personId = 900_000n;
      const person = row(90, 3, 98_000, 999_000), car = row(personId, 0, 98_001, 800_000), permit = row(personId, 800_000, 98_002, 810_000);
      for (const [table, key, value] of [[0, personId, person], [1, 800_000n, car], [2, 810_000n, permit]]) {
        const reply = await converted.insert(table, key, value);
        assert.equal(reply.code, 0);
        current[table].set(key, value);
      }
      assert.deepEqual(await converted.snapshot(), expected(current, 2));
      const cascade = await converted.remove(0, personId, 10_000, 100_000, 4_000_000);
      assert.equal(cascade.code, 0);
      assert.equal(cascade.changed, 3n);
      current[0].delete(personId); current[1].delete(800_000n); current[2].delete(810_000n);
      assert.deepEqual(await converted.snapshot(), expected(current, 2));
      const result = {variant, target: suffix, rows: count, sourceHash: normal.manifest.wasmSha256,
        targetHash: target.manifest.wasmSha256, sourceVersion: 1, targetVersion: 2,
        preserved: 'All primary IDs, row fields and foreign facts',
        rebuilt: 'All indexes, including the added age projection',
        engineSwitch: suffix === 'v2-engine' ? 'People Nyxus→Hylix; Cars Hylix→Minima; Passes Minima→Nyxus; Locks stays Hylix' : null,
        lateConversionRollback: trapped ? 'PASS' : 'NOT_RUN: no companion supplied',
        queryPurity: 'PASS', repeatedKeep: 'PASS', freshIndexedWritesAndCascade: 'PASS', downgradeRejection: 'PASS'};
      migrations.push(result);
      await save(`${variant}-${suffix}-migration.json`, result);
      pass(`${variant}: ${suffix} changed-schema KEEP preserves every row/reference, rebuilds age/index data and supports fresh work`);
    }
    const conflicting = artifacts[`${variant}-v2-unique-age`];
    if (conflicting) {
      const rows = Math.max(128, count);
      const {canister, sourceApp} = await freshSource(rows);
      const stable = Buffer.from(await session.pic.getStableMemory(canister));
      await rejected(`${variant}: target uniqueness rejects populated conversion`, /Ashroot migration map failed \(source table 0, target table 0\): Unique \{ index: 3 \}/, () => changeImage(canister, conflicting));
      assert.equal(await sourceApp.version(), 1n);
      assert.deepEqual(await sourceApp.snapshot(), expected(initial(rows)));
      assert.deepEqual(Buffer.from(await session.pic.getStableMemory(canister)), stable);
      const fresh = await session.pic.createCanister({cycles: 100_000_000_000_000n});
      await session.pic.installCode({canisterId: fresh, wasm: conflicting.gzip, arg: encodeWireInit(conflicting.iface, [])});
      const freshApp = createWireActor({pic: session.pic, canisterId: fresh, interface: conflicting.iface});
      await freshApp.seed(2);
      assert.equal(await freshApp.version(), 2n);
      assert.deepEqual(await freshApp.snapshot(), expected(initial(2), 2));
      migrations.push({variant, target: 'v2-unique-age', rows, rejection: 'PASS: duplicate age after target preflight/conversion',
        sourceRowsAndStableImage: 'PASS', targetFreshInstallation: 'PASS'});
      pass(`${variant}: incompatible new uniqueness rejects conversion with complete rollback; the target works on valid fresh data`);
    }
  }
  await save('result.json', {status: 'PASS', checks, failures, measurements, migrations, installQuotaRetries,
    artifacts: Object.fromEntries(Object.entries(artifacts).map(([name, artifact]) => [name, {
      wasmSha256: artifact.manifest.wasmSha256, features: artifact.manifest.features,
      size: artifact.size, filesChecked: artifact.filesChecked, commit: artifact.manifest.commit,
    }])),
    qualification: {native: variants.includes('native'), mixed: variants.includes('mixed'),
      wrongContracts: variants.filter(name => artifacts[`${name}-reject`]),
      restorationRollback: variants.filter(name => artifacts[`${name}-restore-trap`]),
      twoImageMigration: migrations.length ? migrations : 'NOT_RUN: no explicit migration artifact companions supplied'},
    scope: 'Exact fixture operations; whole calls and in-body counters kept separate. No mainnet throughput or unmeasured family claim.',
    runnerSha256: sha(await readFile(fileURLToPath(import.meta.url)))});
} catch (error) {
  await save('failure.json', {checks, failures, measurements, migrations, installQuotaRetries, error: String(error.stack ?? error)});
  throw error;
} finally {
  if (session) await session.shutdown();
}
