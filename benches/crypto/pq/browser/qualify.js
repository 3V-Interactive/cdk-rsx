'use strict';

// The page creates frames before starting the timer. Post every request to
// one signer before awaiting any reply. Worker execution is still serial.
function burst(worker, op, startId, count) {
    const frames = Array.from({ length: count }, (_, i) => frame(startId + i));
    return new Promise((resolve, reject) => {
        const replies = [];
        const sent = [];
        worker.onerror = event => reject(Error(event.message));
        worker.onmessage = ({ data }) => {
            const end = now();
            if (data.error || data.index !== replies.length || data.out?.length !== 2420) {
                return reject(Error(data.error || "missing or unordered reply"));
            }
            data.elapsed = end - sent[data.index];
            replies.push(data);
            if (replies.length === count) resolve({ replies, elapsed: end - sent[0] });
        };
        frames.forEach((input, index) => {
            sent.push(now());
            worker.postMessage({ op, input, index }, [input.buffer]);
            check(input.byteLength === 0, "missing burst transfer");
        });
    });
}

function record(id, signature, key) {
    check(signature.length === 2420 && key.length === 1312, "record shape");
    const row = new Uint8Array(3996);
    row.set(frame(id));
    row.set(signature, 264);
    row.set(key, 2684);
    return row;
}

// Run outside all signing timers. Identical public bytes go to two separate
// Wasm instances and, with the expected per-row mask, the native CLI.
async function replay(verifiers, batches) {
    const chunks = [];
    for (const { rows, mask = (1 << rows.length) - 1 } of batches) {
        const data = new Uint8Array(3996 * rows.length);
        rows.forEach((row, i) => data.set(row, 3996 * i));
        for (const arm of arms) {
            const result = await request(verifiers[arm], 'batch', data.slice());
            check(result.mask === mask, arm + " verdict " + result.mask + " expected " + mask);
        }
        chunks.push(Uint8Array.of(rows.length, mask, mask >> 8), data);
    }
    const body = await new Blob(chunks).arrayBuffer();
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', body));
    const hash = Array.from(digest, b => b.toString(16).padStart(2, '0')).join('');
    const response = await fetch('/corpus', { method: 'POST', headers: { 'X-SHA256': hash }, body });
    check(response.ok, "native replay upload");
}

async function lifecycle(arm, verifiers) {
    const rows = [];
    let worker;
    const call = (op, input) => request(worker, op, input);
    async function signAs(seed, ...ids) {
        const key = (await call('setup', seed.slice())).out;
        for (const id of ids) rows.push(record(id, (await call('sign', frame(id))).out, key));
        return key;
    }
    await withSeed(async a => {
        worker = new Worker('/worker.js');
        try {
            await call('load', arm);
            const first = await signAs(a, 1000001);
            await withSeed(async b => {
                const rotated = await signAs(b, 1000002, 1000003);
                check(!equal(first, rotated), "rotation retained old key");
            });
            await call('close');
            worker.terminate();
            worker = new Worker('/worker.js');
            await call('load', arm);
            await call('sign', frame(1000001)).then(
                () => { throw Error("restart retained key"); },
                error => check(error.message === "sign Error: signing failed", "unexpected restart error")
            );
            check(equal(first, await signAs(a, 1000001)), "restart import changed key");
            check(!equal(rows[0], rows[3]), "hedged signatures repeated");
            await withSeed(c => signAs(c, 1000004));
            await call('close');
        } finally {
            worker.terminate();
        }
    });

    // A/B, B/A, C. The second pair and odd tail reuse the first pair's
    // workspace. Each mutation changes exactly one verdict.
    const batches = [{ rows }];
    for (const lane of [0, 1, 4]) {
        for (const mutate of [
            r => { r[0] ^= 1; },                         // message
            r => { r[256] ^= 1; },                       // context
            r => { r[264] ^= 1; },                       // challenge
            r => { r[2683] = 255; },                     // malformed hint count
            r => r.set(rows[lane === 0 ? 1 : 0].subarray(2684), 2684),
        ]) {
            const changed = rows.slice();
            changed[lane] = rows[lane].slice();
            mutate(changed[lane]);
            batches.push({ rows: changed, mask: 31 ^ (1 << lane) });
        }
    }
    batches.push({ rows }); // Fresh valid batch after the invalid tail.
    await replay(verifiers, batches);
}

async function measure(arm, index, repeat, seed, samples, verifiers) {
    const batches = [];
    let id = index * (1 + repeat * 16);
    const start = now();
    const worker = new Worker('/worker.js');
    let key;
    try {
        const load = await request(worker, 'load', arm);
        samples.ready.push(now() - start);
        samples.initialBytes.push(load.memory);
        const setup = await request(worker, 'setup', seed.slice());
        key = setup.out;
        const cold = await request(worker, 'sign', frame(id));
        samples.cold.push(now() - start);
        samples.firstSign.push(cold.sign);
        batches.push({ rows: [record(id++, cold.out, key)] });
        for (let round = 0; round < repeat; ++round) {
            // Rotate position within each round to distribute early tiering.
            for (let i = 0; i < 3; ++i) {
                const count = [1, 5, 10][(index + round + i) % 3];
                const stats = samples[count];
                const signed = await burst(worker, 'sign', id, count);
                const echo = await burst(worker, 'echo', id, count);
                stats.burst.push(signed.elapsed);
                stats.echoBurst.push(echo.elapsed);
                const rows = signed.replies.map((reply, j) => {
                    const control = echo.replies[j];
                    check(equal(control.out.subarray(0, 264), frame(id + j)), "echo order");
                    check(reply.copied === 2684, "sign copy accounting");
                    stats.sign.push(reply.sign);
                    stats.roundTrip.push(reply.elapsed);
                    stats.queuedHandoff.push(reply.elapsed - reply.service);
                    stats.handoff.push(control.elapsed);
                    stats.copiedBytes.push(reply.copied);
                    return record(id + j, reply.out, key);
                });
                // WebAssembly.Memory cannot shrink during a worker's lifetime.
                stats.peakBytes.push(signed.replies.at(-1).memory);
                batches.push({ rows });
                id += count;
            }
        }
        await request(worker, 'close');
    } finally {
        worker.terminate();
    }
    await replay(verifiers, batches);
    return key;
}

async function qualify(workers, repeat) {
    const results = {};
    const verifiers = {};
    try {
        for (const arm of arms) {
            const samples = { ready: [], initialBytes: [], cold: [], firstSign: [] };
            for (const n of [1, 5, 10]) {
                samples[n] = {
                    sign: [], roundTrip: [], queuedHandoff: [], handoff: [], copiedBytes: [],
                    burst: [], echoBurst: [], peakBytes: [],
                };
            }
            results[arm] = samples;
            verifiers[arm] = new Worker('/worker.js');
            await request(verifiers[arm], 'load', arm);
        }
        for (const arm of arms) await lifecycle(arm, verifiers);
        for (let i = 0; i < workers; ++i) {
            await withSeed(async seed => {
                let key;
                for (const arm of i % 2 ? ['simd', 'scalar'] : arms) {
                    const current = await measure(arm, i, repeat, seed, results[arm], verifiers);
                    if (key) check(equal(key, current), "unmatched signer keys");
                    key = current;
                }
            });
        }
        for (const arm of arms) await request(verifiers[arm], 'close');
        return { workers, repeat, results };
    } finally {
        for (const verifier of Object.values(verifiers)) verifier.terminate();
    }
}
