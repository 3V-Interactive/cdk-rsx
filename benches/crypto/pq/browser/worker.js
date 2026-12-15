// Only synchronous signing or echo requests can be queued in bursts.
let api;
let held = false;
const now = () => performance.now();
const check = (condition, name) => { if (!condition) throw Error(name); };
const bytes = (ptr, size) => new Uint8Array(api.memory.buffer, ptr(), size);
const seed = () => bytes(api.seed, 32);
const rnd = () => bytes(api.rnd, 32);
const publicKey = () => bytes(api.public, 1312);
const signature = () => bytes(api.signature, 2420);
const empty = array => array.every(byte => byte === 0);

async function load(arm) {
    check(crossOriginIsolated, "worker isolation");
    const start = now();
    const response = await fetch('/' + arm + '.wasm', { cache: 'no-store' });
    check(response.ok, "module fetch");
    const data = await response.arrayBuffer();
    const fetched = now();
    const module = await WebAssembly.compile(data);
    check(!WebAssembly.Module.imports(module).length, "unexpected imports");
    api = new WebAssembly.Instance(module).exports;
    const ready = now();
    const simd = Number(arm === 'simd');
    check(api.wasm32_simd128() === simd && api.simd_ntt() === simd, "wrong build");
    return { fetch: fetched - start, compileInstantiate: ready - fetched, load: ready - start };
}

function setup(input) {
    check(input.length === 32, "seed length");
    seed().set(input);
    input.fill(0);
    try {
        const start = now();
        api.keygen();
        const generated = now();
        check(api.import_key(32, 1312), "import");
        const imported = now();
        return { keygen: generated - start, importKey: imported - generated, out: publicKey().slice() };
    } finally {
        seed().fill(0);
    }
}

function setMessage(input) {
    check(input.length === 264, "request length");
    bytes(api.message, 256).set(input.subarray(0, 256));
    bytes(api.context, 256).set(input.subarray(256));
    return input.byteLength;
}

// The caller supplies rnd directly into linear memory, including on first use.
// Erase partial writes even when the entropy provider throws.
function sign(fill = array => crypto.getRandomValues(array), contextLength = 8) {
    signature().fill(0);
    try {
        fill(rnd());
        return api.sign(contextLength);
    } finally {
        rnd().fill(0);
    }
}

function verify(input) {
    check(input.length === 3996, "verification length");
    setMessage(input.subarray(0, 264));
    signature().set(input.subarray(264, 2684));
    publicKey().set(input.subarray(2684));
    const start = now();
    const sdk = api.verify(8, 2420, false);
    const verified = now();
    const reference = api.verify(8, 2420, true);
    const end = now();
    check(sdk && reference, "valid signature rejected");
    return { verify: verified - start, rustCrypto: end - verified };
}

function clear() {
    api.clear_key();
    check(empty(seed()) && empty(rnd()) && empty(signature()), "uncleared buffers");
    check(!api.sign(8) && empty(signature()), "signed after teardown");
}

function faults() {
    check(!api.sign(8), "stale key on reload");
    crypto.getRandomValues(seed());
    api.keygen();
    for (const [s, p] of [[31, 1312], [33, 1312], [32, 1311], [32, 1313], [32, 1312]]) {
        check(api.import_key(32, 1312), "valid import");
        if (s === 32 && p === 1312) publicKey()[0] ^= 1;
        check(!api.import_key(s, p) && !api.sign(8), "bad import or stale key");
        if (s === 32 && p === 1312) publicKey()[0] ^= 1;
    }
    check(api.import_key(32, 1312), "import recovery");
    seed().fill(0);
    check(sign(), "sign before loss");
    const first = signature().slice();
    const lost = Error("simulated entropy loss");
    try {
        sign(array => { array.fill(123, 0, 16); throw lost; });
        throw Error("entropy fallback");
    } catch (error) {
        if (error !== lost) throw error;
    }
    check(empty(rnd()) && empty(signature()), "partial randomness or stale output");
    check(!sign(undefined, 256) && empty(signature()), "oversize context");
    check(sign(), "signing recovery");
    const recovered = signature();
    check(first.some((byte, i) => byte !== recovered[i]), "repeated signature");
    for (const reference of [false, true]) {
        const valid = () => api.verify(8, 2420, reference);
        check(valid(), "control");
        check(!api.verify(256, 2420, reference) && !api.verify(8, 2419, reference)
            && !api.verify(8, 2421, reference), "invalid lengths");
        for (const array of [bytes(api.message, 256), bytes(api.context, 256), publicKey(),
                             signature(), signature().subarray(2419)]) {
            array[0] ^= 1;
            check(!valid(), "accepted mutation");
            array[0] ^= 1;
            check(valid(), "failed recovery");
        }
    }
    clear();
    return {};
}

async function dispatch(op, input) {
    if (held) check(op === 'cancel' || op === 'release', "result pending");
    switch (op) {
        case 'load': return load(input);
        case 'faults': return faults();
        case 'setup': return setup(input);
        case 'echo': {
            const out = new Uint8Array(2420);
            out.set(input);
            return { out };
        }
        case 'sign':
        case 'hold': {
            const staged = setMessage(input);
            const start = now();
            check(sign(), "signing failed");
            const elapsed = now() - start;
            check(empty(rnd()) && empty(seed()), "caller bytes retained");
            if (op === 'hold') {
                held = true;
                return {};
            }
            const out = signature().slice();
            return { sign: elapsed, out, copied: staged + out.byteLength };
        }
        case 'cancel':
            check(held, "no pending result");
            held = false;
            clear();
            return {};
        case 'release':
            if (!held) return {};
            held = false;
            return { out: signature().slice() };
        case 'verify': return verify(input);
        case 'batch': {
            const count = input.length / 3996;
            check(Number.isInteger(count) && count >= 1 && count <= 10, "batch size");
            bytes(api.records, input.length).set(input);
            return { mask: api.verify_batch(count) };
        }
        case 'close': {
            clear();
            const memory = new Uint8Array(api.memory.buffer);
            api = null; // No more Wasm calls after overwriting the entire instance.
            memory.fill(0);
            check(empty(memory), "linear memory wipe");
            return { memory: memory.length };
        }
        default: throw Error("unknown operation");
    }
}

onmessage = async ({ data: { op, input, index } }) => {
    const received = now();
    try {
        const reply = await dispatch(op, input);
        reply.index = index;
        if (api) reply.memory = api.memory.buffer.byteLength;
        if (index !== undefined) reply.service = now() - received;
        postMessage(reply, reply.out ? [reply.out.buffer] : []);
        if (reply.out) check(reply.out.byteLength === 0, "missing reply transfer");
    } catch (error) {
        postMessage({ error: op + ' ' + error });
    }
};
