import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile, writeFile, mkdir} from 'node:fs/promises';
import {createReadStream} from 'node:fs';
import {join} from 'node:path';
import {parseOptions, help} from './config.mjs';
import {createSession} from '../../../../tests/pocketic/session.mjs';
import {installGroup, populate, owner} from './support.mjs';
import {createWorkload} from './workload.mjs';
import {runLoad} from './load.mjs';
import {verifyRun} from './verify.mjs';
import {json} from './metrics.mjs';
import {saveJson, markdownReport} from './report.mjs';
import {verifyBuild} from '../../../../tests/pocketic/verify-build.mjs';
import {resources} from '../../../../tests/pocketic/resources.mjs';
import {instructionProfiles, profileDelta} from '../../../../tests/pocketic/instruction-profile.mjs';

const options = parseOptions();
if (options.help) {console.log(help); process.exit(0)}
for (const name of ['REACTOR_PROFILE_ROUND_INSTRUCTIONS', 'REACTOR_PROFILE_NON_DTS_INSTRUCTIONS']) {
  assert.ok(!process.env[name], `${name} must be unset for standard benchmark runs`);
}
const log = value => console.log(JSON.stringify(value, json));
const verified = await verifyBuild(join(options.artifactDirectory, 'manifest.json'));
const buildBytes = await readFile(join(options.artifactDirectory, 'manifest.json'));
const harnessSnapshot = await Promise.all(['benchmark', 'config', 'support', 'workload', 'load', 'metrics', 'verify', 'report', 'io'].map(async name => {
  const path = new URL(`./${name}.mjs`, import.meta.url).pathname;
  const bytes = await readFile(path);
  return {path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex'), source: bytes.toString('utf8')};
}));
for (const relative of ['../../../../tests/pocketic/session.mjs',
  '../../../../tests/pocketic/strict-tick.mjs',
  '../../../../tests/pocketic/resources.mjs',
  '../../../../tests/pocketic/instruction-profile.mjs',
  '../../../../tests/pocketic/verify-build.mjs',
  '../../../../tests/pocketic/package.json',
  '../../../../tests/pocketic/package-lock.json',
  '../../wire-support.mjs', '../../../../tests/pocketic/wire-client.mjs',
  '../../../../tests/pocketic/wire-runtime.mjs', '../../../../tests/pocketic/.generated/wire-runtime.mjs', '../../../../tests/pocketic/.generated/wire-codec.mjs']) {
  const path = new URL(relative, import.meta.url).pathname, bytes = await readFile(path);
  harnessSnapshot.push({path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex'), source: bytes.toString('utf8')});
}
const runId = new Date().toISOString().replaceAll(':', '-').replaceAll('.', '-');
const harness = harnessSnapshot.map(({source, ...file}) => file);
const serverHash = createHash('sha256');
let serverSize = 0;
for await (const chunk of createReadStream(options.binary)) {
  serverSize += chunk.length;
  serverHash.update(chunk);
}
const manifest = {format: 'rrt-chat-matched-benchmark-v1', implementation: verified.manifest.implementation ?? (verified.manifest.compiler && verified.manifest.rts ? 'motoko' : 'unlabelled'), runtimeMetrics: 'Motoko rts counters available only for Motoko artifact; RSX cumulative instructions/live heap unavailable and null; cycle debits are separate', createdAt: new Date().toISOString(), runId,
  server: {path: options.binary, bytes: serverSize, sha256: serverHash.digest('hex')},
  configuration: options, build: verified.manifest, harness,
  harnessSnapshotPath: join(options.resultDirectory, `${runId}-harness.json`),
  host: {node: process.version, platform: process.platform, architecture: process.arch},
  buildManifestSha256: createHash('sha256').update(buildBytes).digest('hex'), verifiedBuildFiles: verified.filesChecked,
  clock: {roundMillis: options.roundMillis, assumedBlocksPerSecond: 1000 / options.roundMillis,
    advancement: 'Exactly one explicit time advance and one single-submission replica tick per round',
    scope: 'PocketIC replica execution; no consensus or real network delay simulation'},
  counting: {message: 'One unique destination reducer commit; excludes sender DM copies, workflow steps and transport result frames',
    ingress: 'One user principal update to the sender-home DCID owner starts one Takt workflow',
    reads: 'Query inspection does not advance benchmark rounds; this run does not measure query throughput',
    latency: 'Destination commit minus workflow admission; excludes ingress queue waiting'},
  limitations: ['Finite-window candidates require longer confirmation runs before claiming saturation',
    'Registered users are populated state; active sampled senders are a separate workload property',
    'Physical XNet bytes and stream occupancy are not exposed by the pinned profiling endpoint'],
};
const runs = [], populations = [];
await mkdir(options.resultDirectory, {recursive: true});
await saveJson(options.resultDirectory, `${runId}-harness.json`, {createdAt: manifest.createdAt, files: harnessSnapshot});
async function saveSummary() {
  await saveJson(options.resultDirectory, `${runId}-summary.json`, {manifest, populations, runs: runs.map(({profiles, series, initialRows, finalRows, sampleResults, ...run}) => run)});
  await writeFile(join(options.resultDirectory, `${runId}-summary.md`), markdownReport({manifest, runs}));
}
for (const userCount of options.populations) {
  let session, group, workload, population, sequence = 0;
  try {
    for (const [rateIndex, ratePerSubnet] of options.ratesPerSubnet.entries()) {
      if (!session || !options.reusePopulation) {
        if (session) await session.shutdown();
        let ticks = 0;
        session = await createSession({binary: options.binary, subnets: options.subnets,
          stateDirectory: new URL('../../../tmp/chat-rsx-state/', import.meta.url),
          observeTick: event => {if (event.kind === 'tick-post') ticks++}});
        group = await installGroup(session.pic, options, value => log({userCount, ...value}));
        workload = createWorkload({canisterIds: group.cells.map(cell => cell.canisterId), userCount,
          channelCount: options.channels, seed: options.seed, payloadBytes: options.payloadBytes,
          canistersPerSubnet: options.canistersPerSubnet});
        population = await populate(group.cells, workload, options, value => log({userCount, ...value}));
        population = {...population, userCount, topology: group.topology, workload: workload.description,
          distribution: workload.summarizePopulation(), resources: await resources(session.pic, group.cells, owner), setupTicks: ticks};
        populations.push(population);
        sequence = 0;
        await saveJson(options.resultDirectory, `${runId}-${userCount}users-${rateIndex}population.json`, {manifest, population});
      }
      if (options.populationOnly) break;
      log({phase: 'load', userCount, ratePerSubnet, warmupRounds: options.warmupRounds, measureRounds: options.measureRounds});
      const profileBefore = await instructionProfiles(session.pic, group.cells);
      const result = await runLoad({pic: session.pic, cells: group.cells, workload, options,
        ratePerSubnet, startSequence: sequence, profile: session.profile, progress: value => log({userCount, ...value})});
      sequence = result.nextSequence;
      const path = join(options.resultDirectory, `${runId}-${userCount}users-${ratePerSubnet}rate-${options.roundMillis}ms.json`);
      const run = {userCount, ...result, resultPath: path, observationStatus: 'profile_pending'};
      runs.push(run);
      const saveRun = () => saveJson(options.resultDirectory, path.slice(options.resultDirectory.length + 1), {manifest, population, run});
      // Persist completed measurement before later host/management observations.
      // A failed inspection must not erase its counts, timings or raw samples.
      await saveRun();
      run.instructionProfile = profileDelta(profileBefore, await instructionProfiles(session.pic, group.cells));
      run.observationStatus = 'verification_pending';
      await saveRun();
      run.verification = await verifyRun({pic: session.pic, cells: group.cells, workload, run, options});
      run.observationStatus = 'resources_pending';
      await saveRun();
      // Management-call execution remains outside the measured/drain interval.
      if (run.finished) run.resourcesAfterDrain = await resources(session.pic, group.cells, owner);
      run.observationStatus = 'complete';
      await saveRun();
      await saveSummary();
      log({phase: 'result', userCount, ratePerSubnet, submitted: run.submitted, committed: run.final.committed,
        measuredCommitsPerSecond: run.sustainability.committedPerSecond,
        qualified: run.sustainability.qualified, reasons: run.sustainability.reasons, resultPath: path});
      if (!run.finished || run.ingressErrors || run.admissionRejected || run.final.failed ||
        (options.stopAtOverload && !run.sustainability.qualified && !options.smoke)) break;
    }
    await saveSummary();
  } catch (error) {
    const failure = {manifest, userCount, error: String(error), stack: error.stack,
      diagnostics: session?.diagnostics(), population, completedRuns: runs.map(run => run.resultPath)};
    const path = await saveJson(options.resultDirectory, `${runId}-${userCount}users-failed.json`, failure);
    log({phase: 'failed', userCount, error: String(error), resultPath: path});
    throw error;
  } finally {if (session) await session.shutdown()}
}
log({phase: 'complete', summary: join(options.resultDirectory, `${runId}-summary.md`), runs: runs.length});
