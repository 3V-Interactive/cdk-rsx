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
const packedArrays = {
    i8: Int8Array,
    i16: Int16Array,
    u16: Uint16Array,
    i32: Int32Array,
    u32: Uint32Array,
    i64: BigInt64Array,
    u64: BigUint64Array,
    hash32: Uint8Array
};
const littleEndian = new Uint8Array(new Uint16Array([
    1
]).buffer)[0] === 1;
function swapWords(bytes, width) {
    for(let start = 0; start < bytes.length; start += width){
        for(let i = 0; i < width / 2; i++){
            const other = start + width - 1 - i, value = bytes[start + i];
            bytes[start + i] = bytes[other];
            bytes[other] = value;
        }
    }
}
function object(value, keys) {
    if (!value || typeof value !== 'object' || Array.isArray(value)) return fail('value');
    const own = Reflect.ownKeys(value);
    if (own.length !== keys.length || keys.some((k)=>!Object.hasOwn(value, k))) return fail('value');
    return value;
}
class Budget {
    remaining;
    depth;
    registrySize;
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
    aliasLimit(types) {
        return this.registrySize ??= Object.keys(types).length;
    }
}
function resolve(schema, types, budget, visit) {
    let remaining = schema.k === 'ref' ? budget.aliasLimit(types) : 0;
    while(schema.k === 'ref'){
        if (remaining-- === 0 || !Object.hasOwn(types, schema.name)) return fail('value');
        visit?.(schema);
        const next = types[schema.name];
        if (next === undefined) return fail('value');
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
    limit;
    offset;
    bytes;
    view;
    constructor(limit, offset = 0){
        this.limit = limit;
        this.offset = offset;
        this.bytes = new Uint8Array(Math.min(limit, 64));
        this.view = new DataView(this.bytes.buffer);
    }
    header(id, direction) {
        this.bytes.set([
            73,
            87
        ]);
        this.view.setBigUint64(2, id, true);
        this.bytes[10] = direction;
    }
    grow(required) {
        if (required > this.limit) fail('limit');
        const bytes = new Uint8Array(Math.min(this.limit, Math.max(required, this.bytes.length * 2)));
        bytes.set(this.bytes);
        this.bytes = bytes;
        this.view = new DataView(bytes.buffer);
    }
    byte(value) {
        if (this.offset === this.bytes.length) this.grow(this.offset + 1);
        this.bytes[this.offset++] = value;
    }
    varint(value) {
        do {
            const byte = Number(value & 127n);
            value >>= 7n;
            this.byte(value ? byte | 128 : byte);
        }while (value)
    }
    numberVarint(value) {
        do {
            const byte = value & 127;
            value >>>= 7;
            this.byte(value ? byte | 128 : byte);
        }while (value)
    }
    float(value, bits) {
        const length = bits / 8;
        if (length > this.bytes.length - this.offset) this.grow(this.offset + length);
        if (bits === 32) this.view.setFloat32(this.offset, value, true);
        else this.view.setFloat64(this.offset, value, true);
        this.offset += length;
    }
    raw(bytes) {
        if (bytes.length > this.bytes.length - this.offset) this.grow(this.offset + bytes.length);
        this.bytes.set(bytes, this.offset);
        this.offset += bytes.length;
    }
}
class Reader {
    bytes;
    offset;
    view;
    constructor(bytes, offset = 11){
        this.bytes = bytes;
        this.offset = offset;
        this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    }
    float(bits) {
        const length = bits / 8;
        if (length > this.bytes.length - this.offset) return fail('malformed');
        const value = bits === 32 ? this.view.getFloat32(this.offset, true) : this.view.getFloat64(this.offset, true);
        this.offset += length;
        return value;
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
    numberVarint(bits) {
        let value = 0;
        for(let i = 0; i < Math.ceil(bits / 7); i++){
            const byte = this.byte();
            value += (byte & 127) * 2 ** (i * 7);
            if (!(byte & 128)) {
                if (value >= 2 ** bits || i > 0 && byte === 0) return fail('malformed');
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
function writeNumber(s, value, out) {
    if (typeof value !== 'number' || !Number.isSafeInteger(value)) fail('value');
    const n = value, signed = s.k === 'i';
    const min = signed ? -(2 ** (s.bits - 1)) : 0, max = 2 ** (s.bits - (signed ? 1 : 0)) - 1;
    if (n < min || n > max) fail('limit');
    if (s.min !== undefined && n < s.min || s.max !== undefined && n > s.max) fail('value');
    if (s.bits === 8) out.byte(n & 255);
    else out.numberVarint(signed ? n < 0 ? -n * 2 - 1 : n * 2 : n);
    return;
}
function write(s, value, out, budget, depth, types, checks) {
    budget.visit(depth);
    s = resolve(s, types, budget, (schema)=>validate(schema, value, checks));
    const child = (schema, item)=>write(schema, item, out, budget, depth + 1, types, checks);
    switch(s.k){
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
                if (s.bits <= 32) return writeNumber(s, value, out);
                if (typeof value !== 'bigint') fail('value');
                const n = BigInt(value), bits = BigInt(s.bits), signed = s.k === 'i';
                const min = signed ? -(1n << bits - 1n) : 0n, max = (1n << bits - (signed ? 1n : 0n)) - 1n;
                if (n < min || n > max) fail('limit');
                if (s.min !== undefined && n < BigInt(s.min) || s.max !== undefined && n > BigInt(s.max)) fail('value');
                out.varint(signed ? n << 1n ^ n >> bits - 1n : n);
                return;
            }
        case 'float':
            {
                if (typeof value !== 'number' || !Number.isFinite(value) || s.bits === 32 && !Object.is(Math.fround(value), value)) fail('value');
                const n = value;
                if (s.min !== undefined && n < s.min || s.max !== undefined && n > s.max) fail('value');
                out.float(n, s.bits);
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
        case 'packed-i16':
        case 'packed':
            {
                const kind = s.k === 'packed-i16' ? 'i16' : s.word, ctor = packedArrays[kind];
                if (!(value instanceof ctor)) return fail('value');
                const width = kind === 'hash32' ? 32 : ctor.BYTES_PER_ELEMENT;
                if (value.byteLength % width) return fail('value');
                if (s.k === 'packed-i16' && value.byteLength / width > s.max) fail('limit');
                out.varint(BigInt(value.byteLength));
                if (value.byteLength > out.limit - out.offset) fail('limit');
                const bytes = new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
                if (littleEndian || kind === 'hash32') out.raw(bytes);
                else {
                    const copy = new Uint8Array(bytes);
                    swapWords(copy, width);
                    out.raw(copy);
                }
                return;
            }
        case 'text':
            {
                if (typeof value !== 'string') fail('value');
                const text = value, remaining = Math.min(s.max ?? out.limit, out.limit - out.offset);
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
                out.numberVarint(variant.id);
                child(variant.value, record.value);
                return;
            }
    }
}
function read(s, input, budget, depth, types, checks) {
    const value = readValue(resolve(s, types, budget), input, budget, depth, types, checks);
    resolve(s, types, budget, (schema)=>validate(schema, value, checks));
    return value;
}
function readNumber(s, input) {
    let n = s.bits === 8 ? input.byte() : input.numberVarint(s.bits);
    if (s.k === 'i') n = s.bits === 8 ? n >= 128 ? n - 256 : n : n % 2 ? -(n + 1) / 2 : n / 2;
    if (s.min !== undefined && n < s.min || s.max !== undefined && n > s.max) fail('malformed');
    return n;
}
function readValue(s, input, budget, depth, types, checks) {
    budget.visit(depth);
    const child = (schema)=>read(schema, input, budget, depth + 1, types, checks);
    switch(s.k){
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
                if (s.bits <= 32) return readNumber(s, input);
                let n = input.varint(s.bits);
                if (s.k === 'i') n = n >> 1n ^ -(n & 1n);
                if (s.min !== undefined && n < BigInt(s.min) || s.max !== undefined && n > BigInt(s.max)) fail('malformed');
                return n;
            }
        case 'float':
            {
                const value = input.float(s.bits);
                if (!Number.isFinite(value) || s.min !== undefined && value < s.min || s.max !== undefined && value > s.max) return fail('malformed');
                return value;
            }
        case 'bytes':
            {
                const length = input.length(s.max ?? input.bytes.length - input.offset);
                if (s.min !== undefined && length < s.min) fail('malformed');
                return new Uint8Array(input.raw(length));
            }
        case 'packed-i16':
        case 'packed':
            {
                const kind = s.k === 'packed-i16' ? 'i16' : s.word, ctor = packedArrays[kind];
                const width = kind === 'hash32' ? 32 : ctor.BYTES_PER_ELEMENT;
                const max = s.k === 'packed-i16' ? s.max * width : input.bytes.length - input.offset;
                const length = input.length(Math.min(max, input.bytes.length - input.offset));
                if (length % width) return fail('malformed');
                if (length === 0) return new ctor(0);
                const bytes = new Uint8Array(input.raw(length));
                if (!littleEndian && kind !== 'hash32') swapWords(bytes, width);
                return new ctor(bytes.buffer);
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
                const id = input.numberVarint(32), variant = s.variants.find((v)=>v.id === id);
                if (!variant) return fail('malformed');
                return {
                    tag: variant.name,
                    value: child(variant.value)
                };
            }
    }
}
export function createPayloadCodec(metadata, registry = {}, checks = {}) {
    const meta = metadata, types = registry;
    if (!Number.isSafeInteger(meta.bytes) || meta.bytes < 0) fail('value');
    for (const value of [
        meta.nodes,
        meta.depth
    ]){
        if (!Number.isSafeInteger(value) || value < 1) fail('value');
    }
    return {
        encode (value) {
            const out = new Writer(meta.bytes);
            write(meta.schema, value, out, new Budget(meta.nodes, meta.depth), 1, types, checks);
            return out.offset === out.bytes.length ? out.bytes : out.bytes.slice(0, out.offset);
        },
        decode (bytes) {
            if (!(bytes instanceof Uint8Array)) return fail('value');
            if (bytes.length > meta.bytes) return fail('limit');
            try {
                const input = new Reader(bytes, 0);
                const value = read(meta.schema, input, new Budget(meta.nodes, meta.depth), 1, types, checks);
                if (input.offset !== bytes.length) return fail('malformed');
                return value;
            } catch (error) {
                if (error instanceof WireError) throw error;
                return fail('malformed');
            }
        }
    };
}
export function createCodec(metadata, registry = {}, checks = {}) {
    const meta = metadata, types = registry, id = BigInt(meta.id);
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
    if (meta.requestBytes < 11 || meta.responseBytes < 11) fail('value');
    function encode(value, direction) {
        const out = new Writer(direction ? meta.responseBytes : meta.requestBytes, 11);
        out.header(id, direction);
        write(direction ? meta.response : meta.request, value, out, new Budget(direction ? meta.responseNodes : meta.requestNodes, direction ? meta.responseDepth : meta.requestDepth), 1, types, checks);
        return out.offset === out.bytes.length ? out.bytes : out.bytes.slice(0, out.offset);
    }
    function decode(bytes, direction) {
        if (!(bytes instanceof Uint8Array)) return fail('value');
        if (bytes.length > (direction ? meta.responseBytes : meta.requestBytes)) return fail('limit');
        if (bytes.length < 11) return fail('malformed');
        if (bytes[0] !== 73 || bytes[1] !== 87 || bytes[10] !== direction) return fail('identity');
        try {
            const input = new Reader(bytes);
            if (input.view.getBigUint64(2, true) !== id) return fail('identity');
            const value = read(direction ? meta.response : meta.request, input, new Budget(direction ? meta.responseNodes : meta.requestNodes, direction ? meta.responseDepth : meta.requestDepth), 1, types, checks);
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
