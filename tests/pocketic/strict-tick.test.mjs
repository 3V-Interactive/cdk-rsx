import assert from 'node:assert/strict';
import {test} from 'node:test';
import {installSingleSubmissionTick} from './strict-tick.mjs';
import {instanceOptions} from './session.mjs';

function mockPic(responses) {
  const calls = [];
  const pic = {client: {instancePath: '/instances/0', assertInstanceNotDeleted() {}, serverClient: {
    processingTimeoutMs: 1000,
    async request(input) {
      calls.push(input);
      const reply = responses.shift();
      if (reply instanceof Error) throw reply;
      assert.ok(reply, 'Unexpected request');
      return {status: reply[0], json: async () => reply[1]};
    },
  }}};
  return {pic, calls};
}

test('an accepted async tick polls only GET, including after a transient result-read error', async () => {
  const {pic, calls} = mockPic([[202, {state_label: 'state', op_id: 'operation'}], new Error('temporary read error'),
    [404, {message: 'not ready'}], [200, null]]);
  installSingleSubmissionTick(pic, () => {}, async () => {});
  await pic.client.tick();
  assert.deepEqual(calls.map(call => call.method), ['POST', 'GET', 'GET', 'GET']);
  assert.ok(calls.slice(1).every(call => call.path === '/read_graph/state/operation'));
});

test('an ambiguous tick submission fails instead of replaying the mutation', async () => {
  const {pic, calls} = mockPic([new Error('connection closed')]);
  installSingleSubmissionTick(pic);
  await assert.rejects(pic.client.tick(), /connection closed/);
  assert.equal(calls.length, 1);
});

test('a completed NoOutput tick is accepted without a second POST', async () => {
  const {pic, calls} = mockPic([[200, null]]);
  installSingleSubmissionTick(pic);
  await pic.client.tick();
  assert.equal(calls.length, 1);
});

test('a tick can finish after two host minutes without replaying its submission', async t => {
  const {pic, calls} = mockPic([[202, {state_label: 'state', op_id: 'operation'}],
    [404, {message: 'not ready'}], [200, null]]);
  pic.client.serverClient.processingTimeoutMs = instanceOptions(1).processingTimeoutMs;
  let now = 0;
  t.mock.method(Date, 'now', () => now);
  installSingleSubmissionTick(pic, () => {}, async () => {now += 150_000});
  await pic.client.tick();
  assert.equal(now, 150_000);
  assert.deepEqual(calls.map(call => call.method), ['POST', 'GET', 'GET']);
});

test('expiry still fails an accepted tick without a second submission', async t => {
  const {pic, calls} = mockPic([[202, {state_label: 'state', op_id: 'operation'}],
    [404, {message: 'not ready'}]]);
  pic.client.serverClient.processingTimeoutMs = instanceOptions(1).processingTimeoutMs;
  let now = 0;
  t.mock.method(Date, 'now', () => now);
  installSingleSubmissionTick(pic, () => {}, async () => {now += pic.client.serverClient.processingTimeoutMs});
  await assert.rejects(pic.client.tick(), /timed out; operation was not resubmitted/);
  assert.deepEqual(calls.map(call => call.method), ['POST', 'GET']);
});

