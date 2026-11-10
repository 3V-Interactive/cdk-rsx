import assert from 'node:assert/strict';

export const variant = (tag, value = null) => ({tag, value});
export const some = value => ({some: value});
export function expectVariant(value, tag) {
  assert.equal(value?.tag, tag, `Expected Wire variant ${tag}`);
  return value.value;
}

// Fixed negative test vector for the internal Reactor protocol, not a public
// unframed endpoint: RECEIVE_METHOD_ID=0x52544301, Batch{version:1,segments:[]}.
// Keep its bytes tied to cdk-rsx-reactor/src/wire.rs and its shared framed codec.
export async function assertReactorUnauthorized(pic, canisterId, sender) {
  const payload = Uint8Array.of(73, 87, 1, 67, 84, 82, 0, 0, 0, 0, 0, 1, 0);
  const response = await pic.client.updateCall({canisterId, sender, method: 'reactor_receive', payload});
  // Response direction=1, Acknowledgement::Rejected=1, Rejection::Unauthorized=0.
  const expected = payload.slice();
  expected[10] = 1;
  expected[11] = 1;
  assert.deepEqual(Uint8Array.from(response.body), expected);
}
