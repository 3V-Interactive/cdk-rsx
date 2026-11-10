// PocketIC's custom trace endpoints are absent from @dfinity/pic 0.16.1 types.
// This helper submits each operation once, then reads an accepted operation ID.
import assert from 'node:assert/strict';
import {setTimeout as delay} from 'node:timers/promises';

export class PicHttp {
  constructor(server, instanceId, timeoutMs = 900_000) {
    this.server = server.replace(/\/$/, '');
    assert.ok(Number.isSafeInteger(instanceId) && instanceId >= 0);
    this.instance = `/instances/${instanceId}`;
    this.timeoutMs = timeoutMs;
  }

  async raw(method, path, body) {
    const deadline = Date.now() + this.timeoutMs;
    const response = await fetch(this.server + path, {
      method,
      headers: {'Content-Type': 'application/json'},
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(this.timeoutMs),
    });
    const raw = await response.text();
    if (response.status === 200) return raw;
    // A failed initial POST has unknown acceptance. Never silently repeat it.
    assert.equal(response.status, 202, `${method} ${path}: HTTP ${response.status}: ${raw}`);
    const accepted = JSON.parse(raw);
    assert.equal(typeof accepted.state_label, 'string');
    assert.equal(typeof accepted.op_id, 'string');
    const result = `/read_graph/${encodeURIComponent(accepted.state_label)}/${encodeURIComponent(accepted.op_id)}`;
    while (Date.now() < deadline) {
      let read;
      try {
        read = await fetch(this.server + result, {
          signal: AbortSignal.timeout(Math.min(30_000, deadline - Date.now())),
        });
      } catch {
        await delay(10);
        continue;
      }
      const output = await read.text();
      if (read.status === 200) return output;
      assert.ok([202, 404].includes(read.status), `Result read HTTP ${read.status}: ${output}`);
      await delay(10);
    }
    throw new Error(`Accepted operation timed out; do not resubmit: ${result}`);
  }

  postRaw(path, body) { return this.raw('POST', this.instance + path, body); }
  async post(path, body) { return JSON.parse(await this.postRaw(path, body)); }
  async get(path) { return JSON.parse(await this.raw('GET', this.instance + path)); }
}

export const traceCanister = principal => ({
  canister_id: Buffer.from(principal.toUint8Array()).toString('base64'),
});

export function exactCycles(raw) {
  // The pinned server emits a JSON u128 number; JSON.parse would round it.
  const match = /^\s*\{\s*"cycles"\s*:\s*(0|[1-9][0-9]*)\s*\}\s*$/.exec(raw);
  assert.ok(match, 'Unexpected get_cycles response; preserve raw before changing parser');
  return BigInt(match[1]);
}
