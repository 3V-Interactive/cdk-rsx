import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {createSession} from '../../../tests/pocketic/session.mjs';

export async function createBenchmarkSession(options) {
  const session = await createSession({...options, libraryPath: null});
  const {pic} = session;
  const getTime = pic.getTime.bind(pic);
  pic.getTime = async () => {
    const raw = await getTime(), millis = Math.round(raw);
    assert.ok(Math.abs(raw - millis) < 0.001, 'Unexpected nonintegral benchmark clock');
    return millis;
  };
  return session;
}

export async function session(options, {binary, roundInstructions, nonDtsInstructions} = {}) {
  assert.ok(!roundInstructions && !nonDtsInstructions, 'Matched runs use standard replica instruction limits');
  return createBenchmarkSession({binary: binary || process.env.POCKET_IC_BIN || fileURLToPath(new URL('../../../cdk-rsx/tmp/pocketic16/pocket-ic', import.meta.url)),
    stateDirectory: process.env.CDK_RSX_BENCH_TMPDIR || new URL('../tmp/state/', import.meta.url),
    subnets: options.application.length, processingTimeoutMs: options.processingTimeoutMs});
}
