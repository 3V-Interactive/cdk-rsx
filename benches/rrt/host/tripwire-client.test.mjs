import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {contract, decodeTripwire, encodeTripwire, headerCodec, ingressCodec, principal, outputCodec} from '../support/tripwire-client.mjs';

function metadata(name, fixed_len, fields) {
  const descriptor = JSON.stringify({format: 'tripwire-compact-1', name, fixed_len, fields});
  const schema = createHash('sha256').update('cdk-rsx-tripwire-compact-message-v1\0').update(descriptor).digest().subarray(0, 16);
  return {descriptor, schema};
}
const scalar = (name, kind, offset) => ({name, kind, offset,
  bound: kind.startsWith('[u8;') ? Number(kind.slice(4, -1)) : {bool: 1, u8: 1, u16: 2, u32: 4, u64: 8}[kind]});
const variable = (name, kind, boundary_offset, bound) => ({name, kind, boundary_offset, bound});

test('compact fields match reference bytes and use the exact child source length', () => {
  const layout = contract(metadata('Mixed', 11, [
    variable('label', 'text', 0, 6), scalar('number', 'u16', 4),
    variable('body', 'bytes', 6, 4), scalar('ready', 'bool', 10), variable('tail', 'bytes', null, 3),
  ]));
  const value = {label: 'é', number: 0x1234, body: Uint8Array.of(0, 255, 17), ready: true, tail: Uint8Array.of(9)};
  const expected = Uint8Array.of(2, 0, 0, 0, 0x34, 0x12, 5, 0, 0, 0, 1, 0xc3, 0xa9, 0, 255, 17, 9);
  assert.deepEqual(encodeTripwire(layout, value), expected);
  const parent = Uint8Array.from([99, ...expected, 88, 77, 66, 55]);
  assert.deepEqual(decodeTripwire(layout, parent.subarray(1, 1 + expected.length)), value);
  assert.throws(() => decodeTripwire(layout, parent.subarray(1)));
  assert.throws(() => decodeTripwire(layout, expected.subarray(0, 10)));
  for (const [offset, end] of [[0, 6], [0, 7], [6, 1], [6, 7], [6, 0xffffffff]]) {
    const invalid = expected.slice();
    new DataView(invalid.buffer).setUint32(offset, end, true);
    assert.throws(() => decodeTripwire(layout, invalid));
  }
  const invalidText = expected.slice(); invalidText[11] = 255;
  assert.throws(() => decodeTripwire(layout, invalidText));
  const invalidBool = expected.slice(); invalidBool[10] = 2;
  assert.throws(() => decodeTripwire(layout, invalidBool));
});

test('empty messages and fixed replies transmit only their fields', () => {
  const empty = contract(metadata('Empty', 0, []));
  assert.deepEqual(encodeTripwire(empty, {}), new Uint8Array());
  assert.deepEqual(decodeTripwire(empty, new Uint8Array()), {});
  assert.throws(() => decodeTripwire(empty, Uint8Array.of(0)));
  const ready = contract(metadata('Ready', 1, [scalar('ready', 'bool', 0)]));
  assert.deepEqual(encodeTripwire(ready, {ready: true}), Uint8Array.of(1));
  assert.deepEqual(decodeTripwire(ready, Uint8Array.of(0)), {ready: false});
  assert.throws(() => decodeTripwire(ready, Uint8Array.of(0, 0)));
});

test('native metadata checks its compact identity and complete compiled slots', () => {
  const record = metadata('Body', 0, [variable('body', 'bytes', null, 3)]);
  const layout = contract(record);
  assert.deepEqual(encodeTripwire(layout, {body: Uint8Array.of(1, 2, 3)}), Uint8Array.of(1, 2, 3));
  assert.throws(() => encodeTripwire(layout, {body: Uint8Array.of(1, 2, 3, 4)}));
  assert.throws(() => decodeTripwire(layout, Uint8Array.of(1, 2, 3, 4)));
  assert.throws(() => contract({...record, schema: new Uint8Array(16)}));
  assert.throws(() => contract(metadata('WrongSize', 1, [])));
  assert.throws(() => contract(metadata('WrongSlot', 1, [scalar('kind', 'u8', 1)])));
  assert.throws(() => contract(metadata('TailSlot', 4, [variable('body', 'bytes', 0, 3)])));
});

