import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test} from 'bun:test';
import {summarizeProfile} from './profile.mjs';

// Preserve a real before-change capture so telemetry checks cannot silently
// accept missing/extra replica ticks and report a misleading speedup.
const {runs: [saved]} = JSON.parse(await readFile(new URL(
  './results/sustained-100rounds-1200rps-8can-same-600ms-1000000000-timers4-concurrency2048-batches256-6027c875-pic8d6a9974-rounddefault-nddefault.json',
  import.meta.url), 'utf8'));
function sample() {
  return structuredClone({initial: saved.replicaProfile.initial, rounds: saved.replicaProfile.rounds.slice(0, 2)});
}

test('all actual before-change replica rounds reproduce their saved totals', () => {
  assert.deepEqual(summarizeProfile(saved.replicaProfile, saved.arrivalRounds, saved.rounds), saved.replica);
});

test('missing a final sample cannot shorten the measured workload', () => {
  const capture = sample();
  capture.rounds.pop();
  assert.throws(() => summarizeProfile(capture, 2, 2), /every measured round/);
});

test('unobserved replica rounds cannot hide execution cost', () => {
  const capture = sample();
  capture.rounds[1].profile.subnets[0].last_round.round += 1;
  assert.throws(() => summarizeProfile(capture, 2, 2), /exactly one replica round/);
});

test('duplicate measurement labels cannot misclassify arrival and drain work', () => {
  const capture = sample();
  capture.rounds[1].round = 1;
  assert.throws(() => summarizeProfile(capture, 2, 2), /every measured tick/);
});

test('a missing, duplicate or unexpected subnet cannot distort thread totals', () => {
  for (const change of [
    profile => {profile.subnets.pop()},
    profile => {profile.subnets.push(structuredClone(profile.subnets[0]))},
    profile => {profile.subnets[0].subnet_id = 'another-subnet'},
  ]) {
    const capture = sample();
    change(capture.rounds[1].profile);
    assert.throws(() => summarizeProfile(capture, 2, 2), /same unique subnets/);
  }
});
