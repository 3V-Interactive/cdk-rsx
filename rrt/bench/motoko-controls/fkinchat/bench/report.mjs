import {mkdir, rename, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {json} from './metrics.mjs';

export async function saveJson(directory, filename, value) {
  await mkdir(directory, {recursive: true});
  const destination = join(directory, filename);
  const temporary = `${destination}.tmp`;
  await writeFile(temporary, JSON.stringify(value, json, 2) + '\n');
  await rename(temporary, destination);
  return destination;
}
const number = value => typeof value === 'number' ? value.toLocaleString('en-US', {maximumFractionDigits: 2}) : '—';
export function markdownReport({manifest, runs}) {
  const config = manifest.configuration;
  const completed = runs.filter(run => run.sustainability);
  const best = new Map();
  for (const run of completed) if (run.sustainability.qualified &&
    (!best.has(run.userCount) || best.get(run.userCount).sustainability.committedPerSecond < run.sustainability.committedPerSecond)) best.set(run.userCount, run);
  return [
    '# Chat benchmark results', '',
    `${config.subnets} application subnets × ${config.canistersPerSubnet} canisters; ${number(config.channels)} channels. ` +
      `Every measured send enters a Takt workflow, with Rechain reducer commits and Reactor transport when the owner is remote.`, '',
    `Assumed block duration: ${config.roundMillis} ms (${number(1000 / config.roundMillis)} rounds/second). ` +
      'PocketIC executes the replica with explicit rounds; consensus and real network delay are not simulated. These are simulated-time rates, not mainnet throughput claims.', '',
    'A chat message is counted once when the channel or DM recipient commits it. Sender copies, workflow steps, query reads and transport responses do not add chat messages.', '',
    '| Registered users | Offered/s/subnet | Measured unique commits/s total | Completed workflows/s total | Backlog start → end | Backlog trend/s | p95 commit latency upper bound ms | Drain seconds | Sustained candidate |',
    '| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |',
    ...completed.map(run => {const s = run.sustainability; return `| ${number(run.userCount)} | ${number(run.ratePerSubnet)} | ${number(s.committedPerSecond)} | ${number(s.completedWorkflowsPerSecond)} | ${number(s.backlogAtStart)} → ${number(s.backlogAtEnd)} | ${number(s.backlogSlopePerSecond)} | ${number(run.latency.measured?.p95UpperBoundMillis)} | ${number(run.drainMillis / 1000)} | ${s.qualified ? 'yes' : 'no'} |`}), '',
    ...[...new Set(completed.map(run => run.userCount))].map(users => best.has(users)
      ? `Best qualifying tested rate with ${number(users)} registered users: ${number(best.get(users).sustainability.committedPerSecond)} committed chat messages/s across all subnets at ${number(best.get(users).ratePerSubnet)} offered ingress/s/subnet.`
      : `No tested rate with ${number(users)} registered users qualified as sustained throughput.`), '',
    ...completed.filter(run => !run.sustainability.qualified).map(run => `- ${number(run.userCount)} users, ${number(run.ratePerSubnet)} offered/s/subnet: ${run.sustainability.reasons.join('; ')}.`), '',
    'The qualification checks finite-window commit and workflow completion rates, backlog growth and latter-half slope, rejection/failure counts, a configurable p95 latency bound, and complete drain. Short smoke runs only establish correctness. A highest tested passing rate is not proof of a global maximum.', '',
    'Payload counts are Candid application ingress payload bytes and message body bytes; they exclude ingress envelope/signature overhead. Routing counts classify logical messages by actual installed subnet. Aggregate Reactor physical batch counts include both same-subnet and cross-subnet transport; unavailable physical XNet stream byte counters are left null.', '',
    'Population uses batched admin reducer operations outside measurement. Histories begin empty for the first rate; later rates reuse drained populated state unless `--fresh-per-rate` is selected. Eviction counts and sampled full-window counts are in JSON; populated registration counts do not imply every history is full.', '',
    'All arrivals, measurement windows, drain rounds, per-subnet counters, observed channel popularity, topology, source/toolchain hashes, scheduler profiles when available, and sampled correctness results are retained in adjacent JSON files.', '',
  ].join('\n');
}
