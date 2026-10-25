// Complete application lifecycle gate; exact heavy graph behavior, not a throughput comparison.
import assert from 'node:assert/strict';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {pathToFileURL,fileURLToPath} from 'node:url';
import {join, resolve, relative} from 'node:path';
import {createHash} from 'node:crypto';
const option = (name, fallback) => process.argv.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3) ?? fallback;
const required = name => { const value = option(name); assert.ok(value, `Missing --${name}=...`); return resolve(value) };
const main = resolve(option('source-root', fileURLToPath(new URL('../../',import.meta.url))));
const artifact = required('artifact');
const output = required('output');
const within = relative(join(main, 'rrt/tmp'), output);
assert.ok(within && !within.startsWith('..') && !within.startsWith('/'));
process.env.TAKT_BUILD_DIR = artifact;
const imported = relative => import(pathToFileURL(join(main, relative)));
const {verifyBuild} = await imported('tests/pocketic/verify-build.mjs');
const {manifest, filesChecked} = await verifyBuild(join(artifact, 'manifest.json'));
assert.equal(manifest.format, 'rrt-typed-root-artifacts-v1');
assert.equal(manifest.sourceUnchangedDuringBuild, true);
const {selectBlockVerifier} = await imported('rrt/bench/fourcans-rsx/support/run-io.mjs');
await selectBlockVerifier(manifest);
const {createSession} = await imported('tests/pocketic/session.mjs');
const {group, heavyKinds, upgrade, drive, drained, variant, some, args, snapshot, json} = await imported('rrt/bench/fourcans-rsx/bench/support.mjs');
const {load} = await imported('rrt/bench/fourcans-rsx/bench/load.mjs');
const {getBlocks} = await imported('rrt/bench/fourcans-rsx/support/rechain-client.mjs');
const checks = {};
const durable = row => ({admitted: row.admitted, rejected: row.rejected, queuedRequests: row.queuedRequests, reclaimPending: row.reclaimPending, pending: row.pending, eventWaits: row.eventWaits, counts: row.counts, total: row.total, lastCaller: row.lastCaller, fingerprints: row.fingerprints, retryBytesMatch: row.retryBytesMatch, workflow: row.workflow, transport: row.transport, metrics: row.metrics});
await mkdir(output, {recursive: false});
const session = await createSession({stateDirectory: join(main, 'rrt/tmp/pocketic-state'), binary: manifest.server.path, subnets: 1});
try {
 const pic = session.pic; console.log(JSON.stringify({owned_instance:pic.client.instancePath}));
 const cells = await group(pic, {canisters:4,batchItems:1024,budget:500_000_000n,concurrency:4096,callbacks:40});
 const first = await load(pic,cells,{ingressPerRound:60,arrivalRounds:1,roundMillis:600,maxRounds:200,selectedKinds:heavyKinds});
 assert.ok(first.rows.every(drained)); assert.equal(first.receipts.length,60);
 assert.ok(first.receipts.every(receipt => receipt.reply?.tag === 'ok'));
 const blocks = await Promise.all(cells.map(cell => getBlocks(cell.actor,[{start:0n,length:20n}])));
 checks.heavy_graphs_and_typed_block_bytes = true;
 for (const cell of cells) await upgrade(pic,cell);
 const after = await Promise.all(cells.map(cell=>cell.actor.state()));
 assert.deepEqual(after.map(durable),first.rows.map(durable));
 for (let i=0;i<cells.length;i++) assert.deepEqual(await getBlocks(cells[i].actor,[{start:0n,length:20n}]),blocks[i]);
 checks.drained_composed_root_keep_preserves_history_replay_counters_peers_and_metrics = true;
 const second = await load(pic,cells,{ingressPerRound:60,arrivalRounds:1,roundMillis:600,maxRounds:200,selectedKinds:heavyKinds});
 assert.ok(second.rows.every(drained)); assert.ok(second.receipts.every(receipt=>receipt.reply?.tag==='ok'));
 assert.equal(second.rows.reduce((a,b)=>a+b.admitted,0n),120n);
 assert.equal(second.rows.reduce((a,b)=>a+b.workflow.admitted,0n),128n);
 checks.fresh_heavy_work_after_keep = true;
 const admission = await cells[0].actor.start(variant('Scheduled'),args(cells,0,999,{delayMillis:60_000n}));
 assert.equal(admission.tag,'ok'); const receipt = admission.value;
 let before;
 for(let round=0;round<20;round++){ before=await snapshot(cells[0],'Scheduled',receipt); if(before)break; await pic.tick(1); }
 assert.ok(before);
 let rejection;
 try {await upgrade(pic,cells[0]);} catch(error){rejection=String(error);}
 assert.ok(rejection?.includes('requires full business and transport drain'),rejection);
 assert.deepEqual(await snapshot(cells[0],'Scheduled',receipt),before);
 checks.pending_work_keep_rejected_without_refresh_or_state_loss = true;
 const tail = await drive(pic,cells,rows=>rows.every(drained),{roundMillis:600,maxRounds:200});
 assert.ok(tail.finished);
 await upgrade(pic,cells[0]);
 const final = await cells[0].actor.state();
 assert.deepEqual(durable(final),durable(tail.rows[0]));
 checks.original_wait_continues_then_drained_keep_succeeds = true;
 await writeFile(join(output,'result.json'),JSON.stringify({checks,wasm_sha256:manifest.wasmSha256,filesChecked,first_rounds:first.rounds,second_rounds:second.rounds,wait_tail_rounds:tail.rounds,rejection,final:tail.rows,script_sha256:createHash('sha256').update(await readFile(import.meta.filename)).digest('hex')},json,2)+'\n');
 console.log(JSON.stringify(checks));
} catch(error) {
 await writeFile(join(output,'failure.json'), JSON.stringify({checks,error:String(error.stack??error),wasm_sha256:manifest.wasmSha256},null,2)+'\n');
 throw error;
} finally {await session.shutdown();}
