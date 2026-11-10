import {mocPath} from '../../helpers/compiler.mjs';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';

let configuration;
// Use the application's actual package graph for positive and negative cases.
// Missing imports must never masquerade as rejected typed connections.
export function compiler() {
  if (configuration) return configuration;
  const sources = spawnSync('mops', ['sources'], {encoding: 'utf8'});
  assert.equal(sources.status, 0, sources.stderr);
  return configuration = {
    bin: mocPath,
    packages: sources.stdout.trim().split(/\s+/),
  };
}
