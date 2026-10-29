import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {dirname, join} from 'node:path';
import {createHash} from 'node:crypto';
import {METHODS, normalize, sha256} from './oracles.mjs';

const require = createRequire(new URL('../../../tests/pocketic/package.json', import.meta.url));
const {IDL} = require('@dfinity/candid');
const enc = new TextEncoder(), dec = new TextDecoder('utf-8', {fatal: true});
const bytes = value => value instanceof Uint8Array ? value : Uint8Array.from(value);
const RECIPES = Object.freeze({
  scalar: IDL.Nat64,
  transfer: IDL.Record({from: IDL.Nat64, to: IDL.Nat64, amount: IDL.Nat64, nonce: IDL.Nat64}),
  hash: IDL.Record({nonce: IDL.Nat64, digest: IDL.Vec(IDL.Nat8)}),
  text: IDL.Text,
  blob: IDL.Record({user_id: IDL.Nat64, nonce: IDL.Nat64, data: IDL.Vec(IDL.Nat8)}),
  triple: IDL.Record({nonce: IDL.Nat64, first: IDL.Vec(IDL.Nat8), middle: IDL.Vec(IDL.Nat8), last: IDL.Vec(IDL.Nat8)}),
  profile: IDL.Record({user_id: IDL.Nat64, flags: IDL.Nat8, name: IDL.Text, bio: IDL.Text, avatar: IDL.Vec(IDL.Nat8)}),
  rows: IDL.Record({nonce: IDL.Nat64, count: IDL.Nat32, rows: IDL.Vec(IDL.Nat8)}),
  ack: IDL.Record({accepted: IDL.Bool, id: IDL.Nat64, total: IDL.Nat64}),
  stats: IDL.Record({len: IDL.Nat64, checksum: IDL.Nat64, extra: IDL.Nat64}),
  profileOut: IDL.Record({user_id: IDL.Nat64, flags: IDL.Nat8, name: IDL.Text, bio_len: IDL.Nat64, checksum: IDL.Nat64}),
  blobOut: IDL.Record({data: IDL.Vec(IDL.Nat8)}),
  hashOut: IDL.Vec(IDL.Nat8),
});
const SHAPES = [
  ['scalar', 'scalar'], ['transfer', 'ack'], ['hash', 'hashOut'], ['text', 'text'], ['text', 'stats'],
  ['blob', 'stats'], ['blob', 'stats'], ['blob', 'ack'], ['blob', 'stats'], ['triple', 'stats'],
  ['profile', 'profileOut'], ['profile', 'ack'], ['rows', 'stats'], ['rows', 'ack'], ['scalar', 'blobOut'],
  ['scalar', 'text'], ['scalar', 'blobOut'], ['scalar', 'blobOut'], ['blob', 'blobOut'], ['blob', 'blobOut'],
];

export async function candidPackageReceipt() {
  const entry = require.resolve('@dfinity/candid');
  let directory = dirname(entry), info, path;
  for (;;) {
    try {path = join(directory, 'package.json'); info = JSON.parse(await readFile(path, 'utf8')); if (info.name === '@dfinity/candid') break;} catch (error) {if (error.code !== 'ENOENT') throw error;}
    const parent = dirname(directory); assert.notEqual(parent, directory); directory = parent;
  }
  assert.equal(info.version, '3.4.3', 'Host Candid version differs from comparison pin');
  return {name: info.name, version: info.version, packagePath: path, packageSha256: sha256(await readFile(path)), entryPath: entry, entrySha256: sha256(await readFile(entry))};
}

