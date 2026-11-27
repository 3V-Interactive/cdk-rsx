import assert from 'node:assert/strict';

export const variant = (tag, value = null) => ({tag, value});
export const some = value => ({some: value});
export function expectVariant(value, tag) {
  assert.equal(value?.tag, tag, `Expected Wire variant ${tag}`);
  return value.value;
}

// Reactor receive for an empty v1 batch with an empty sparse extension block.
export async function assertReactorUnauthorized(pic, canisterId, sender) {
  const payload = Uint8Array.of(73, 87, 1, 67, 84, 82, 0, 0, 0, 0, 0, 1, 0, 0);
  const response = await pic.client.updateCall({canisterId, sender, method: 'reactor_receive', payload});
  // Response direction=1, Acknowledgement::Rejected=1, Rejection::Unauthorized=0.
  const expected = payload.slice();
  expected[10] = 1;
  expected[11] = 1;
  assert.deepEqual(Uint8Array.from(response.body), expected);
}
