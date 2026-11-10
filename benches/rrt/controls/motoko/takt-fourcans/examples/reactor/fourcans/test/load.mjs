import assert from 'node:assert/strict';
import {drive, drained, enqueueRoots, expectedCounts, kinds} from './support.mjs';

// The harness controls arrivals and replica rounds; it never runs application
// work itself. A mix submits the selected weighted list of roots to every cell.
export async function load(pic, cells, {cyclesPerRound, ingressPerRound, arrivalRounds, roundMillis,
  maxRounds = 4000, onRound, returnPartial = false, selectedKinds = kinds}) {
  const perRound = ingressPerRound ?? cyclesPerRound * cells.length * selectedKinds.length;
  assert.ok(Number.isSafeInteger(perRound) && perRound > 0);
  const receipts = [], unread = cells.map(() => []), read = cells.map(() => 0);
  let submitted = 0;
  const result = await drive(pic, cells,
    rows => submitted === perRound * arrivalRounds && unread.every(q => q.length === 0) && rows.every(drained), {
      roundMillis, maxRounds, returnPartial,
      beforeRound: async round => {
        if (round > arrivalRounds) return;
        // Carry the position through partial mixes: exactly the requested
        // ingress count every round, even when it does not divide by cells.
        const next = await enqueueRoots(pic, cells, perRound, {}, submitted, selectedKinds);
        submitted += perRound;
        for (const receipt of next) unread[receipt.cell].push(receipt);
        receipts.push(...next);
      },
      onRound: async (rows, round) => {
        // Cache admission replies promptly: workflows can outlive ingress
        // history. Read only cells whose processed-ingress counter advanced.
        for (let i = 0; i < cells.length; i++) {
          const processed = Number(rows[i].admitted + rows[i].rejected);
          if (processed === read[i]) continue;
          const remaining = [];
          for (let offset = 0; offset < unread[i].length; offset += 64) {
            const chunk = unread[i].slice(offset, offset + 64);
            const replies = await Promise.all(chunk.map(r => r.result()));
            for (let n = 0; n < chunk.length; n++) {
              const receipt = chunk[n], reply = replies[n];
              if (reply) {receipt.reply = reply; read[i]++; if ('ok' in reply) receipt.id = reply.ok}
              else remaining.push(receipt);
            }
          }
          unread[i] = remaining;
          assert.equal(read[i], processed, 'Every executed ingress must have a cached admission reply');
        }
        if (onRound) await onRound(rows, round, receipts.length);
      },
    });
  return {...result, receipts};
}

// Independent workload accounting, including child jobs and both parallel
// branches. Actual workflow step totals come from engine counters, not here.
export function expectedWork(receipts, canisters) {
  const cells = Array.from({length: canisters}, () => ({counts: expectedCounts(0), roots: 0n, workflows: 0n, steps: 0n}));
  let requests = 0n, children = 0n, rejected = 0;
  for (const receipt of receipts) {
    assert.ok(receipt.reply, 'Missing admission receipt');
    if ('err' in receipt.reply) {rejected++; continue}
    const i = receipt.cell, local = cells[i], left = cells[(i + 1) % canisters], right = cells[(i + 2) % canisters], child = cells[(i + 3) % canisters];
    local.roots++; local.workflows++;
    switch (receipt.kind) {
      case 'Local': local.counts.open++; local.counts.audit++; local.steps += 3n; break;
      case 'Parallel': left.counts.reserve++; right.counts.deliver++; local.counts.close++; requests += 2n; local.steps += 9n; break;
      case 'Sequence': left.counts.reserve++; local.counts.deliver++; right.counts.close++; local.counts.audit++; requests += 2n; local.steps += 5n; break;
      case 'Scheduled': local.counts.audit++; local.steps += 4n; break;
      case 'Child': child.counts.audit++; local.counts.close++; children++; child.workflows++; child.steps += 4n; local.steps += 5n; break;
      case 'Fanout':
        local.counts.close++; requests += 12n; local.steps += 39n; break;
      case 'Relay':
        local.counts.audit += 3n; left.counts.audit += 2n; right.counts.audit += 2n; child.counts.audit++;
        requests += 5n; local.steps += 14n; break;
      default: assert.fail(`Unexpected workflow ${receipt.kind}`);
    }
  }
  return {cells, requests, children, rejected};
}
