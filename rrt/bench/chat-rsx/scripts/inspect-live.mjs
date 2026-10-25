// Diagnostic attachment to an existing runner-owned PocketIC instance.
// Uses picjs's request codec; only queryCall/getTime, never tick, update, create
// or deletion. The live runner remains the sole owner of time and rounds.
import {readFile, writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {encodeWireArgs, decodeWireResponse} from '../../../../cdk-rsx/ver1/tools/wire-client.mjs';
import {Principal} from '@icp-sdk/core/principal';
import {PocketIcClient} from '@dfinity/pic/dist/pocket-ic-client.js';
import {Http2Client} from '@dfinity/pic/dist/http2-client.js';
const [portPath, populationPath, interfacePath, out] = process.argv.slice(2);
const port = Number(await readFile(portPath, 'utf8'));
const population = JSON.parse(await readFile(populationPath, 'utf8'));
const definitions = JSON.parse(await readFile(resolve(interfacePath), 'utf8'));
// These JS constructors attach to an existing instance. Public create() would
// create new state, which would not be the benchmark being diagnosed.
const client = new PocketIcClient(new Http2Client(`http://127.0.0.1:${port}`, 120_000), '/instances/0');
const timeBefore = await client.getTime();
const rows = [];
for (const item of population.population.resources.rows) {
  const response = await client.queryCall({canisterId: Principal.fromText(item.canister),
    sender: Principal.fromUint8Array(Uint8Array.of(10, 1)), method: 'stats',
    payload: encodeWireArgs(definitions, 'stats', [])});
  rows.push({canister: item.canister, index: item.index, stats: decodeWireResponse(definitions, 'stats', response.body)});
}
const timeAfter = await client.getTime();
const sum = fields => rows.reduce((total, row) => total + BigInt(fields.reduce((v,k) => v[k], row.stats)), 0n);
const totals = Object.fromEntries(['admitted','completed','pending','failed','rejected'].map(k => [k, sum([k])]));
for (const group of ['scheduler', 'transport', 'workflow', 'metrics']) {
  totals[group] = Object.fromEntries(Object.keys(rows[0].stats[group]).map(k => [k, sum([group,k])]));
}
const result = {scope: 'Query-only existing-instance inspection; samples may span runner-owned rounds. No changes to Wasm, ticks, time, updates or workload.', observedAt: new Date().toISOString(), timeBefore, timeAfter, populationPath, totals, rows};
const json = (_,v) => typeof v === 'bigint' ? v.toString() : v;
await writeFile(out, JSON.stringify(result,json,2)+'\n');
console.log(JSON.stringify({out,timeBefore,timeAfter,totals},json));
