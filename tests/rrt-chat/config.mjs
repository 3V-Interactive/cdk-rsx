import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('./', import.meta.url));
const integer = (value, name, minimum = 1) => {
  const result = Number(value);
  assert.ok(Number.isSafeInteger(result) && result >= minimum, `${name} must be an integer >= ${minimum}`);
  return result;
};
export function parseOptions(argv = process.argv.slice(2)) {
  const values = new Map();
  for (const arg of argv) {
    const match = /^--([^=]+)=(.+)$/.exec(arg);
    assert.ok(match, `Expected --name=value: ${arg}`);
    values.set(match[1], match[2]);
  }
  const defaults = {
    subnets: 2, 'canisters-per-subnet': 2, users: 64, channels: 32, seed: 42,
    'round-ms': 333, 'max-drain-rounds': 300, 'population-batch': 2000,
    'batch-items': 1024, 'instruction-budget': '500000000', concurrency: 4096,
    'batch-bytes': 1900000, callbacks: 40,
    'pocket-ic': process.env.POCKET_IC_BIN ?? resolve(root, '../../cdk-rsx/ver1/tmp/pocketic16/pocket-ic'),
    'build-dir': resolve(root, '../tmp/rrt-chat-build'),
    'results-dir': resolve(root, '../tmp/rrt-chat-results'),
  };
  for (const key of values.keys()) assert.ok(Object.hasOwn(defaults, key), `Unknown option --${key}`);
  const get = key => values.get(key) ?? defaults[key];
  const number = key => integer(get(key), key, key === 'seed' ? 0 : 1);
  const options = {
    subnets: number('subnets'), canistersPerSubnet: number('canisters-per-subnet'),
    populations: [number('users')], channels: number('channels'), seed: number('seed'),
    roundMillis: number('round-ms'), maxDrainRounds: number('max-drain-rounds'),
    populationBatch: number('population-batch'), batchItems: number('batch-items'),
    instructionBudget: BigInt(get('instruction-budget')), concurrency: number('concurrency'),
    batchBytes: number('batch-bytes'), callbacks: number('callbacks'),
    binary: resolve(String(get('pocket-ic'))), artifactDirectory: resolve(String(get('build-dir'))),
    resultDirectory: resolve(String(get('results-dir'))),
  };
  options.canisters = options.subnets * options.canistersPerSubnet;
  assert.ok(options.subnets >= 2 && options.canistersPerSubnet >= 2);
  assert.ok(options.populations[0] >= options.canisters * 4 && options.channels >= 16);
  assert.ok(options.batchItems <= 1024 && options.concurrency <= 4096 && options.populationBatch <= 2000);
  assert.ok(options.batchBytes >= 1024 && options.batchBytes <= 1900000);
  assert.ok(options.callbacks >= 6 && options.callbacks <= 256);
  assert.ok(options.instructionBudget > 0n && options.instructionBudget <= 18446744073709551615n);
  return options;
}