function ingressManifest() {
  return {
    format: 'fourcans-tripwire-ingress-v1',
    request: metadata('StartPacket', 103, [
      scalar('workflow', 'u8', 0), variable('run', 'bytes', 1, 2097152), variable('job', 'bytes', 5, 2097152),
      scalar('left', '[u8;30]', 9), scalar('right', '[u8;30]', 39), scalar('child', '[u8;30]', 69),
      variable('units', 'bytes', 99, 2097152), variable('delay_millis', 'bytes', null, 2097152),
    ]),
    response: metadata('AdmissionPacket', 2, [
      scalar('accepted', 'bool', 0), variable('receipt', 'bytes', null, 2097152), scalar('problem', 'u8', 1),
    ]),
    workflows: ['Local', 'Parallel', 'Sequence', 'Scheduled', 'Child', 'Fanout', 'Relay'],
    problems: ['Busy', 'PayloadTooLarge', 'Missing', 'Pending', 'StaleKey', 'NotBlocked', 'UnsafeRetry', 'InvalidEvent', 'DefinitionChanged', 'PendingCalls', 'PendingAddress'],
  };
}

test('Fourcans ingress retains padded principals and arbitrary width natural values', () => {
  const manifest = ingressManifest(), codec = ingressCodec(manifest);
  const input = {
    run: (1n << 256n) - 1n, job: 0n, units: 256n, delayMillis: 1n << 520n,
    left: new Uint8Array(29).fill(7), right: Uint8Array.of(8), child: new Uint8Array(),
  };
  const encoded = codec.encode({tag: 'Fanout'}, input);
  const expected = new Uint8Array(103 + 32 + 2 + 66), view = new DataView(expected.buffer);
  expected[0] = 5; view.setUint32(1, 32, true); view.setUint32(5, 32, true);
  expected.set(principal(input.left), 9); expected.set(principal(input.right), 39); expected.set(principal(input.child), 69);
  view.setUint32(99, 34, true); expected.fill(255, 103, 135); expected[136] = 1; expected[202] = 1;
  assert.deepEqual(encoded, expected);
  const decoded = decodeTripwire(contract(manifest.request), encoded);
  assert.equal(decoded.run.length, 32); assert.equal(decoded.job.length, 0); assert.equal(decoded.delay_millis.length, 66);
  assert.deepEqual(decoded.right, Uint8Array.from([1, 8, ...new Uint8Array(28)]));
  assert.throws(() => codec.encode({tag: 'Fanout'}, {...input, run: -1n}));
  const receipt = Uint8Array.from([3, ...new Uint8Array(64), 1]);
  assert.deepEqual(codec.decode(encodeTripwire(contract(manifest.response), {accepted: true, receipt, problem: 0})), {tag: 'ok', value: (1n << 520n) + 3n});
  assert.deepEqual(codec.decode(encodeTripwire(contract(manifest.response), {accepted: false, receipt: new Uint8Array(), problem: 8})), {tag: 'err', value: {tag: 'DefinitionChanged', value: null}});
});

