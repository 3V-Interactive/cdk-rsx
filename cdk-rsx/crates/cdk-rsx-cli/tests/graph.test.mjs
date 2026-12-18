import assert from 'node:assert/strict';
import {test} from 'node:test';
import {graphCalls} from '../assets/graph.mjs';

function fixture(t) {
  let value = 0;
  const pic = {
    queryCall: t.mock.fn(async () => Uint8Array.of(value)),
    updateCall: t.mock.fn(async ({arg}) => {
      const previous = value;
      value = arg[0];
      return Uint8Array.of(previous);
    }),
  };
  const method = (mode, methodName) => ({
    mode, methodName, encodeRequest: args => Uint8Array.from(args), decodeResponse: bytes => bytes[0],
  });
  const image = {wire: {read: method('query', 'read'), set: method('update', 'set')}};
  const report = {};
  const {callAs, observeGraph, finishGraph} = graphCalls(pic, 'canister', report);
  const set = n => callAs('controller', image, 'set', n);
  const scratch = [];
  const path = {
    actions: [[7]],
    async project() {
      scratch[0] = await callAs('reader', image, 'read');
      return scratch;
    },
    async step([n]) {
      return {kind: 'commit', reply: [await set(n)]};
    },
  };
  return {pic, image, report, set, path, observeGraph, finishGraph};
}

test('records decoded replies and snapshots the initial state and each subsequent read', async t => {
  const {pic, path, report, observeGraph, finishGraph} = fixture(t);
  path.actions.push([3]);
  await observeGraph(path);
  finishGraph();
  assert.equal(report.phase, 'observation');
  assert.equal(report.comparison, 'not-run');
  assert.equal(pic.queryCall.mock.callCount(), 3);
  assert.deepEqual(report.graph, {initial: [0], steps: [
    {action: [7], kind: 'commit', reply: [0], after: [7]},
    {action: [3], kind: 'commit', reply: [7], after: [3]},
  ]});
});

// Match the errors emitted by @dfinity/pic. The scenario catches the
// rejection and attempts to record it as a particular graph outcome.
const rejection = code =>
  `Canister call failed: fault. Reject code: CanisterError. Error code: ${code}. Certified: true`;

function failedStep(set, kind) {
  return async ([n]) => {
    await assert.rejects(set(n));
    return {kind, reply: []};
  };
}

for (const code of ['CanisterCalledTrap', 'CanisterTrapped']) {
  test(`accepts an explicit ${code} and reads back the state`, async t => {
    const {pic, set, path, report, observeGraph, finishGraph} = fixture(t);
    pic.updateCall.mock.mockImplementation(async () => { throw new Error(rejection(code)); });
    await observeGraph({...path, step: failedStep(set, 'trap')});
    finishGraph();
    assert.deepEqual(report.graph.steps, [{action: [7], kind: 'trap', reply: [], after: [0]}]);
  });
}

for (const [name, message] of [
  ['a client timeout', 'PocketIC did not complete the update call within 100 rounds'],
  ['an ordinary reject quoting the trap code', rejection('CanisterTrapped') +
    '. Reject code: CanisterReject. Error code: CanisterRejectedMessage. Certified: true'],
]) {
  test(`a trap claim fails for ${name}`, async t => {
    const {pic, set, path, report, observeGraph} = fixture(t);
    pic.updateCall.mock.mockImplementation(async () => { throw new Error(message); });
    await assert.rejects(observeGraph({...path, step: failedStep(set, 'trap')}), /explicit canister trap/);
    assert.equal(report.graph, undefined);
  });
}

for (const kind of ['refusal', 'trap']) {
  test(`a swallowed decoder error cannot count as a ${kind}`, async t => {
    const {image, set, path, report, observeGraph} = fixture(t);
    image.wire.set.decodeResponse = () => { throw new Error(rejection('CanisterCalledTrap')); };
    await assert.rejects(observeGraph({...path, step: failedStep(set, kind)}), /decoded reply/);
    assert.equal(report.graph, undefined);
  });
}

test('rejects an update before observing the initial state', async t => {
  const {set, path, observeGraph} = fixture(t);
  await set(1);
  await assert.rejects(observeGraph(path), /start at installation/);
});

test('requires a generated query for each projection', async t => {
  const {path, observeGraph} = fixture(t);
  let first = true;
  await assert.rejects(observeGraph({...path, async project() {
    if (!first) return [7];
    first = false;
    return path.project();
  }}), /generated queries only/);
});

test('rejects a projection that updates the owner before reading', async t => {
  const {set, path, observeGraph} = fixture(t);
  await assert.rejects(observeGraph({...path, async project() {
    await set(0);
    return path.project();
  }}), /generated queries only/);
});

test('rejects a step that returns while the update is pending', async t => {
  const {pic, set, path, observeGraph} = fixture(t);
  const response = Promise.withResolvers();
  pic.updateCall.mock.mockImplementation(() => response.promise);
  let pending;
  try {
    await assert.rejects(observeGraph({...path, step([n]) {
      pending = set(n);
      return {kind: 'commit', reply: [0]};
    }}), /one generated update/);
  } finally {
    response.resolve(Uint8Array.of(0));
    await pending;
  }
});

test('rejects an extra update in a single action', async t => {
  const {set, path, observeGraph} = fixture(t);
  await assert.rejects(observeGraph({...path, async step(action) {
    await set(1);
    return path.step(action);
  }}), /one generated update/);
});

test('rejects an update after the final observation', async t => {
  const {set, path, observeGraph, finishGraph} = fixture(t);
  await observeGraph(path);
  await set(1);
  assert.throws(finishGraph, /outside the graph/);
});
