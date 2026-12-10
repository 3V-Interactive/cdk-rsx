import assert from 'node:assert/strict';
import test from 'node:test';
import {createMethodCodec} from '../pocketic/wire-runtime.mjs';
import {createWireActor, decodeWireResponse, encodeWireArgs, encodeWireInit} from '../pocketic/wire-client.mjs';

const unit = {k: 'unit'}, u8 = {k: 'u', bits: 8}, u64 = {k: 'u', bits: 64};
const tuple = (...items) => ({k: 'tuple', items});
const sparse = (...items) => ({k: 'extension-tuple', items, extensions: []});
function method(name, request, response, mode = 'update', limits = {}) {
  return {name, request: sparse(...(request.k === 'unit' ? [] : request.items)),
    response: sparse(response), mode, requestBytes: 1024, responseBytes: 1024,
    requestAllocation: 4096, responseAllocation: 4096, requestNodes: 1024, responseNodes: 1024,
    requestDepth: 32, responseDepth: 32, ...limits};
}
function iface(methods, types = {}, constructor = null) {
  return {format: 'cdk-rsx-wire-v1', encoding: 'postcard', types, methods, constructor};
}

test('requests and replies use sparse roots with logical arguments and values', () => {
  const schema = iface([method('zero', unit, u64), method('pair', tuple(u8, u64), tuple(u8, u64))]);
  assert.deepEqual(encodeWireArgs(schema, 'zero', []), Uint8Array.of(0));
  assert.deepEqual(encodeWireArgs(schema, 'pair', [7, 300n]), Uint8Array.of(7, 172, 2, 0));
  assert.equal(decodeWireResponse(schema, 'zero', Uint8Array.of(172, 2, 0)), 300n);
  assert.deepEqual(decodeWireResponse(schema, 'pair', Uint8Array.of(7, 172, 2, 0)), [7, 300n]);
  assert.throws(() => encodeWireArgs(schema, 'zero', [null]));
  assert.throws(() => encodeWireArgs(schema, 'pair', [7]));
  assert.throws(() => decodeWireResponse(schema, 'zero', Uint8Array.of(0, 0, 0)));
  assert.throws(() => encodeWireArgs(schema, 'missing', []), /Unknown Wire method/);
});

test('schema-directed host conversions preserve records, principal identities and ordinary byte values', () => {
  const record = {k: 'record', fields: [
    {name: '__proto__', value: {k: 'principal'}},
    {name: 'body', value: {k: 'list', item: u8}},
    {name: 'raw', value: {k: 'bytes'}},
    {name: 'route', value: {k: 'option', item: {k: 'result', ok: {k: 'enum', variants: [
      {name: 'Peer', id: 0, value: tuple({k: 'principal'}, {k: 'ref', name: 'Alias'})},
    ]}, err: {k: 'text'}}}},
  ]};
  const schema = iface([method('roundtrip', tuple({k: 'ref', name: 'Record'}), {k: 'ref', name: 'Record'})],
    {Record: record, Alias: {k: 'newtype', item: {k: 'principal'}}});
  const principal = {toUint8Array: () => Uint8Array.of(4, 1)};
  const value = Object.fromEntries([
    ['__proto__', principal], ['body', Uint8Array.of(9, 10)], ['raw', Uint8Array.of(3, 5)],
    ['route', {some: {ok: {tag: 'Peer', value: [principal, principal]}}}],
  ]);
  const codec = createMethodCodec(schema.methods[0], schema.types);
  const raw = codec.decodeRequest(encodeWireArgs(schema, 'roundtrip', [value]))[0];
  assert.equal(Object.getPrototypeOf(raw), null);
  const decoded = decodeWireResponse(schema, 'roundtrip', codec.encodeResponse(raw));
  assert.equal(Object.getPrototypeOf(decoded), Object.prototype);
  assert.ok(Object.hasOwn(decoded, '__proto__'));
  assert.deepEqual(decoded.__proto__, Uint8Array.of(4, 1));
  assert.deepEqual(decoded.body, Uint8Array.of(9, 10));
  assert.deepEqual(decoded.raw, Uint8Array.of(3, 5));
  assert.deepEqual(decoded.route.some.ok.value, [Uint8Array.of(4, 1), Uint8Array.of(4, 1)]);
  assert.throws(() => encodeWireArgs(schema, 'roundtrip', [{...value, unexpected: 0}]));
  assert.throws(() => encodeWireArgs(schema, 'roundtrip', [{...value, raw: principal}]));
  assert.throws(() => encodeWireArgs(schema, 'roundtrip', [{...value, ['__proto__']: new Uint8Array(30)}]));
});

test('constructor uses the root argument tuple and bounded requests', () => {
  const constructor = {request: sparse(tuple(u8, u8, u8, u8, u8, u8)), requestBytes: 7,
    requestAllocation: 64, requestNodes: 8, requestDepth: 3};
  assert.deepEqual(encodeWireInit(iface([], {}, constructor), [1, 2, 3, 4, 5, 6]),
    Uint8Array.of(1, 2, 3, 4, 5, 6, 0));
  assert.throws(() => encodeWireInit(iface([], {}, constructor), [1, 2, 3, 4, 5]));
  assert.deepEqual(encodeWireInit(iface([]), []), new Uint8Array());
  assert.throws(() => encodeWireInit(iface([]), [0]), /no constructor arguments/);
  const limited = iface([method('tiny', tuple({k: 'bytes'}), unit, 'update', {requestBytes: 2})]);
  assert.throws(() => encodeWireArgs(limited, 'tiny', [Uint8Array.of(1, 2)]));
});

test('actor routes modes, sender changes and raw errors without an IDL dependency', async () => {
  const methods = [method('read', unit, u64, 'query'), method('nested', unit, u64, 'composite_query'),
    method('write', tuple(u64), u64)];
  const schema = iface(methods), calls = [], anonymous = Symbol('anonymous'), canisterId = Symbol('canister');
  const failure = new Error('replica rejected');
  const pic = {
    async queryCall({sender = anonymous, ...request}) {
      calls.push({mode: 'query', sender, ...request});
      return Uint8Array.of(12, 0);
    },
    async updateCall(request) {
      calls.push({mode: 'update', ...request});
      if (request.arg[0] === 0) throw failure;
      return request.arg;
    },
  };
  const actor = createWireActor({pic, canisterId, interface: schema});
  assert.equal(await actor.read(), 12n);
  assert.equal(calls[0].sender, anonymous);
  assert.equal(calls[0].canisterId, canisterId);
  assert.equal(await actor.nested(), 12n);
  const sender = Symbol('sender');
  actor.setPrincipal(sender);
  assert.equal(await actor.write(300n), 300n);
  assert.equal(calls.at(-1).mode, 'update');
  assert.equal(calls.at(-1).sender, sender);
  assert.deepEqual(calls.at(-1).arg, Uint8Array.of(172, 2, 0));
  await assert.rejects(actor.write(0n), error => error === failure);
});
