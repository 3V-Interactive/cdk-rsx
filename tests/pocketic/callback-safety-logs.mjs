// Add read-only IC log evidence to the frozen callback runner/artifact.
// The original runner remains byte-identical to its canonical source receipt.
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
  if(request.method==='state'||request.method==='workflow') {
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
  await import('./callback-safety.mjs');
} catch(error) {
  runnerFailed=true;
  throw error;
} finally {
  PocketIc.prototype.queryCall=originalQuery;
  try {
    const logs=[...records.values()];
    const expected=['intentional real Reactor finalization callback trap','intentional real native mapper callback trap','intentional real handler callback trap'];
    const counts=Object.fromEntries(expected.map(message=>[message,logs.filter(row=>row.text.includes(message)).length]));
    await writeFile(join(output,'callback-trap-logs.json'),JSON.stringify({
      counts,logs,collector_sha256:createHash('sha256').update(await readFile(import.meta.filename)).digest('hex'),
      scope:'Read-only IC management fetch_canister_logs after ordinary query observations; exact artifact identity is bound by adjacent actual-ic.json',
    },null,2)+'\n');
    assert.equal(counts[expected[0]],1,'real Reactor callback trap ran once');
    assert.equal(counts[expected[1]],1,'real native mapper callback trap ran once');
    assert.equal(counts[expected[2]],2,'both real handler callback traps ran');
    console.log('IC canister logs prove all four intentional awaited callback trap branches executed');
  } catch(error) {
    if(!runnerFailed) throw error;
    console.error('Callback log collection failed after runner failure:',error);
  }
}
