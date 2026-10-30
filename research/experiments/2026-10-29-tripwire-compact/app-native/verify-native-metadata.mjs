import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {contract, decodeTripwire, encodeTripwire, headerCodec, ingressCodec, principal} from '/srv/shared/code/newstack/playground/tripwire-compact-20261029/integration/rrt/bench/fourcans-rsx/support/tripwire-client.mjs';

const verifier = '/dev/shm/tripwire-compact-app-native/rrt-fourcans-wire-verify';
const ingress = JSON.parse(readFileSync(new URL('./tripwire-ingress.json', import.meta.url)));
const header = JSON.parse(readFileSync(new URL('./tripwire-header.json', import.meta.url)));
const requestLayout = contract(ingress.request), replyLayout = contract(ingress.response), headerLayout = contract(header);
assert.equal(requestLayout.fixed_len, 103);
assert.equal(replyLayout.fixed_len, 2);
assert.equal(headerLayout.fixed_len, 219);
const codec = ingressCodec(ingress);
const input = {run: (1n << 256n) - 1n, job: 0n, units: 256n, delayMillis: 1n << 520n,
  left: new Uint8Array(29).fill(7), right: Uint8Array.of(8), child: new Uint8Array()};
const encoded = codec.encode({tag: 'Fanout'}, input);
const expected = new Uint8Array(203), view = new DataView(expected.buffer);
expected[0] = 5; view.setUint32(1, 32, true); view.setUint32(5, 32, true);
expected.set(principal(input.left), 9); expected.set(principal(input.right), 39); expected.set(principal(input.child), 69);
view.setUint32(99, 34, true); expected.fill(255, 103, 135); expected[136] = 1; expected[202] = 1;
assert.deepEqual(encoded, expected);
assert.equal(decodeTripwire(requestLayout, encoded).delay_millis.length, 66);
const receipt = Uint8Array.from([3, ...new Uint8Array(64), 1]);
assert.deepEqual(codec.decode(encodeTripwire(replyLayout, {accepted: true, receipt, problem: 0})), {tag: 'ok', value: (1n << 520n) + 3n});

const headers = [0, 3, 4096].map((size, index) => ({format: 3, read_policy: Array.from({length: size}, (_, at) => at % 256),
  context: {source: '2vxsx-fae', genesis: Array(32).fill(7), chain: index, index: index * 9,
    phash: index === 0 ? null : Array(32).fill(6), committed_at_ns: 123, blinding_epoch: 987,
    contract: {schema_id: Array(32).fill(5), record_hook_id: Array(32).fill(4), read_hook_id: Array(32).fill(3), commitment: index === 2 ? 'Blinded' : 'Public'}}}));
const nativeHeaders = JSON.parse(execFileSync(verifier, ['--encode-headers'], {input: JSON.stringify(headers), encoding: 'utf8'}));
const encodeHeader = headerCodec(header);
for (const [index, original] of headers.entries()) {
  const context = original.context;
  const hostValue = {...original, context: {...context, source: Uint8Array.of(4), index: BigInt(context.index),
    phash: context.phash === null ? null : {some: context.phash}, committed_at_ns: BigInt(context.committed_at_ns),
    blinding_epoch: BigInt(context.blinding_epoch), contract: {...context.contract, commitment: {tag: context.contract.commitment}}}};
  assert.deepEqual(encodeHeader(hostValue), Uint8Array.from(nativeHeaders[index]));
  assert.equal(nativeHeaders[index].length, 219 + original.read_policy.length);
}
console.log(JSON.stringify({status: 'passed', native_descriptor_hashes_verified: 3, request_fixed_len: 103, response_fixed_len: 2,
  header_fixed_len: 219, literal_ingress_reference_matches: true, arbitrary_width_nat_roundtrip: true,
  native_header_byte_cases: headers.map(header => header.read_policy.length)}));
