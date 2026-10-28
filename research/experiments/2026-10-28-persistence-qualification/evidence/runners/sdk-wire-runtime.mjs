// Generated from runtime.ts by node:module stripTypeScriptTypes; do not edit.
export class WireError extends Error {
    code;
    constructor(code){
        super(`wire ${code}`), this.code = code;
    }
}
const fail = (code)=>{
    throw new WireError(code);
};
const utf8 = new TextDecoder('utf-8', {
    fatal: true,
    ignoreBOM: true
});
const utf16 = new TextEncoder();
function object(value, keys) {
    if (!value || typeof value !== 'object' || Array.isArray(value)) return fail('value');
    const own = Reflect.ownKeys(value);
    if (own.length !== keys.length || keys.some((k)=>!Object.hasOwn(value, k))) return fail('value');
    return value;
}
class Budget {
    remaining;
    depth;
    constructor(remaining, depth){
        this.remaining = remaining;
        this.depth = depth;
    }
    visit(depth) {
        if (--this.remaining < 0 || depth > this.depth) fail('limit');
    }
    length(length) {
        if (length > this.remaining) fail('limit');
    }
    bytes(length, depth) {
        if ((this.remaining -= length) < 0 || length > 0 && depth > this.depth) fail('limit');
    }
}
function plainByte(schema) {
    return schema.k === 'u' && schema.bits === 8 && schema.check === undefined && schema.min === undefined && schema.max === undefined;
}
function resolve(schema, types, visit) {
    let seen;
    while(schema.k === 'ref'){
        if (seen?.has(schema.name) || !Object.hasOwn(types, schema.name)) return fail('value');
        visit?.(schema);
        const next = types[schema.name];
        if (next === undefined) return fail('value');
        if (next.k === 'ref') (seen ??= new Set()).add(schema.name);
        schema = next;
    }
    visit?.(schema);
    return schema;
}
function validate(schema, value, checks) {
    if (schema.check !== undefined) {
        if (!Object.hasOwn(checks, schema.check)) fail('value');
        const check = checks[schema.check];
        if (check === undefined) return fail('value');
        check(value);
    }
}
class Writer {
    bytes;
    offset;
    constructor(size, id, direction){
        this.offset = id === null ? 0 : 11;
        this.bytes = new Uint8Array(size);
        if (id === null) return;
        this.bytes.set([
            73,
            87
        ]);
        new DataView(this.bytes.buffer).setBigUint64(2, id, true);
        this.bytes[10] = direction;
    }
    byte(value) {
        if (this.offset === this.bytes.length) fail('limit');
        this.bytes[this.offset++] = value;
    }
    varint(value) {
        do {
            const byte = Number(value & 127n);
            value >>= 7n;
            this.byte(value ? byte | 128 : byte);
        }while (value)
    }
    raw(bytes) {
        if (bytes.length > this.bytes.length - this.offset) fail('limit');
        this.bytes.set(bytes, this.offset);
        this.offset += bytes.length;
    }
}
class Reader {
    bytes;
    offset;
    constructor(bytes, offset = 11){
        this.bytes = bytes;
        this.offset = offset;
    }
    byte() {
        const value = this.bytes[this.offset++];
        if (value === undefined) return fail('malformed');
        return value;
    }
    varint(bits) {
        let value = 0n;
        for(let i = 0; i < Math.ceil(bits / 7); i++){
            const byte = this.byte();
            value |= BigInt(byte & 127) << BigInt(i * 7);
            if (!(byte & 128)) {
                if (value >= 1n << BigInt(bits) || i > 0 && byte === 0) return fail('malformed');
                return value;
            }
        }
        return fail('malformed');
    }
    length(max) {
        const n = this.varint(64);
        if (n > BigInt(max)) return fail('limit');
        return Number(n);
    }
    raw(length) {
        if (length > this.bytes.length - this.offset) return fail('malformed');
        const value = this.bytes.subarray(this.offset, this.offset + length);
        this.offset += length;
        return value;
    }
}
function write(s, value, out, budget, depth, types, checks) {
    budget.visit(depth);
    s = resolve(s, types, (schema)=>validate(schema, value, checks));
    const child = (schema, item)=>write(schema, item, out, budget, depth + 1, types, checks);
    switch(s.k){
        case 'nat':
        case 'int':
            {
                if (typeof value !== 'bigint' || s.k === 'nat' && value < 0n) fail('value');
                let n = value;
                if (s.k === 'int') {
                    out.byte(n < 0n ? 1 : 0);
                    if (n < 0n) n = -n;
                }
                const data = [];
                while(n){
                    if (data.length >= out.bytes.length - out.offset) fail('limit');
                    data.push(Number(n & 255n));
                    n >>= 8n;
                }
                out.varint(BigInt(data.length));
                out.raw(Uint8Array.from(data));
                return;
            }
        case 'unit':
            if (value !== null) fail('value');
            return;
        case 'bool':
            if (typeof value !== 'boolean') fail('value');
            out.byte(value ? 1 : 0);
            return;
        case 'u':
        case 'i':
            {
                if (s.bits <= 32 ? typeof value !== 'number' || !Number.isSafeInteger(value) : typeof value !== 'bigint') fail('value');
                const n = BigInt(value), bits = BigInt(s.bits), signed = s.k === 'i';
                const min = signed ? -(1n << bits - 1n) : 0n, max = (1n << bits - (signed ? 1n : 0n)) - 1n;
                if (n < min || n > max) fail('limit');
                if (s.min !== undefined && n < BigInt(s.min) || s.max !== undefined && n > BigInt(s.max)) fail('value');
                if (s.bits === 8) {
                    out.byte(Number(n & 255n));
                    return;
                }
                out.varint(signed ? n << 1n ^ n >> bits - 1n : n);
                return;
            }
        case 'float':
            {
                if (typeof value !== 'number' || !Number.isFinite(value) || s.bits === 32 && !Object.is(Math.fround(value), value)) fail('value');
                const bytes = new Uint8Array(s.bits / 8), view = new DataView(bytes.buffer);
                if (s.bits === 32) view.setFloat32(0, value, true);
                else view.setFloat64(0, value, true);
                out.raw(bytes);
                return;
            }
        case 'principal':
            {
                write({
                    k: 'bytes',
                    max: 29
                }, value, out, budget, depth, types, checks);
                return;
            }
        case 'bytes':
            {
                if (!(value instanceof Uint8Array)) fail('value');
                const bytes = value;
                if (s.min !== undefined && bytes.length < s.min) fail('value');
                if (s.max !== undefined && bytes.length > s.max) fail('limit');
                out.varint(BigInt(bytes.length));
                out.raw(bytes);
                return;
            }
        case 'text':
            {
                if (typeof value !== 'string') fail('value');
                const text = value, remaining = Math.min(s.max ?? out.bytes.length, out.bytes.length - out.offset);
                if (text.length > remaining) fail('limit');
                const buffer = new Uint8Array(Math.min(remaining, text.length * 3)), result = utf16.encodeInto(text, buffer);
                if (result.read !== text.length) fail('limit');
                const bytes = buffer.subarray(0, result.written);
                if (utf8.decode(bytes) !== text) fail('value');
                out.varint(BigInt(bytes.length));
                out.raw(bytes);
                return;
            }
        case 'newtype':
            child(s.item, value);
            return;
        case 'list':
        case 'array':
        case 'tuple':
            {
                if (!Array.isArray(value)) fail('value');
                const values = value;
                if (s.k === 'array' && values.length !== s.max || s.k === 'list' && values.length > (s.max ?? budget.remaining)) fail('limit');
                if (s.k === 'tuple' && values.length !== s.items.length) fail('value');
                budget.length(values.length);
                if (s.k === 'list') out.varint(BigInt(values.length));
                if (s.k !== 'tuple' && plainByte(s.item)) {
                    budget.bytes(values.length, depth + 1);
                    for(let i = 0; i < values.length; i++){
                        if (!Object.hasOwn(values, i)) fail('value');
                        const value = values[i];
                        if (typeof value !== 'number' || !Number.isSafeInteger(value)) fail('value');
                        if (value < 0 || value > 255) fail('limit');
                        out.byte(value);
                    }
                    return;
                }
                for(let i = 0; i < values.length; i++){
                    if (!Object.hasOwn(values, i)) fail('value');
                    const item = s.k === 'tuple' ? s.items[i] : s.item;
                    if (item === undefined) return fail('value');
                    child(item, values[i]);
                }
                return;
            }
        case 'option':
            {
                if (value === null) {
                    out.byte(0);
                    return;
                }
                const record = object(value, [
                    'some'
                ]);
                out.byte(1);
                child(s.item, record.some);
                return;
            }
        case 'result':
            {
                const key = value && typeof value === 'object' && Object.hasOwn(value, 'ok') ? 'ok' : 'err';
                const record = object(value, [
                    key
                ]);
                out.byte(key === 'ok' ? 0 : 1);
                child(s[key], record[key]);
                return;
            }
        case 'record':
            {
                const record = object(value, s.fields.map((f)=>f.name));
                for (const field of s.fields)child(field.value, record[field.name]);
                return;
            }
        case 'enum':
            {
                const record = object(value, [
                    'tag',
                    'value'
                ]);
                const variant = s.variants.find((v)=>v.name === record.tag);
                if (!variant) return fail('value');
                out.varint(BigInt(variant.id));
                child(variant.value, record.value);
                return;
            }
    }
}
function read(s, input, budget, depth, types, checks) {
    const value = readValue(resolve(s, types), input, budget, depth, types, checks);
    resolve(s, types, (schema)=>validate(schema, value, checks));
    return value;
}
function readValue(s, input, budget, depth, types, checks) {
    budget.visit(depth);
    const child = (schema)=>read(schema, input, budget, depth + 1, types, checks);
    switch(s.k){
        case 'nat':
        case 'int':
            {
                const sign = s.k === 'int' ? input.byte() : 0;
                if (sign > 1) fail('malformed');
                const bytes = input.raw(input.length(input.bytes.length - input.offset));
                if (bytes.length && bytes[bytes.length - 1] === 0 || !bytes.length && sign) fail('malformed');
                let value = 0n;
                for(let i = bytes.length - 1; i >= 0; i--)value = value << 8n | BigInt(bytes[i]);
                return sign ? -value : value;
            }
        case 'unit':
            return null;
        case 'bool':
            {
                const n = input.byte();
                if (n > 1) return fail('malformed');
                return n === 1;
            }
        case 'u':
        case 'i':
            {
                let n = s.bits === 8 ? BigInt(input.byte()) : input.varint(s.bits);
                if (s.k === 'i') n = s.bits === 8 ? n >= 128n ? n - 256n : n : n >> 1n ^ -(n & 1n);
                if (s.min !== undefined && n < BigInt(s.min) || s.max !== undefined && n > BigInt(s.max)) fail('malformed');
                return s.bits <= 32 ? Number(n) : n;
            }
        case 'float':
            {
                const bytes = input.raw(s.bits / 8), view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
                const value = s.bits === 32 ? view.getFloat32(0, true) : view.getFloat64(0, true);
                if (!Number.isFinite(value)) return fail('malformed');
                return value;
            }
        case 'principal':
            return readValue({
                k: 'bytes',
                max: 29
            }, input, budget, depth, types, checks);
        case 'bytes':
            {
                const length = input.length(s.max ?? input.bytes.length - input.offset);
                if (s.min !== undefined && length < s.min) fail('malformed');
                return input.raw(length).slice();
            }
        case 'text':
            {
                const text = utf8.decode(input.raw(input.length(Math.min(s.max ?? input.bytes.length, input.bytes.length - input.offset))));
                return text;
            }
        case 'newtype':
            return child(s.item);
        case 'list':
        case 'array':
        case 'tuple':
            {
                const length = s.k === 'list' ? input.length(Math.min(s.max ?? budget.remaining, budget.remaining)) : s.k === 'array' ? s.max : s.items.length;
                budget.length(length);
                if (s.k !== 'tuple' && plainByte(s.item)) {
                    budget.bytes(length, depth + 1);
                    return Array.from(input.raw(length));
                }
                const values = [];
                for(let i = 0; i < length; i++){
                    const item = s.k === 'tuple' ? s.items[i] : s.item;
                    if (item === undefined) return fail('value');
                    values.push(child(item));
                }
                return values;
            }
        case 'option':
            {
                const tag = input.byte();
                if (tag === 0) return null;
                if (tag !== 1) return fail('malformed');
                return {
                    some: child(s.item)
                };
            }
        case 'result':
            {
                const tag = input.byte();
                if (tag > 1) return fail('malformed');
                return tag === 0 ? {
                    ok: child(s.ok)
                } : {
                    err: child(s.err)
                };
            }
        case 'record':
            {
                const value = Object.create(null);
                for (const field of s.fields)value[field.name] = child(field.value);
                return value;
            }
        case 'enum':
            {
                const id = input.varint(32), variant = s.variants.find((v)=>BigInt(v.id) === id);
                if (!variant) return fail('malformed');
                return {
                    tag: variant.name,
                    value: child(variant.value)
                };
            }
    }
}
export function createCodec(metadata, registry = {}, checks = {}) {
    return codec(metadata, registry, checks, true);
}
export function createPayloadCodec(metadata, registry = {}, checks = {}) {
    return codec(metadata, registry, checks, false);
}
function codec(metadata, registry, checks, framed) {
    const meta = metadata, types = registry, id = framed ? BigInt(meta.id) : 0n;
    if (id < 0n || id >= 1n << 64n) fail('value');
    for (const value of [
        meta.requestBytes,
        meta.responseBytes,
        meta.requestNodes,
        meta.responseNodes,
        meta.requestDepth,
        meta.responseDepth
    ]){
        if (!Number.isSafeInteger(value) || value < 1) fail('value');
    }
    if (framed && (meta.requestBytes < 11 || meta.responseBytes < 11)) fail('value');
    function encode(value, direction) {
        const out = new Writer(direction ? meta.responseBytes : meta.requestBytes, framed ? id : null, direction);
        write(direction ? meta.response : meta.request, value, out, new Budget(direction ? meta.responseNodes : meta.requestNodes, direction ? meta.responseDepth : meta.requestDepth), 1, types, checks);
        return out.bytes.slice(0, out.offset);
    }
    function decode(bytes, direction) {
        if (!(bytes instanceof Uint8Array)) return fail('value');
        if (bytes.length > (direction ? meta.responseBytes : meta.requestBytes)) return fail('limit');
        if (framed && bytes.length < 11) return fail('malformed');
        if (framed && (bytes[0] !== 73 || bytes[1] !== 87 || bytes[10] !== direction || new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getBigUint64(2, true) !== id)) return fail('identity');
        try {
            const input = new Reader(bytes, framed ? 11 : 0), value = read(direction ? meta.response : meta.request, input, new Budget(direction ? meta.responseNodes : meta.requestNodes, direction ? meta.responseDepth : meta.requestDepth), 1, types, checks);
            if (input.offset !== bytes.length) return fail('malformed');
            return value;
        } catch (error) {
            if (error instanceof WireError) throw error;
            return fail('malformed');
        }
    }
    return {
        encodeRequest: (value)=>encode(value, 0),
        decodeRequest: (bytes)=>decode(bytes, 0),
        encodeResponse: (value)=>encode(value, 1),
        decodeResponse: (bytes)=>decode(bytes, 1)
    };
}
