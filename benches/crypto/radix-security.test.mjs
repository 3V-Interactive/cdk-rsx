import assert from 'node:assert/strict';
import {mkdir, mkdtemp, readFile, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {secp256k1, schnorr} from '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js';
import {createMethodCodec} from '../../tests/pocketic/wire-runtime.mjs';
import {encodeWireArgs} from '../../tests/pocketic/wire-client.mjs';
import {sha} from './artifacts.mjs';
import {FIELD, ORDER} from './schnorr-wire-vectors.mjs';
import {parameters, recordIdentity, workspaceShape} from './radix-vectors.mjs';
import {statementTerms, reconstructColumns, createProofOracle} from './radix-proof-oracle.mjs';
import {checkpointLayout, checkpointProof, decodePointSlots, CHECKPOINT_TRANSPORTS} from './radix-checkpoints.mjs';
import {packRadixRecords, unpackRadixRecords} from './radix-packed.mjs';
import {SECURITY_SEED, SELECTED_R4_WASM, PINNED_SDK, scalarBytes, untrustedStatementTerms,
  falseEquationWitness, cancellationWitness, columnRelation, checkpointRelations, hornerPreservingForgery,
  securityCaseArgs, encodeSecurityCase, buildSecurityPlan, wireUpdateWithStatus,
  validateSecurityReply, isExpectedSdkTrap} from './radix-security.mjs';

const Point = secp256k1.Point;
const integer = bytes => BigInt('0x' + Buffer.from(bytes).toString('hex'));
const mod = value => (value % ORDER + ORDER) % ORDER;
const sumTerms = terms => terms.reduce((sum, {point, scalar}) => sum.add(scalar ? point.multiplyUnsafe(scalar) : Point.ZERO), Point.ZERO);
// Request shapes/bounds mirror the canonical R4 interface. These local host
// tests use no canister, compilation, Candid, Rust producer or verifier.
const bytes = {k: 'bytes'}, u8 = {k: 'u', bits: 8}, u16 = {k: 'u', bits: 16};
const fixed32 = {k: 'array', item: u8, max: 32};
const record = {k: 'record', fields: [{name: 'public_x', value: fixed32}, {name: 'message', value: fixed32},
  {name: 'signature', value: {k: 'list', item: u8}},
  ...['public_y', 'nonce_y'].map(name => ({name, value: {k: 'option', item: fixed32}}))]};
const iface = {format: 'cdk-rsx-wire-v1', encoding: 'postcard', constructor: null, types: {}, methods:
  Object.entries(CHECKPOINT_TRANSPORTS).map(([transport, names]) => ({name: names.update, mode: 'update',
    request: {k: 'extension-tuple', projected: true, items: [transport === 'packed' ? bytes : {k: 'list', item: record}, bytes, u8, u16, u8], extensions: []},
    response: {k: 'extension-tuple', projected: true, items: [{k: 'unit'}], extensions: []}, requestBytes: 32768, requestAllocation: transport === 'packed' ? 262144 : 4194304,
    requestNodes: transport === 'packed' ? 512 : 84032, requestDepth: transport === 'packed' ? 8 : 16,
    responseBytes: 32768, responseAllocation: 262144, responseNodes: 4096, responseDepth: 16}))};
const plan = buildSecurityPlan();
const full = plan.valid.find(row => row.id === 'valid-n100-b16-t128');
const byId = id => {const row = plan.rejects.find(value => value.id === id); assert.ok(row, id); return row;};

// Projection of the actual pinned-6a9 failure retained at
// live-r4/wire/wire-truncate-envelope/terminal.response.json and
// live-r4/traces/wire-truncate-envelope/{trace.json.gz,receipt.json}.
// The exact terminal JSON hashes to 407d68a1f64748eb9595bdce08120745f373b41677c8157224e0a815c09335da;
// full raw trace SHA256 is dad2533eac330b4d5b9b7e6d77eff7e651bd645d89c2f91df61ede7317ec2daf.
// Keep the server's current enum strings and actual error/rollback trace fields.
const sdkArgumentTrapFixture = {
  terminal: {Err: {reject_code: 'CanisterError', reject_message: [
    "Error from Canister x556p-cd777-77777-aaada-cai: Canister called `ic0.trap` with message: 'invalid or excessive Wire arguments'",
    'Canister Backtrace:', 'cdk_rsx::api::trap::<&str>', 'canister_update fresh_schnorr_radix_packed_verify', '.',
    'Consider gracefully handling failures from this canister or altering the canister to handle exceptions. See documentation: https://docs.internetcomputer.org/references/execution-errors#trapped-explicitly',
  ].join('\n'), error_code: 'CanisterCalledTrap', certified: true}},
  measurement: {summary: {formatVersion: 2,
    serverBinaryHash: '6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6',
    truncated: false, droppedExecutions: '0', droppedInstructions: '0', droppedInstructionsIncomplete: false,
    instructionTotalsComplete: true, memoryDetailsComplete: true, expectedCalls: 1, observedExecutions: 1,
    missingExecutionRows: 0, cacheOrNoWasmExecution: false, runtimeCostsTruncated: false, subnetRuntimeCostsTruncated: false,
    runtimeCostTotalsIncomplete: false, subnetRuntimeCostTotalsIncomplete: false},
  trace: {executions: [{sequence_number: '97', api_type: 'update', function: 'canister_update fresh_schnorr_radix_packed_verify',
    module_hash: SELECTED_R4_WASM, module_hash_kind: 'installed_uncompressed_sha256', detail_truncated: false,
    outcome: 'error', instructions: '931679', page_access_instructions: '880000',
    message: ["Canister called `ic0.trap` with message: 'invalid or excessive Wire arguments'", 'Canister Backtrace:',
      'cdk_rsx::api::trap::<&str>', 'canister_update fresh_schnorr_radix_packed_verify', ''].join('\n'),
    attempt: {attempt_id: '98', status: 'completed', slice_count: '1', total_round_instructions: '931679',
      slices: [{slice_index: '0', event: 'finished', instructions: '931679', instruction_kind: 'round_instructions'}],
      slice_details_truncated: false, memory_details_available: true, instructions_available: true},
    disposition: {logical_execution_id: '98', state: 'discarded',
      reason: 'Wasm changes were discarded by a trap, failed state application, or replicated-query semantics'},
  }]}},
};

test('bounded repeatable actual-update plan covers scheduling tails and selected parameter widths', () => {
  assert.equal(plan.seed, SECURITY_SEED);
  assert.match(SELECTED_R4_WASM, /^[0-9a-f]{64}$/); assert.match(PINNED_SDK, /^[0-9a-f]{40}$/);
  assert.equal(plan.valid.length, 13); assert.equal(plan.rejects.length, 69); assert.equal(plan.recoveryAfter.length, 6);
  assert.equal(plan.applicationCalls, 101);
  assert.deepEqual(plan.valid.filter(row => /^valid-n\d+-b16-t128$/.test(row.id)).map(row => row.records.length), [1, 3, 4, 5, 16, 17, 100]);
  assert.deepEqual([...new Set(plan.valid.map(row => row.digitBits))].sort((a, b) => a - b), [16, 20, 32]);
  assert.deepEqual([...new Set(plan.valid.map(row => row.challengeBits))].sort(), [128, 160]);
  assert.ok([...plan.valid, ...plan.rejects].every(row => !CHECKPOINT_TRANSPORTS[row.transport].update.includes('query')));
  assert.deepEqual(plan.rejects.filter(row => row.allowSdkTrap).map(row => row.id), ['wire-truncate-envelope', 'wire-extra-envelope-byte']);
  assert.ok(plan.recoveryAfter.includes('wire-truncate-envelope') && plan.recoveryAfter.includes('wire-extra-envelope-byte'));
  for (const row of plan.valid) {
    const oracle = createProofOracle(row.records), layout = checkpointLayout(row.digitBits);
    assert.ok(row.records.every(item => schnorr.verify(item.signature, item.message, item.public_x)));
    assert.equal(row.proof.length, layout.checkpointProofBytes);
    oracle.assertProof(row.proof.slice(0, layout.baseProofBytes), row.digitBits);
    assert.deepEqual(row.proof, checkpointProof(oracle.expectedProof(row.digitBits), row.digitBits));
    assert.ok(checkpointRelations(row.proof, row.digitBits).every(Boolean));
    const columns = decodePointSlots(row.proof.slice(0, layout.baseProofBytes), layout.columns);
    assert.ok(columns.some(point => !point.is0() && (point.toAffine().y & 1n) === 1n), 'Honest proofs exercise allowed odd point Y');
  }
});

test('untrusted test producer agrees with strict oracle on honest terms without weakening its signature check', () => {
  const records = full.records.slice(0, 4), expected = statementTerms(records), actual = untrustedStatementTerms(records);
  assert.deepEqual(actual.transcript, expected.transcript); assert.deepEqual(actual.weights, expected.weights);
  assert.deepEqual(actual.terms.map(term => term.scalar), expected.terms.map(term => term.scalar));
  assert.ok(actual.terms.every((term, i) => term.point.equals(expected.terms[i].point)));
  assert.equal(sumTerms(actual.terms).is0(), true);
  for (const id of ['untrusted-false-message-n17', 'untrusted-false-s-n1']) {
    const row = byId(id), witness = falseEquationWitness(row.records), layout = checkpointLayout(16);
    assert.throws(() => createProofOracle(row.records), /Independent BIP340 signature/);
    assert.deepEqual(witness.proof, row.proof);
    const columns = decodePointSlots(row.proof.slice(0, layout.baseProofBytes), layout.columns);
    for (let j = 0; j < columns.length; j++) {
      const expected = witness.statement.terms.reduce((sum, term) => {
        const digit = term.scalar >> BigInt(16 * j) & 65535n;
        return sum.add(digit ? term.point.multiplyUnsafe(digit) : Point.ZERO);
      }, Point.ZERO);
      assert.equal(columns[j].equals(expected), true, `Exact untrusted column ${j}`);
    }
    assert.equal(reconstructColumns(columns, 16).equals(sumTerms(witness.statement.terms)), true);
    assert.equal(reconstructColumns(columns, 16).is0(), false);
    assert.deepEqual(checkpointRelations(row.proof, 16), [false, ...Array(14).fill(true)]);
  }
});

test('two false singles cancel under naive or old weights while current full-transcript weights do not', () => {
  const original = full.records.slice(0, 3), old = untrustedStatementTerms(original);
  for (const oldWeighted of [false, true]) {
    const attack = cancellationWitness(original, oldWeighted), row = byId(`untrusted-cancellation-${oldWeighted ? 'old-transcript' : 'all-one'}`);
    assert.deepEqual(attack.proof, row.proof); assert.deepEqual(attack.records.map(recordIdentity), row.records.map(recordIdentity));
    assert.deepEqual(attack.receipt.singles, [false, false, true]);
    for (let i = 0; i < original.length; i++) {
      for (const field of ['public_x', 'message', 'public_y', 'nonce_y']) assert.deepEqual(attack.records[i][field], original[i][field]);
      assert.deepEqual(attack.records[i].signature.slice(0, 32), original[i].signature.slice(0, 32));
      assert.ok(integer(attack.records[i].signature.slice(32)) < ORDER);
    }
    const weights = oldWeighted ? old.weights : Array(3).fill(1n);
    assert.equal(sumTerms(untrustedStatementTerms(attack.records, weights).terms).is0(), true);
    assert.notEqual(attack.statement.weights[1], old.weights[1]);
    assert.equal(attack.equation.is0(), false);
    const firstDelta = oldWeighted ? old.weights[1] : 1n;
    const expected = Point.BASE.multiplyUnsafe(mod(firstDelta - attack.statement.weights[1]));
    assert.equal(attack.equation.equals(expected), true);
    assert.deepEqual(checkpointRelations(row.proof, 16), [false, ...Array(14).fill(true)]);
  }
});

test('original valid proof keeps zero Horner after old-weight cancellation but current transcript column relation rejects', () => {
  const original = full.records.slice(0, 3), oracle = createProofOracle(original), proof = checkpointProof(oracle.expectedProof(16));
  const row = byId('untrusted-cancellation-old-transcript-original-proof'), old = untrustedStatementTerms(original);
  assert.deepEqual(row.proof, proof, 'Send original valid proof byte-for-byte');
  assert.deepEqual(row.records.map(recordIdentity), byId('untrusted-cancellation-old-transcript').records.map(recordIdentity));
  const cancelled = untrustedStatementTerms(row.records, old.weights), current = untrustedStatementTerms(row.records);
  assert.deepEqual(cancelled.terms.map(term => term.scalar), old.terms.map(term => term.scalar));
  assert.ok(cancelled.terms.every((term, i) => term.point.equals(old.terms[i].point)));
  assert.equal(cancelled.terms.at(-1).scalar, old.terms.at(-1).scalar, 'Old weighted generator is unchanged');
  assert.equal(sumTerms(cancelled.terms).is0(), true);
  assert.equal(sumTerms(current.terms).is0(), false);
  assert.ok(checkpointRelations(row.proof, 16).every(Boolean));
  assert.equal(columnRelation(original, row.proof).point.is0(), true, 'Independent honest relation control');
  assert.equal(columnRelation(row.records, row.proof, 16, 128, old.weights).point.is0(), true, 'Old prepared terms still exactly match all columns');
  const relation = columnRelation(row.records, row.proof);
  assert.equal(relation.point.is0(), false, 'Current exact indexed Fiat-Shamir relation must reject');
  assert.equal(Buffer.from(relation.seed).toString('hex'), row.evidence.currentRelationSeed);
  assert.equal(Buffer.from(relation.point.toBytes(false)).toString('hex'), row.evidence.currentRelationSec1);
});

test('every checkpoint attack changes exactly its intended canonical point and both neighboring recurrences', () => {
  const layout = checkpointLayout(16), expected = decodePointSlots(full.proof.slice(layout.baseProofBytes), layout.checkpointCount);
  const attacks = plan.rejects.filter(row => row.id.startsWith('checkpoint-wrong-slot-'));
  assert.equal(attacks.length, layout.checkpointCount);
  for (const row of attacks) {
    const slot = row.evidence.slot, points = decodePointSlots(row.proof.slice(layout.baseProofBytes), layout.checkpointCount);
    assert.deepEqual(row.proof.slice(0, layout.baseProofBytes), full.proof.slice(0, layout.baseProofBytes));
    assert.deepEqual(points.flatMap((point, index) => point.equals(expected[index]) ? [] : [index]), [slot]);
    assert.equal(points[slot].equals(expected[slot].add(Point.BASE)), true);
    assert.deepEqual(checkpointRelations(row.proof, 16).flatMap((valid, index) => valid ? [] : [index]), [slot, slot + 1]);
  }
});

test('prefix forgeries preserve zero Horner and every checkpoint using nontrivial canonical curve points', () => {
  const layout = checkpointLayout(16), expected = decodePointSlots(full.proof.slice(0, layout.baseProofBytes), layout.columns);
  for (const row of plan.rejects.filter(row => row.id.startsWith('horner-preserving-'))) {
    const [first, second] = row.evidence.columns;
    assert.deepEqual(row.proof, hornerPreservingForgery(full.proof, 16, first));
    const actual = decodePointSlots(row.proof.slice(0, layout.baseProofBytes), layout.columns);
    assert.deepEqual(actual.flatMap((point, index) => point.equals(expected[index]) ? [] : [index]), [first, second]);
    assert.equal(actual[first].subtract(expected[first]).equals(Point.BASE.multiplyUnsafe(1n << 16n).negate()), true);
    assert.equal(actual[second].subtract(expected[second]).equals(Point.BASE), true);
    assert.equal(reconstructColumns(actual, 16).is0(), true);
    assert.ok(checkpointRelations(row.proof, 16).every(Boolean));
    assert.throws(() => createProofOracle(row.records).assertProof(row.proof.slice(0, layout.baseProofBytes), 16), /Independent Noble radix/);
  }
  const identity = byId('identity-all-canonical-zero');
  assert.ok(checkpointRelations(identity.proof, 16).every(Boolean));
  assert.ok(decodePointSlots(identity.proof.slice(0, layout.baseProofBytes), layout.columns).every(point => point.is0()));
});

test('record bindings and canonical scalar, coordinate and parity mutations affect their intended fields', () => {
  for (const [id, value] of [['scalar-zero', 0n], ['scalar-n-minus-one', ORDER - 1n], ['scalar-n', ORDER], ['scalar-n-plus-one', ORDER + 1n]]) {
    const row = byId(id); assert.equal(integer(row.records[99].signature.slice(32)), value);
    assert.deepEqual(row.records[99].signature.slice(0, 32), full.records[99].signature.slice(0, 32));
    assert.equal(schnorr.verify(row.records[99].signature, row.records[99].message, row.records[99].public_x), false);
  }
  for (const suffix of ['p-minus-one', 'p', 'p-plus-one']) {
    const row = byId(`field-public-x-${suffix}`); assert.equal(integer(row.records[99].public_x), BigInt(row.evidence.value));
    assert.deepEqual(row.records.slice(0, 99), full.records.slice(0, 99));
  }
  for (const field of ['public_y', 'nonce_y']) {
    const row = byId(`parity-odd-${field.replace('_', '-')}`), x = field === 'public_y' ? row.records[99].public_x : row.records[99].signature.slice(0, 32);
    const y = integer(row.records[99][field].some);
    assert.ok(y < FIELD && (y & 1n) === 1n);
    assert.equal(Point.fromBytes(Uint8Array.from([4, ...x, ...scalarBytes(y)])).equals(schnorr.utils.lift_x(integer(x)).negate()), true);
    assert.equal(schnorr.verify(row.records[99].signature, row.records[99].message, row.records[99].public_x), true,
      'The standard signature remains true; the deliberately wrong hint must still reject');
  }
  for (const id of ['binding-reordered-records', 'binding-duplicate-record'])
    assert.ok(byId(id).records.every(row => schnorr.verify(row.signature, row.message, row.public_x)));
  for (const id of ['binding-public-key-and-hint', 'binding-message', 'binding-scalar', 'binding-nonce-and-hint'])
    assert.ok(byId(id).records.some(row => !schnorr.verify(row.signature, row.message, row.public_x)));
  assert.notDeepEqual(byId('binding-transplanted-proof').proof, full.proof);
  for (const index of [17, 99]) {
    const row = byId(`repeated-late-public-hint-${index}`);
    assert.ok(row.records.every(record => Buffer.from(record.public_x).equals(Buffer.from(row.records[0].public_x))));
    assert.equal(schnorr.verify(row.records[index].signature, row.records[index].message, row.records[index].public_x), true);
    assert.equal(integer(row.records[index].public_y.some), 0n);
    assert.notDeepEqual(row.records[index].public_y, row.records[0].public_y);
    assert.deepEqual(row.records[index - 1].public_y, row.records[0].public_y);
  }
});

test('malformed point/bitmap/length cases are precise and every other hostile packet is schema encoded', () => {
  const layout = checkpointLayout(16);
  for (const id of ['identity-all-unflagged-zero', 'identity-base-nonzero-flagged', 'identity-base-zero-unflagged', 'proof-field-base-x-p'])
    assert.throws(() => decodePointSlots(byId(id).proof.slice(0, layout.baseProofBytes), layout.columns));
  for (const id of ['identity-suffix-nonzero-flagged', 'identity-suffix-zero-unflagged', 'proof-field-suffix-y-p', 'bitmap-suffix-spare-bit'])
    assert.throws(() => decodePointSlots(byId(id).proof.slice(layout.baseProofBytes), layout.checkpointCount));
  const b20 = checkpointLayout(20);
  assert.throws(() => decodePointSlots(byId('bitmap-base-spare-bit-b20').proof.slice(0, b20.baseProofBytes), b20.columns), /Unused identity bits/);
  for (const row of [...plan.valid, ...plan.rejects]) {
    const encoded = encodeSecurityCase(iface, row), descriptor = iface.methods.find(method => method.name === encoded.method);
    const codec = createMethodCodec(descriptor, iface.types);
    if (row.wireMutation) {
      assert.throws(() => codec.decodeRequest(encoded.request), 'Only explicit envelope cases violate the Wire schema');
      const canonical = encodeWireArgs(iface, encoded.method, securityCaseArgs(row));
      assert.equal(encoded.request.length, canonical.length + (row.wireMutation === 'truncate-envelope' ? -1 : 1));
    } else {
      const decoded = codec.decodeRequest(encoded.request);
      assert.deepEqual(Uint8Array.from(decoded[1]), row.proof);
      assert.deepEqual(decoded.slice(2), [row.digitBits, row.challengeBits, row.windowBits]);
      if (row.transport === 'packed') assert.deepEqual(Uint8Array.from(decoded[0]), row.packed);
      else assert.deepEqual(decoded[0].map(recordIdentityNullable), row.records.map(recordIdentityNullable));
    }
  }
  assert.equal(byId('length-packed-0').packed.length, 0);
  assert.equal(byId('length-packed-191').packed.length, 191);
  assert.equal(byId('length-packed-193').packed.length, 193);
  assert.equal(unpackRadixRecords(byId('length-packed-101-records').packed).length, 101);
  assert.equal(byId('length-proof-truncated-base').proof.length, layout.baseProofBytes - 1);
  assert.equal(byId('length-proof-extra-byte').proof.length, layout.checkpointProofBytes + 1);
  for (const length of [63, 65]) assert.equal(byId(`records-signature-length-${length}`).records[99].signature.length, length);
});

function recordIdentityNullable(row) {
  return Object.fromEntries(Object.entries(row).map(([key, value]) => [key, value === null ? null :
    Buffer.from(Object.hasOwn(value, 'some') ? value.some : value).toString('hex')]));
}

test('rejection assertions fail closed on acceptance, malformed replies, missing execution and arbitrary errors', () => {
  const params = parameters(16, 128, 7), shape = workspaceShape(params, 0, 100);
  const reply = {ok: true, verified: true, error: '', logical_operations: 100, proof_bytes: full.proof.length,
    prior_call_preparation: false, individual_checks: 0, certificate_attempts: 1, digit_bits: 16, challenge_bits: 128,
    window_bits: 7, columns: params.columns, coefficient_bits: params.coefficientBits, workspace_bytes: 1n,
    ...Object.fromEntries(Object.entries(shape).map(([key, value]) => [`workspace_${key}`, value]))};
  validateSecurityReply(reply, full);
  assert.throws(() => validateSecurityReply(reply, byId('binding-message')), /Accepted malicious packet/);
  validateSecurityReply({...reply, verified: false}, byId('binding-message'));
  assert.throws(() => validateSecurityReply({...reply, individual_checks: 100}, full));
  assert.throws(() => validateSecurityReply({...reply, prior_call_preparation: true}, full));
  assert.throws(() => validateSecurityReply({}, byId('binding-message')));
});

test('actual pinned-server SDK argument trap requires exact certified rejection, discarded completed execution and complete ledgers', () => {
  const fixture = sdkArgumentTrapFixture;
  assert.equal(sha(Buffer.from(JSON.stringify(fixture.terminal))), '407d68a1f64748eb9595bdce08120745f373b41677c8157224e0a815c09335da');
  assert.equal(isExpectedSdkTrap(fixture.terminal, fixture.measurement), true);
  for (const mutate of [
    copy => {copy.terminal.Err.reject_code = 'SysFatal';},
    copy => {copy.terminal.Err.error_code = 'CanisterInstructionLimitExceeded';},
    copy => {copy.terminal.Err.certified = false;},
    copy => {copy.terminal.Err.reject_message = copy.terminal.Err.reject_message.replace('invalid or excessive Wire arguments', 'crypto verifier panicked');},
    copy => {copy.terminal.Err.reject_message = "unrelated failure mentioning 'invalid or excessive Wire arguments'";},
    copy => {copy.terminal.Ok = '';},
    copy => {copy.measurement.trace.executions = [];},
    copy => {copy.measurement.trace.executions.push(structuredClone(copy.measurement.trace.executions[0]));},
    copy => {copy.measurement.trace.executions[0].api_type = 'query';},
    copy => {copy.measurement.trace.executions[0].outcome = 'success';},
    copy => {copy.measurement.trace.executions[0].function = 'canister_update unrelated';},
    copy => {copy.measurement.trace.executions[0].attempt.status = 'aborted';},
    copy => {copy.measurement.trace.executions[0].disposition.state = 'committed';},
    copy => {copy.measurement.trace.executions[0].attempt.instructions_available = false;},
    copy => {copy.measurement.trace.executions[0].attempt.memory_details_available = false;},
    copy => {copy.measurement.trace.executions[0].attempt.slice_details_truncated = true;},
    copy => {copy.measurement.trace.executions[0].detail_truncated = true;},
    copy => {copy.measurement.trace.executions[0].message = copy.measurement.trace.executions[0].message.replace('invalid or excessive Wire arguments', 'allocation failed');},
    ...['instructionTotalsComplete', 'memoryDetailsComplete'].map(key => copy => {copy.measurement.summary[key] = false;}),
    ...['truncated', 'runtimeCostsTruncated', 'subnetRuntimeCostsTruncated', 'runtimeCostTotalsIncomplete',
      'subnetRuntimeCostTotalsIncomplete', 'droppedInstructionsIncomplete', 'cacheOrNoWasmExecution']
      .map(key => copy => {copy.measurement.summary[key] = true;}),
    ...['droppedExecutions', 'droppedInstructions'].map(key => copy => {copy.measurement.summary[key] = '1';}),
    copy => {copy.measurement.summary.missingExecutionRows = 1;},
  ]) {
    const copy = structuredClone(fixture); mutate(copy);
    assert.equal(isExpectedSdkTrap(copy.terminal, copy.measurement), false, String(mutate));
  }
  assert.equal(isExpectedSdkTrap(null, fixture.measurement), false);
  assert.equal(isExpectedSdkTrap(fixture.terminal, null), false);
  assert.equal(isExpectedSdkTrap({Err: {reject_code: 'CanisterError', error_code: 'CanisterCalledTrap'}}, fixture.measurement), false);
});

test('raw terminal Wire replies and canister rejects survive pic-js decoding; hooks restore on any outcome', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'radix-security-test-'));
  try {
    for (const rejected of [false, true]) {
      const path = join(directory, rejected ? 'reject' : 'reply');
      await mkdir(path);
      const terminal = rejected ? structuredClone(sdkArgumentTrapFixture.terminal) : {Ok: Buffer.from([7, 8]).toString('base64')};
      const raw = JSON.stringify(terminal), post = async () => {throw new Error('unexpected endpoint');};
      const replies = [JSON.stringify({Ok: {message_id: 'saved-id'}}), 'null', raw];
      const client = {post}, session = {http: {postRaw: async () => replies.shift()}, pic: {client,
        updateCall: async () => {
          await client.post('/update/submit_ingress_message', {payload: 'exact-input'});
          assert.equal(await client.post('/read/ingress_status', {raw_message_id: 'saved-id'}), null);
          const status = await client.post('/read/ingress_status', {raw_message_id: 'saved-id'});
          if (status.Err) throw new Error('pic-js rejects terminal canister error');
          return Uint8Array.from(Buffer.from(status.Ok, 'base64'));
        }}};
      if (rejected) await assert.rejects(() => wireUpdateWithStatus(session, {}, 'test', Uint8Array.of(1), path), error => {
        assert.deepEqual(error.ingressStatus, terminal); assert.equal(error.pendingStatuses, 1); return true;
      });
      else {
        const result = await wireUpdateWithStatus(session, {}, 'test', Uint8Array.of(1), path);
        assert.deepEqual(result.terminal, terminal); assert.equal(result.pendingStatuses, 1);
        assert.deepEqual(await readFile(join(path, 'response.wire')), Buffer.from([7, 8]));
      }
      assert.equal(client.post, post); assert.equal(await readFile(join(path, 'terminal.response.json'), 'utf8'), raw);
      assert.equal(replies.length, 0);
    }
    const post = async () => {}, client = {post}, session = {http: {postRaw: async () => {throw new Error('HTTP transport failed');}},
      pic: {client, updateCall: async () => client.post('/update/submit_ingress_message', {})}};
    await assert.rejects(() => wireUpdateWithStatus(session, {}, 'test', Uint8Array.of(1), directory), error => {
      assert.match(String(error), /HTTP transport failed/); assert.equal(error.ingressStatus, null); return true;
    });
    assert.equal(client.post, post);
  } finally {await rm(directory, {recursive: true, force: true});}
});
