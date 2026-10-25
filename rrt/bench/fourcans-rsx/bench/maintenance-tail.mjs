import assert from 'node:assert/strict';
import {states, drained, canisterLogs} from './support.mjs';
import {getBlocks, getTipCertificate, hashBlock, verifyTipCertificate} from '../support/rechain-client.mjs';
import {instructions} from './runtime-metrics.mjs';

const workflows = ['local', 'parallel', 'sequence', 'scheduled', 'child', 'fanout', 'relay'];

export function storeReclamationPending(rows) {
  // Immutable controls and the heap-only implementation have no Store worker.
  if (rows.every(row => row.reclaimPending === undefined)) return null;
  return rows.map(row => {
    assert.equal(typeof row.reclaimPending, 'boolean', 'Every Store candidate must expose reclamation readiness');
    return row.reclaimPending;
  });
}

export function regionMaintenanceQuiet(snapshots) {
  if (snapshots === null) return true; // Explicitly unsupported on the control.
  return snapshots.every(snapshot => {
    assert.deepEqual(Object.keys(snapshot).sort(), [...workflows].sort(), 'All seven workflow regions must be observed');
    return workflows.every(name => {
      assert.equal(typeof snapshot[name].needs_collection, 'boolean');
      assert.equal(typeof snapshot[name].pending, 'boolean');
      // pending includes subthreshold lazy debt. Do not force a collection or
      // silently relabel that debt as absent to finish the scheduled tail.
      return !snapshot[name].needs_collection;
    });
  });
}

export function certificationComplete(expected, published) {
  assert.equal(expected.length, published.length);
  return expected.every((length, i) => {
    assert.ok(length >= 0n);
    if (length === 0n) return published[i] === null;
    const index = published[i];
    assert.ok(index === null || (index >= 0n && index < length), 'Published prefix exceeds the committed workload');
    return index === length - 1n;
  });
}

export function combinedTotals(primary, tail) {
  return {
    scope: 'Unchanged primary workload plus separately measured normal publication/maintenance tail; excludes subsequent management memory inspection.',
    rounds: primary.rounds + tail.rounds,
    simulatedMillis: primary.simulatedMillis + tail.simulatedMillis,
    cyclesCharged: primary.cyclesCharged + tail.cyclesCharged,
    instructions: primary.instructions === null || tail.instructions === null
      ? null : primary.instructions.total + tail.instructions.total,
    messageInstructions: null,
  };
}

function unchangedWork(before, after) {
  assert.equal(before.length, after.length);
  for (let i = 0; i < before.length; i++) {
    for (const field of ['admitted', 'rejected', 'total', 'fingerprints', 'counts']) {
      assert.deepEqual(after[i][field], before[i][field], `Tail changed business field ${field} on cell ${i}`);
    }
    for (const field of ['admitted', 'succeeded', 'failedExecutions', 'entered', 'completed', 'failed', 'attempts']) {
      assert.equal(after[i].workflow[field], before[i].workflow[field], `Tail changed workflow ${field} on cell ${i}`);
    }
    for (const field of ['processedRequests', 'processedNotifications', 'callFailures']) {
      assert.equal(after[i].metrics[field], before[i].metrics[field], `Tail changed transport ${field} on cell ${i}`);
    }
  }
}

async function regionSnapshots(cells, enabled) {
  if (!enabled) return null;
  return Promise.all(cells.map(cell => {
    assert.equal(typeof cell.actor.region_stats, 'function', 'Candidate tail requires the read-only region_stats query');
    return cell.actor.region_stats();
  }));
}

async function certification(cells, expected) {
  const proofs = await Promise.all(cells.map(async cell => (await getTipCertificate(cell.actor))?.some ?? null));
  const published = proofs.map((proof, i) => {
    const tip = proof?.tips.find(value => value.chain === 0)?.tip;
    if (expected[i] === 0n) {
      assert.ok(!tip || tip.tag === 'Empty', 'An empty chain cannot have a published block');
      return null;
    }
    return tip?.tag === 'Tip' ? tip.value.index : null;
  });
  return {proofs, published};
}

async function verifyPublished(pic, cells, expected, saved, complete) {
  let checked = 0;
  for (const [i, cell] of cells.entries()) {
    const info = await cell.actor.get_chain_info({from: null}, null);
    assert.equal(info.ok.log_length, expected[i], 'Tail must not append or lose a committed block');
    const proof = saved.proofs[i], index = saved.published[i];
    if (!proof) {
      assert.ok(!complete || expected[i] === 0n, 'Final committed tip needs a certificate');
      continue;
    }
    await verifyTipCertificate(pic, cell.canisterId, proof);
    if (index === null) continue;
    const blocks = await getBlocks(cell.actor, [{start: index, length: 1n}]);
    assert.equal(blocks.blocks.length, 1);
    assert.equal(blocks.blocks[0].id, index);
    const tip = proof.tips.find(value => value.chain === 0).tip.value;
    assert.deepEqual(hashBlock(blocks.blocks[0].block), Uint8Array.from(tip.hash));
    if (complete) assert.equal(index, expected[i] - 1n);
    checked++;
  }
  return checked;
}