test('Rechain header client matches the compact record hash input', () => {
  const record = metadata('RecordHeaderMessage', 219, [
    scalar('format', 'u16', 0), scalar('source', '[u8;30]', 2), scalar('genesis', '[u8;32]', 32),
    scalar('chain', 'u8', 64), scalar('index', 'u64', 65), scalar('has_parent', 'bool', 73),
    scalar('parent', '[u8;32]', 74), scalar('committed_at_ns', 'u64', 106), scalar('schema_id', '[u8;32]', 114),
    scalar('record_hook_id', '[u8;32]', 146), scalar('read_hook_id', '[u8;32]', 178),
    scalar('commitment', 'u8', 210), scalar('blinding_epoch', 'u64', 211), variable('read_policy', 'bytes', null, 4096),
  ]);
  const value = {format: 3, read_policy: [0, 255, 17], context: {
    source: Uint8Array.of(8), genesis: new Uint8Array(32).fill(7), chain: 2, index: 0xffffffffffffffffn,
    phash: {some: new Uint8Array(32).fill(6)}, committed_at_ns: 123n, blinding_epoch: 987n,
    contract: {schema_id: new Uint8Array(32).fill(5), record_hook_id: new Uint8Array(32).fill(4), read_hook_id: new Uint8Array(32).fill(3), commitment: {tag: 'Blinded'}},
  }};
  const expected = new Uint8Array(222), view = new DataView(expected.buffer);
  view.setUint16(0, 3, true); expected.set(principal(value.context.source), 2); expected.fill(7, 32, 64); expected[64] = 2;
  view.setBigUint64(65, 0xffffffffffffffffn, true); expected[73] = 1; expected.fill(6, 74, 106); view.setBigUint64(106, 123n, true);
  expected.fill(5, 114, 146); expected.fill(4, 146, 178); expected.fill(3, 178, 210); expected[210] = 1;
  view.setBigUint64(211, 987n, true); expected.set([0, 255, 17], 219);
  assert.deepEqual(headerCodec(record)(value), expected);
});

function outputManifest() {
  return {format: 'fourcans-tripwire-output-v1',
    observe: metadata('ObserveOutputMessage', 1, [scalar('has_metrics', 'bool', 0), variable('output', 'bytes', null, 1_000_046)]),
    dispatch: metadata('DispatchOutputMessage', 1, [scalar('has_metrics', 'bool', 0), variable('output', 'bytes', null, 1_000_046)]),
    without_metrics: metadata('OutputWithoutMetricsMessage', 1, [scalar('caller_len', 'u8', 0), variable('tail', 'bytes', null, 1_000_029)]),
    with_metrics: metadata('OutputWithMetricsMessage', 17, [scalar('caller_len', 'u8', 0), scalar('instructions', 'u64', 1), scalar('elapsed_nanos', 'u64', 9), variable('tail', 'bytes', null, 1_000_029)]),
  };
}
test('output variants preserve principal0..29 and all metric u64 extremes', () => {
  const selected = outputCodec(outputManifest());
  for (const kind of ['observe', 'dispatch']) for (let width = 0; width <= 29; width++) {
    const caller = Uint8Array.from({length: width}, (_, i) => i * 17 & 255), value = Uint8Array.of(0, 127, 255);
    for (const metrics of [null, {instructions: 0n, elapsed_nanos: 0n}, {instructions: 0xffffffffffffffffn, elapsed_nanos: 0xffffffffffffffffn}]) {
      const input = {caller, value, metrics}, encoded = selected.encode(kind, input);
      assert.equal(encoded.length, 2 + width + value.length + (metrics === null ? 0 : 16));
      assert.deepEqual(selected.decode(kind, encoded), input);
    }
  }
  assert.deepEqual(selected.encode('observe', {caller: [], value: [], metrics: null}), Uint8Array.of(0, 0));
  assert.deepEqual(selected.encode('observe', {caller: [], value: [], metrics: {instructions: 0n, elapsed_nanos: 0n}}), Uint8Array.from([1, ...new Uint8Array(17)]));
  assert.throws(() => selected.encode('observe', {caller: [], value: [], metrics: {instructions: -1n, elapsed_nanos: 0n}}));
});
test('output variants reject unknown tags, truncated fixed bodies and overlong tails', () => {
  const selected = outputCodec(outputManifest());
  for (const raw of [[], [2], [255, 0], [0], [0, 30], [0, 1], [1, ...new Uint8Array(16)]]) {
    assert.throws(() => selected.decode('observe', Uint8Array.from(raw)));
  }
  const huge = new Uint8Array(1_000_003); huge[0] = 0; huge[1] = 0;
  assert.throws(() => selected.decode('observe', huge));
});
