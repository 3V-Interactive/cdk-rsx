import assert from 'node:assert/strict';
import test from 'node:test';
import {expectedDescriptor} from './upgrade-chain/shared.mjs';

function image(version, limits) {
  function budget(side) {
    return Object.fromEntries(['Bytes', 'Allocation', 'Nodes', 'Depth'].map(
      (key, i) => [side + key, limits[i]]));
  }
  const compatibility = {
    tooling: {inputs: {cli_version: version}},
    sdk_packages: ['cdk-rsx', 'cdk-rsx-wire'].map(name => ({name, version})),
  };
  return {
    manifest: {canonicalBuild: {compatibility}},
    descriptor: {
      constructor: {...budget('request'), request: {items: ['unit']}},
      methods: [
        {name: 'read', mode: 'query', ...budget('request'), ...budget('response')},
        {name: 'limited', ...budget('request'), requestBytes: 64},
      ],
      types: {Notice: {fields: ['road', 'number']}},
    },
  };
}

const old = image('0.1.4', [409600, 67108864, 9437184, 64]);
const next = image('0.1.5', [2097152, 545259520, 17825792, 64]);
next.descriptor.methods[1] = structuredClone(old.descriptor.methods[1]);

test('release KEEP updates only the old complete Wire default on the reviewed hop', () => {
  const prior = structuredClone(old);
  const expected = expectedDescriptor(old, next);
  assert.deepEqual(expected, next.descriptor);
  assert.deepEqual(old, prior);
  assert.deepEqual(expectedDescriptor(old, old), old.descriptor);
  assert.deepEqual(expectedDescriptor(next, old), next.descriptor);
  for (const change of [
    c => { c.tooling.inputs.cli_version = '0.1.6'; },
    c => { c.sdk_packages[1].version = '0.1.4'; },
  ]) {
    const other = structuredClone(next);
    change(other.manifest.canonicalBuild.compatibility);
    assert.deepEqual(expectedDescriptor(old, other), old.descriptor);
  }
});

test('release KEEP still detects method, type, depth, budget and custom-limit changes', () => {
  for (const change of [
    d => { d.methods[0].name = 'other'; },
    d => { d.types.Notice.fields.reverse(); },
    d => { d.constructor.requestDepth++; },
    d => { d.methods[0].responseNodes++; },
    d => { d.methods[1].requestAllocation++; },
  ]) {
    const altered = structuredClone(next);
    change(altered.descriptor);
    assert.notDeepEqual(expectedDescriptor(old, altered), altered.descriptor);
  }
});
