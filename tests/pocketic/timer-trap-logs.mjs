// Read-only IC log evidence around the frozen timer runner and Wasm artifact.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve,join} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
const output=resolve(process.argv[3]);
const tools=resolve(process.argv[4]??fileURLToPath(new URL('../../',import.meta.url)));
const load=relative=>import(pathToFileURL(join(tools,relative)));
const {PocketIc}=await load('tests/pocketic/node_modules/@dfinity/pic/dist/index.js');
const {Principal}=await load('tests/pocketic/node_modules/@icp-sdk/core/lib/esm/principal/index.js');
const {IDL}=await load('tests/pocketic/node_modules/@icp-sdk/core/lib/esm/candid/index.js');
const records=new Map();
const originalQuery=PocketIc.prototype.queryCall;
PocketIc.prototype.queryCall=async function(request) {
  const response=await originalQuery.call(this,request);
  if(request.method==='timer_counts') {
    const reply=await this.client.queryCall({canisterId:Principal.managementCanister(),sender:Principal.anonymous(),
      effectivePrincipal:{canisterId:request.canisterId},method:'fetch_canister_logs',
      payload:new Uint8Array(IDL.encode([IDL.Record({canister_id:IDL.Principal})],[{canister_id:request.canisterId}]))});
    const rows=IDL.decode([IDL.Record({canister_log_records:IDL.Vec(IDL.Record({
      idx:IDL.Nat64,timestamp_nanos:IDL.Nat64,content:IDL.Vec(IDL.Nat8),
    }))})],reply.body)[0].canister_log_records;
    for(const row of rows) {
      const canister=request.canisterId.toText();
      records.set(`${canister}/${row.idx}`,{canister,index:String(row.idx),time:String(row.timestamp_nanos),
        text:new TextDecoder().decode(row.content)});
    }
  }
  return response;
};
let runnerFailed=false;
try {
  await import('./timer-cancellation.mjs');
} catch(error) {
  runnerFailed=true;
  throw error;
} finally {
  PocketIc.prototype.queryCall=originalQuery;
  try {
    const logs=[...records.values()];
    const expected='intentional one-shot timer trap before reply';
    const matching=logs.filter(row=>row.text.startsWith('[TRAP]:') && row.text.includes(expected));
    const rejected=logs.filter(row=>row.text.startsWith('[cdk-rsx-timers] timer failed (code 5):') && row.text.includes(expected));
    await writeFile(join(output,'timer-trap-logs.json'),JSON.stringify({logs,
      expected,trap_count:matching.length,terminal_rejection_count:rejected.length,
      collector_sha256:createHash('sha256').update(await readFile(import.meta.filename)).digest('hex'),
      scope:'Read-only IC management logs after timer-count observations; exact artifact identity is bound by adjacent actual-ic.json.',
    },null,2)+'\n');
    assert.equal(matching.length,1,'the intended one-shot timer future trapped exactly once');
    assert.equal(rejected.length,1,'the SDK received its terminal rejection exactly once');
    assert.match(matching[0].text,/poll_all/,'trap must come from polling the future');
    assert.match(matching[0].text,/timer_executor/,'trap must run in the SDK timer executor');
    console.log('IC canister log proves the intended timer future trapped during timer_executor polling');
  } catch(error) {
    if(!runnerFailed) throw error;
    console.error('Timer log collection failed after runner failure:',error);
  }
}
