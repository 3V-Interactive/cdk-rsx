import assert from 'node:assert/strict';
import {writeFile} from 'node:fs/promises';
import {dirname, join} from 'node:path';
import {gzipSync} from 'node:zlib';
import {DELTA_POCKET_IC_SHA256, traceCall} from '../minima-graph/measurement.mjs';

// The canister trace alone has no scheduler delta. Use a private, quiescent
// server: the system hooks observe the process, even with an instance selected.
export async function traceDeltaCall(session, options) {
  assert.equal(options.expectedCalls, 1, 'Capture one isolated update');
  if (session.receipt.binarySha256 !== DELTA_POCKET_IC_SHA256) return traceCall(session, options);
  assert.equal(session.captureBusy, false, 'Serialize measurement windows');
  session.captureBusy = true;
  const request = async (...args) => JSON.parse(await session.http.raw(...args));
  const prefix = '/api/profiling/runs';
  try {
    const start = await request('POST', prefix, {instance_id: session.instanceId, name: options.label,
      metrics_level: 'none', memory_detail_interval_ms: 0, max_retained_bytes: 16 * 1024 * 1024});
    assert.ok(start.run_id);
    const path = prefix + '/' + encodeURIComponent(start.run_id);
    try {
      let measured;
      try {
        // Keep profiler setup, stop and download outside the call's latency.
        session.captureBusy = false;
        measured = await traceCall(session, options);
      } finally {
        session.captureBusy = true;
        await request('POST', path + '/stop', {});
      }
      const rounds = await request('GET', path + '/rounds?limit=1000');
      const events = await request('GET', path + '/events?component=ic.execution.wasm&limit=1000');
      const systemProfile = {instanceId: session.instanceId, canisterId: options.canisterId.toText(),
        runId: start.run_id, traceSha256: measured.metadata.rawSha256, rounds, events};
      const systemProfilePath = join(dirname(measured.tracePath), 'system-profile.json.gz');
      await writeFile(systemProfilePath, gzipSync(JSON.stringify(systemProfile)), {flag: 'wx'});
      return {...measured, systemProfile, systemProfilePath};
    } finally {
      await session.http.raw('DELETE', path);
    }
  } finally {
    session.captureBusy = false;
  }
}
