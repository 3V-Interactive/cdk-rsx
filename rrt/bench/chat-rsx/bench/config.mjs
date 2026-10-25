import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const integer = (value, name, minimum = 1) => {
  const n = Number(value);
  assert.ok(Number.isSafeInteger(n) && n >= minimum, `${name} must be an integer >= ${minimum}`);
  return n;
};
export function parseOptions(argv = process.argv.slice(2)) {
  const values = new Map();
  for (const arg of argv) {
    assert.ok(arg.startsWith('--'), `Unexpected argument: ${arg}`);
    const equal = arg.indexOf('=');
    values.set(arg.slice(2, equal < 0 ? undefined : equal), equal < 0 ? true : arg.slice(equal + 1));
  }
  const smoke = values.has('smoke');
  const get = (key, fallback) => values.get(key) ?? fallback;
  const list = (key, fallback) => String(get(key, fallback)).split(',').map(v => integer(v, key));
  const options = {
    smoke, help: values.has('help'), subnets: integer(get('subnets', 8), 'subnets'),
    canistersPerSubnet: integer(get('canisters-per-subnet', 8), 'canisters-per-subnet'),
    populations: list('users', smoke ? '256' : '100000,500000,1000000,2000000'),
    channels: integer(get('channels', 2000), 'channels'), seed: integer(get('seed', 42), 'seed', 0),
    payloadBytes: integer(get('payload-bytes', 128), 'payload-bytes', 0),
    ratesPerSubnet: list('rates-per-subnet', smoke ? '50' : '250,500,1000,1500,2000,2500,3000'),
    roundMillis: integer(get('round-ms', 333), 'round-ms'),
    warmupRounds: integer(get('warmup-rounds', smoke ? 0 : 20), 'warmup-rounds', 0),
    measureRounds: integer(get('measure-rounds', smoke ? 2 : 80), 'measure-rounds'),
    maxDrainRounds: integer(get('max-drain-rounds', 300), 'max-drain-rounds'),
    populationBatch: integer(get('population-batch', 2000), 'population-batch'),
    batchItems: integer(get('batch-items', 1024), 'batch-items'),
    instructionBudget: BigInt(get('instruction-budget', 500_000_000)),
    concurrency: integer(get('concurrency', 4096), 'concurrency'),
    batchBytes: integer(get('batch-bytes', 1_900_000), 'batch-bytes'),
    callbacks: integer(get('callbacks', 40), 'callbacks'),
    submitConcurrency: integer(get('submit-concurrency', 64), 'submit-concurrency'),
    readConcurrency: integer(get('read-concurrency', 64), 'read-concurrency'),
    statusSample: integer(get('status-sample', smoke ? 2048 : 256), 'status-sample'),
    backlogToleranceFraction: Number(get('backlog-tolerance-fraction', '0.01')),
    maxP95Millis: integer(get('max-p95-ms', 15_000), 'max-p95-ms'),
    reusePopulation: !values.has('fresh-per-rate'),
    stopAtOverload: values.has('stop-at-overload'),
    populationOnly: values.has('population-only'),
    binary: resolve(String(get('pocket-ic', process.env.POCKET_IC_BIN ?? resolve(root, '../../../cdk-rsx/ver1/tmp/pocketic16/pocket-ic')))),
    artifactDirectory: resolve(String(get('build-dir', resolve(root, '../../tmp/chat-rsx')))),
    resultDirectory: resolve(String(get('results-dir', resolve(root, '../../../research/benchmarks/chat/results')))),
  };
  assert.ok(options.channels >= 1 && options.populations.every(n => n >= 2), 'At least two users are needed for DMs');
  assert.ok(options.batchItems <= 1024 && options.concurrency <= 4096);
  assert.ok(options.populationBatch <= 2000, 'The actor accepts at most 2,000 user/channel population records per call');
  assert.ok(options.batchBytes >= 1024 && options.batchBytes <= 1_900_000);
  assert.ok(options.callbacks >= 6 && options.callbacks <= 256);
  assert.ok(options.submitConcurrency <= 256 && options.readConcurrency <= 256, 'Host I/O concurrency must be <= 256');
  assert.ok(options.instructionBudget > 0n && options.instructionBudget <= 18_446_744_073_709_551_615n);
  assert.ok(Number.isFinite(options.backlogToleranceFraction) && options.backlogToleranceFraction >= 0 && options.backlogToleranceFraction <= 0.1);
  options.canisters = options.subnets * options.canistersPerSubnet;
  assert.ok(options.populations.every(n => n >= options.canisters), 'Use at least one user per canister');
  const known = new Set(['smoke', 'help', 'subnets', 'canisters-per-subnet', 'users', 'channels', 'seed', 'payload-bytes',
    'rates-per-subnet', 'round-ms', 'warmup-rounds', 'measure-rounds', 'max-drain-rounds', 'population-batch', 'batch-items',
    'instruction-budget', 'concurrency', 'batch-bytes', 'callbacks', 'status-sample', 'backlog-tolerance-fraction', 'max-p95-ms',
    'fresh-per-rate', 'stop-at-overload', 'population-only', 'pocket-ic', 'build-dir', 'results-dir', 'submit-concurrency', 'read-concurrency']);
  for (const key of values.keys()) assert.ok(known.has(key), `Unknown option --${key}`);
  return options;
}

export const help = `Run with node bench/benchmark.mjs --smoke first.
Defaults: 8 subnets x 8 canisters; 2,000 channels; populations 100k, 500k, 1m, 2m.
  --users=100000,500000                  Registered users to populate
  --rates-per-subnet=250,500,1000,3000   Offered message ingress/second/subnet
  --round-ms=333                       Explicit assumed block duration (integer ms)
  --warmup-rounds=20 --measure-rounds=80 --max-drain-rounds=300
  --population-batch=2000 --payload-bytes=128
  --subnets=8 --canisters-per-subnet=8   Smaller topology only for diagnosis
  --batch-items=1024 --instruction-budget=500000000 --concurrency=4096
  --batch-bytes=1900000 --callbacks=40
  --submit-concurrency=64 --read-concurrency=64  Host HTTP I/O only
  --status-sample=256 --max-p95-ms=15000 --backlog-tolerance-fraction=0.01
  --fresh-per-rate                     Reinstall/repopulate for each offered rate
  --stop-at-overload                   Stop a population's rate sweep on overload
  --population-only                   Populate and verify counts without load
  --pocket-ic=/path/to/pocket-ic-server --build-dir=build --results-dir=/path/to/run-evidence

333 ms means 3.003 blocks/second; it is an assumption, not measured IC block time.
Rates are offered load, not a promise of admission or sustainable delivery.
`; 
