'use strict';

const arms = ['scalar', 'simd'];
const now = () => performance.now();
const check = (condition, name) => { if (!condition) throw Error(name); };
const equal = (a, b) => a.length === b.length && a.every((byte, i) => byte === b[i]);

function request(worker, op, input) {
    return new Promise((resolve, reject) => {
        worker.onerror = event => reject(Error(event.message));
        worker.onmessage = ({ data }) => data.error ? reject(Error(data.error)) : resolve(data);
        const transfer = input instanceof Uint8Array;
        worker.postMessage({ op, input }, transfer ? [input.buffer] : []);
        if (transfer) check(input.byteLength === 0, "missing transfer");
    });
}

function frame(id) {
    const data = Uint8Array.from({ length: 264 }, (_, i) => i);
    new DataView(data.buffer).setUint32(0, id, true);
    data.set(new TextEncoder().encode('pq-bench'), 256);
    return data;
}

async function verify(worker, key, message, signature) {
    check(signature.length === 2420, "signature size");
    const payload = new Uint8Array(3996);
    payload.set(message);
    payload.set(signature, 264);
    payload.set(key, 2684);
    return request(worker, 'verify', payload);
}

async function withSeed(use, fill = array => crypto.getRandomValues(array)) {
    const seed = new Uint8Array(32);
    try {
        fill(seed);
        await use(seed);
    } finally {
        seed.fill(0);
    }
}

const pendingAtReload = [];
async function beforeReload() {
    // Cancel after computation and before release. Synchronous Wasm has no
    // mid-call cancellation point. Leave a second result pending at reload.
    for (const arm of arms) {
        const worker = new Worker('/worker.js');
        const call = (op, input) => request(worker, op, input);
        await call('load', arm);
        await call('setup', crypto.getRandomValues(new Uint8Array(32)));
        check(!(await call('hold', frame(1))).out, "early release");
        check(!(await call('cancel')).out && !(await call('release')).out, "cancelled release");
        const setup = await call('setup', crypto.getRandomValues(new Uint8Array(32)));
        await call('hold', frame(2));
        await verify(worker, setup.out, frame(2), (await call('release')).out);
        await call('hold', frame(3));
        pendingAtReload.push(worker);
    }
    sessionStorage.setItem('reload', '1');
    location.reload();
}

async function preflight() {
    check(performance.getEntriesByType('navigation')[0].type === 'reload', "reload skipped");
    const lost = Error("simulated seed failure");
    let partial;
    try {
        await withSeed(() => { throw Error("seed fallback"); }, array => {
            partial = array;
            array.fill(123, 0, 16);
            throw lost;
        });
        throw Error("seed failure ignored");
    } catch (error) {
        if (error !== lost) throw error;
    }
    check(partial.every(byte => byte === 0), "partial seed retained");
    for (const arm of arms) {
        const worker = new Worker('/worker.js');
        try {
            await request(worker, 'load', arm);
            check(!(await request(worker, 'release')).out, "result survived reload");
            await request(worker, 'faults');
            await request(worker, 'close');
        } finally {
            worker.terminate();
        }
    }
}

async function trial(arm, trialIndex, repeat, seed, samples) {
    const start = now();
    const worker = new Worker('/worker.js');
    const call = (op, input) => request(worker, op, input);
    try {
        const load = await call('load', arm);
        samples.ready.push(now() - start);
        samples.load.push(load.load);
        samples.fetch.push(load.fetch);
        samples.compileInstantiate.push(load.compileInstantiate);
        const setup = await call('setup', seed.slice());
        check(setup.out.length === 1312, "public key size");
        samples.keygen.push(setup.keygen);
        samples.importKey.push(setup.importKey);
        for (let i = 0; i <= repeat; ++i) {
            const message = frame(trialIndex * (repeat + 1) + i);
            const input = message.slice();
            const then = now();
            const signed = await call('sign', input);
            const elapsed = now() - then;
            samples[i ? 'repeatSign' : 'firstSign'].push(signed.sign);
            samples[i ? 'repeatRoundTrip' : 'firstRoundTrip'].push(elapsed);
            const result = await verify(worker, setup.out, message, signed.out);
            samples.verify.push(result.verify);
            samples.rustCrypto.push(result.rustCrypto);

            const copy = message.slice();
            const echoStart = now();
            const echo = await call('echo', copy);
            samples.transfer.push(now() - echoStart);
            check(echo.out.length === 2420 && equal(message, echo.out.subarray(0, 264)), "echo");
        }
        // Wasm memory can grow but cannot shrink within this instance.
        const end = await call('close');
        samples.initialBytes.push(load.memory);
        samples.finalBytes.push(end.memory);
        samples.growthBytes.push(end.memory - load.memory);
        return setup.out;
    } finally {
        worker.terminate();
    }
}

async function compare(workers, repeat) {
    const results = {};
    for (const arm of arms) {
        results[arm] = {
            ready: [], load: [], fetch: [], compileInstantiate: [], keygen: [], importKey: [],
            firstSign: [], repeatSign: [], firstRoundTrip: [], repeatRoundTrip: [],
            verify: [], rustCrypto: [], transfer: [], initialBytes: [], finalBytes: [], growthBytes: [],
        };
    }
    const tasks = [];
    const windows = [];
    const keys = new Uint8Array(1312 * workers);
    const observer = new PerformanceObserver(list => tasks.push(...list.getEntries()));
    check(PerformanceObserver.supportedEntryTypes.includes('longtask'), "long tasks unavailable");
    observer.observe({ type: 'longtask' });
    for (let i = 0; i < workers; ++i) {
        // Fresh *test* seed for each matched pair. No signing randomness is shared.
        await withSeed(async seed => {
            let publicKey;
            for (const arm of i % 2 ? ['simd', 'scalar'] : arms) {
                const start = now();
                const key = await trial(arm, i, repeat, seed, results[arm]);
                windows.push({ arm, start, end: now() });
                if (publicKey) check(equal(publicKey, key), "mismatched keys");
                publicKey = key;
            }
            keys.set(publicKey, i * 1312);
        });
    }
    await new Promise(resolve => setTimeout(resolve, 0));
    tasks.push(...observer.takeRecords());
    observer.disconnect();
    const longTasks = tasks.map(({ startTime, duration }) => ({
        arm: windows.find(w => startTime >= w.start && startTime < w.end)?.arm ?? 'between',
        duration,
    }));
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', keys));
    const keysSha256 = Array.from(digest, b => b.toString(16).padStart(2, '0')).join('');
    return { workers, repeat, results, longTasks, keysSha256 };
}

function report(result) {
    return fetch('/result', {
        method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(result),
    });
}

async function run() {
    check(crossOriginIsolated, "page isolation");
    if (!sessionStorage.getItem('reload')) return beforeReload();
    await preflight();
    const params = new URLSearchParams(location.search);
    const benchmark = params.has('qualify') ? qualify : compare;
    await report(await benchmark(Number(params.get('workers')), Number(params.get('repeat'))));
}

run().catch(error => report({ error: String(error), stack: error.stack }));