// Call after constructing the immutable primary run and before resources(),
// canister_status, or ANY other helper that can execute update rounds. All
// observations here are queries/off-chain getters; only the explicit tick loop
// advances time or executes updates. The caller saves failure receipts separately.
export async function measureMaintenanceTail(pic, cells, {
  primary, balancesBefore, timeBefore,
  regionStats = false, maxRounds = 100, roundMillis = 600, onRound,
}) {
  assert.ok(Number.isSafeInteger(maxRounds) && maxRounds > 0);
  assert.equal(roundMillis, 600, 'The qualified maintenance tail uses ordinary 600 ms rounds');
  const expected = primary.perCanister.map(row => row.total);
  const tail = {
    scope: 'Normal scheduled publication and maintenance after the frozen primary workload; no forced collector, pruning, flush, or new application calls.',
    finished: false, reason: null, roundMillis, maxRounds, rounds: 0, simulatedMillis: 0,
    cyclesCharged: 0, instructions: null, messageInstructions: null,
    expectedLogLengths: expected, regionStatsSupported: regionStats,
    regionStatsBefore: null, regionStatsAfter: null, samples: [],
    storeReclamationBefore: null, storeReclamationAfter: null,
    certifiedThroughBefore: null, certifiedThrough: null, verifiedPublishedBlocks: 0,
    perCanisterBefore: primary.perCanister, perCanister: null,
    balancesBefore, balancesAfter: null, timeBefore, timeAfter: null,
  };
  const started = performance.now();
  try {
    assert.equal(await pic.getTime(), timeBefore, 'No unmeasured rounds may precede the tail');
    assert.deepEqual(await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId))), balancesBefore,
      'Primary and tail cycle boundaries must be contiguous');
    let rows = await states(cells);
    unchangedWork(primary.perCanister, rows);
    const regionBefore = await regionSnapshots(cells, regionStats);
    let regions = regionBefore;
    let saved = await certification(cells, expected);
    tail.regionStatsBefore = regionBefore;
    tail.storeReclamationBefore = storeReclamationPending(rows);
    tail.certifiedThroughBefore = saved.published;
    const done = () => rows.every(drained) && regionMaintenanceQuiet(regions)
      && !(storeReclamationPending(rows)?.some(Boolean) ?? false)
      && certificationComplete(expected, saved.published);
    while (!done() && tail.rounds < maxRounds) {
      await pic.advanceTime(roundMillis);
      await pic.tick(1);
      tail.rounds++;
      tail.simulatedMillis = tail.rounds * roundMillis;
      rows = await states(cells);
      regions = await regionSnapshots(cells, regionStats);
      saved = await certification(cells, expected);
      if (onRound) await onRound();
      tail.samples.push({round: tail.rounds, simulatedMillis: tail.simulatedMillis,
        quiescent: rows.map(drained), certifiedThrough: saved.published, regionStats: regions,
        storeReclamationPending: storeReclamationPending(rows)});
    }
    tail.finished = done();
    tail.reason = tail.finished ? null : 'Publication/normal scheduled maintenance did not finish within the tail round limit';
    tail.timeAfter = await pic.getTime();
    assert.equal(tail.timeAfter - timeBefore, tail.simulatedMillis, 'Only explicit tail ticks may advance time');
    tail.balancesAfter = await Promise.all(cells.map(cell => pic.getCyclesBalance(cell.canisterId)));
    tail.cyclesCharged = balancesBefore.reduce((sum, before, i) => sum + before - tail.balancesAfter[i], 0);
    const oldInstructions = instructions(primary.perCanister), newInstructions = instructions(rows);
    if (oldInstructions !== null && newInstructions !== null) {
      assert.ok(newInstructions >= oldInstructions);
      tail.instructions = {total: newInstructions - oldInstructions,
        scope: 'Motoko cumulative RTS lifetime instruction delta for the separate maintenance tail.'};
    }
    tail.regionStatsAfter = regions;
    tail.storeReclamationAfter = storeReclamationPending(rows);
    tail.certifiedThrough = saved.published;
    tail.perCanister = rows;
    unchangedWork(primary.perCanister, rows);
    tail.logs = await Promise.all(cells.map(async cell => {
      try {return await canisterLogs(pic, cell)} catch (error) {return {error: String(error)}}
    }));
    assert.ok(tail.logs.every(Array.isArray), 'Could not verify tail canister logs');
    tail.traps = tail.logs.flatMap((entries, cell) => entries
      .filter(entry => entry.text.includes('[TRAP]')).map(entry => ({cell, ...entry})));
    assert.equal(tail.traps.length, 0, 'Canister trapped during publication/maintenance tail');
    tail.canisterLogEntries = tail.logs.map(entries => entries.length);
    tail.verifiedPublishedBlocks = await verifyPublished(pic, cells, expected, saved, tail.finished);
    assert.equal(await pic.getTime(), tail.timeAfter, 'Tail proof/log/counter observations must not advance rounds');
    tail.wallMillis = performance.now() - started;
    return tail;
  } catch (error) {
    tail.finished = false;
    tail.reason = String(error);
    tail.wallMillis = performance.now() - started;
    error.maintenanceTail = tail;
    throw error;
  }
}
