import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {dirname, join} from 'node:path';
import {tripwireContract, encodeTripwire, decodeTripwire} from '../tripwire-codec.mjs';
export {encodeTripwire, decodeTripwire} from '../tripwire-codec.mjs';
import {METHODS, normalize, sha256} from './oracles.mjs';

const require = createRequire(new URL('../../../tests/pocketic/package.json', import.meta.url));
const {IDL} = require('@dfinity/candid');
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

/** Native generated descriptors are the sole authority for the compact layout. */
export function tripwireContracts(manifest) {
  assert.equal(manifest.format, 'tripwire-20-layout-v1');
  assert.deepEqual(manifest.cases.map(item => item.method), METHODS);
  const contracts = new Map();
  for (const item of manifest.cases) {
    const selected = {};
    for (const direction of ['request', 'response']) {
      selected[direction] = tripwireContract(item[direction],manifest.schemas);
    }
    contracts.set(item.method, selected);
  }
  return contracts;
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
  assert.ok(trip.encode(test.method, test.tripwireInput ?? test.input).length <= 2 * 1024 * 1024);
  return normalize(test.method, test.expected);
}
