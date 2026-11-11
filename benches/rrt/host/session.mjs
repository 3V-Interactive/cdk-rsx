import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {createSession} from '../../../tests/pocketic/session.mjs';
export async function session(options, {binary, roundInstructions, nonDtsInstructions} = {}) {
  assert.ok(!roundInstructions && !nonDtsInstructions, 'Matched runs use standard replica instruction limits');
  return createSession({binary: binary || process.env.POCKET_IC_BIN || fileURLToPath(new URL('../../../cdk-rsx/tmp/pocketic16/pocket-ic', import.meta.url)),
    stateDirectory: process.env.CDK_RSX_BENCH_TMPDIR || new URL('../tmp/state/', import.meta.url),
    subnets: options.application.length, processingTimeoutMs: options.processingTimeoutMs});
}
