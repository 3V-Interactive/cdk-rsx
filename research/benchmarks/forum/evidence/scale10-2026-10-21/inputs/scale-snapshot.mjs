// Host-only fixed IC management protocol. No application or PocketIC API changes.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {performance} from 'node:perf_hooks';
import {IDL,Principal} from './measurement/client.mjs';

const blob=IDL.Vec(IDL.Nat8),canister=IDL.Record({canister_id:IDL.Principal});
const snapshot=IDL.Record({id:blob,taken_at_timestamp:IDL.Nat64,total_size:IDL.Nat64});
const schemas={
 stop_canister:[canister,[]],start_canister:[canister,[]],
 take_canister_snapshot:[IDL.Record({canister_id:IDL.Principal,replace_snapshot:IDL.Opt(blob),uninstall_code:IDL.Opt(IDL.Bool),sender_canister_version:IDL.Opt(IDL.Nat64)}),[snapshot]],
 load_canister_snapshot:[IDL.Record({canister_id:IDL.Principal,snapshot_id:blob,sender_canister_version:IDL.Opt(IDL.Nat64)}),[]],
 delete_canister_snapshot:[IDL.Record({canister_id:IDL.Principal,snapshot_id:blob}),[]],
 list_canister_snapshots:[canister,[IDL.Vec(snapshot)]],
};
const sha=b=>createHash('sha256').update(b).digest('hex');
export function snapshotManager(session,canisterId,sender,{record=async()=>{}}={}) {
 let subnet;
 async function call(method,fields={}) {
  assert.equal(session.captureBusy,false,'Snapshot calls must remain outside business captures');
  subnet??=await session.pic.getCanisterSubnetId(canisterId);assert.ok(subnet);
  const [request,response]=schemas[method],arg=IDL.encode([request],[{canister_id:canisterId,...fields}]);
  const entry={method,started:new Date().toISOString(),requestSha256:sha(arg)},start=performance.now();
  try {
   const raw=await session.pic.updateCall({canisterId:Principal.managementCanister(),targetSubnetId:subnet,sender,method,arg});
   entry.responseBase64=Buffer.from(raw).toString('base64');entry.responseSha256=sha(Buffer.from(raw));
   const decoded=IDL.decode(response,raw);entry.status='PASS';return decoded[0];
  }catch(error){entry.status='FAIL';entry.error=String(error.stack??error);throw error}
  finally{entry.hostMillis=performance.now()-start;await record(entry)}
 }
 return {
  async take() {
   await call('stop_canister');
   try {
    const taken=await call('take_canister_snapshot',{replace_snapshot:[],uninstall_code:[false],sender_canister_version:[]});
    const listed=await call('list_canister_snapshots');assert.equal(listed.length,1);assert.deepEqual(listed[0],taken);
    return taken;
   }finally{await call('start_canister')}
  },
  async restore(taken) {
   await call('stop_canister');
   try {await call('load_canister_snapshot',{snapshot_id:taken.id,sender_canister_version:[]})}
   finally{await call('start_canister')}
  },
  async remove(taken) {
   await call('delete_canister_snapshot',{snapshot_id:taken.id});
   assert.deepEqual(await call('list_canister_snapshots'),[]);
  },
 };
}
