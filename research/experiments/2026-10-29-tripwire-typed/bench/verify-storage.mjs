import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parseLayout,encodeUpload,decodeAck,pattern} from '/srv/shared/code/newstack/playground/tripwire-typed-20261029/bench/bench/protocols/tripwire-storage/codec.mjs';
import {encodeTripwire,decodeTripwire} from '/srv/shared/code/newstack/playground/tripwire-typed-20261029/bench/bench/protocols/tripwire-codec.mjs';
const layout=parseLayout(JSON.parse(await readFile('/dev/shm/tripwire-typed-bench-20261029/layouts/storage.json','utf8')));
for(const length of [0,32,4096,32768,262144,1048576]) {
 const value={request_id:0xffff_ffff_ffff_ffffn,user_id:42n,body:pattern(length,17)};
 assert.deepEqual(decodeTripwire(layout.request,encodeUpload(layout,value)),value);
 const reply={accepted:true,request_id:value.request_id,len:BigInt(length)};
 assert.deepEqual(decodeAck(layout,encodeTripwire(layout.response,reply)),reply);
}
console.log(JSON.stringify({status:'PASS',opaquePayloadSizesChecked:6}));