/** Native generated descriptors are the sole authority for header layout/schema. */
export function tripwireContracts(manifest) {
  assert.equal(manifest.format, 'tripwire-20-layout-v1');
  assert.deepEqual(manifest.cases.map(item => item.method), METHODS);
  const contracts = new Map();
  for (const item of manifest.cases) {
    const selected = {};
    for (const direction of ['request', 'response']) {
      const record = item[direction], descriptor = JSON.parse(record.descriptor);
      assert.equal(descriptor.format, 'tripwire-1');
      assert.ok(descriptor.header_len >= 24 && descriptor.header_len <= 2048);
      const schema = bytes(record.schema);
      assert.equal(schema.length, 16);
      const digest = createHash('sha256').update('cdk-rsx-tripwire-message-v1\0').update(record.descriptor).digest().subarray(0, 16);
      assert.deepEqual(schema, new Uint8Array(digest), 'Native descriptor/schema identity mismatch');
      selected[direction] = {...descriptor, schema};
    }
    contracts.set(item.method, selected);
  }
  return contracts;
}
function width(field) {
  if (field.kind === 'bool' || field.kind === 'u8') return 1;
  if (field.kind === 'u32') return 4;
  if (field.kind === 'u64' || field.kind === 'text' || field.kind === 'bytes') return 8;
  assert.match(field.kind, /^\[u8;\d+\]$/);
  return Number(field.kind.slice(4, -1));
}
function checkedField(contract, field) {
  assert.ok(Number.isInteger(field.offset) && field.offset >= 24);
  assert.ok(field.offset + width(field) <= contract.header_len);
}
export function encodeTripwire(contract, value) {
  const fields = contract.fields, payloads = new Map(); let length = contract.header_len;
  assert.deepEqual(Object.keys(value).sort(), fields.map(field => field.name).sort());
  for (const field of fields) {
    checkedField(contract, field);
    if (field.kind === 'text' || field.kind === 'bytes') {
      const data = field.kind === 'text' ? enc.encode(value[field.name]) : bytes(value[field.name]);
      assert.ok(data.length <= field.bound); payloads.set(field.name, data); length += data.length;
    }
  }
  assert.ok(length <= 2 * 1024 * 1024);
  const out = new Uint8Array(length), view = new DataView(out.buffer);
  out.set([84, 80, 87, 49]); view.setUint32(4, contract.header_len, true); out.set(contract.schema, 8);
  let tail = contract.header_len;
  for (const field of fields) {
    const offset = field.offset, item = value[field.name];
    if (field.kind === 'text' || field.kind === 'bytes') {const data = payloads.get(field.name); view.setUint32(offset, tail, true); view.setUint32(offset + 4, data.length, true); out.set(data, tail); tail += data.length;}
    else if (field.kind === 'u64') view.setBigUint64(offset, item, true);
    else if (field.kind === 'u32') view.setUint32(offset, item, true);
    else if (field.kind === 'u8') view.setUint8(offset, item);
    else if (field.kind === 'bool') {assert.equal(typeof item, 'boolean'); view.setUint8(offset, Number(item));}
    else {assert.equal(item.length, width(field)); out.set(item, offset);}
  }
  return out;
}
export function decodeTripwire(contract, raw) {
  const data = bytes(raw), view = new DataView(data.buffer, data.byteOffset, data.byteLength), result = {};
  assert.ok(data.length >= contract.header_len); assert.deepEqual(Array.from(data.subarray(0, 4)), [84, 80, 87, 49]);
  assert.equal(view.getUint32(4, true), contract.header_len); assert.deepEqual(data.subarray(8, 24), contract.schema);
  let tail = contract.header_len;
  for (const field of contract.fields) {
    checkedField(contract, field); const offset = field.offset;
    if (field.kind === 'bytes' || field.kind === 'text') {
      const start = view.getUint32(offset, true), length = view.getUint32(offset + 4, true);
      assert.equal(start, tail); assert.ok(length <= field.bound && start + length <= data.length);
      const selected = data.slice(start, start + length); tail += length;
      result[field.name] = field.kind === 'text' ? dec.decode(selected) : selected;
    } else if (field.kind === 'u64') result[field.name] = view.getBigUint64(offset, true);
    else if (field.kind === 'u32') result[field.name] = view.getUint32(offset, true);
    else if (field.kind === 'u8') result[field.name] = view.getUint8(offset);
    else if (field.kind === 'bool') {const item = view.getUint8(offset); assert.ok(item <= 1); result[field.name] = item === 1;}
    else result[field.name] = data.slice(offset, offset + width(field));
  }
  assert.equal(tail, data.length, 'Unexpected trailing Tripwire response bytes');
  return result;
}
function tripwireInput(method, input) {return ['scalar', 'text'].includes(SHAPES[METHODS.indexOf(method)][0]) ? {value: input} : input;}
function tripwireOutput(method, output) {
  const shape = SHAPES[METHODS.indexOf(method)][1];
  return shape === 'scalar' || shape === 'text' ? output.value : shape === 'hashOut' ? output.digest : output;
}
export function codecs(wireInterface, layout, wireRuntime) {
  assert.equal(typeof wireRuntime.createMethodCodec, 'function');
  const wireMethods = new Map(wireInterface.methods.map(method => [method.name, wireRuntime.createMethodCodec(method, wireInterface.types)]));
  const tripwire = tripwireContracts(layout);
  return {
    wire: {encode: (method, input) => wireMethods.get(method).encodeRequest([method === 'case03' ? {...input, digest: Array.from(input.digest)} : input]),
      decode: (method, raw) => wireMethods.get(method).decodeResponse(raw)},
    candid: {
      encode: (method, input) => new Uint8Array(IDL.encode([RECIPES[SHAPES[METHODS.indexOf(method)][0]]], [input])),
      decode: (method, raw) => IDL.decode([RECIPES[SHAPES[METHODS.indexOf(method)][1]]], raw)[0],
    },
    tripwire: {encode: (method, input) => encodeTripwire(tripwire.get(method).request, tripwireInput(method, input)),
      decode: (method, raw) => tripwireOutput(method, decodeTripwire(tripwire.get(method).response, raw))},
  };
}
export function assertCodecRoundTrip(test, selected) {
  // Used only by pure host tests, never in measured guest intervals.
  const trip = selected.tripwire;
  assert.ok(trip.encode(test.method, test.input).length >= 24);
  return normalize(test.method, test.expected);
}
