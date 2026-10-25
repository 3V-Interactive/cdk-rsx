import { Principal } from '@icp-sdk/core/principal';
export { Principal };
export class DcidError extends Error {
    code;
    detail;
    constructor(code, message, detail) {
        super(message);
        this.code = code;
        this.detail = detail;
        this.name = 'DcidError';
    }
}
const LIMIT = 1n << 64n;
/** Native Candid bigint, lossless decimal/hex text, or a safe unsigned JS integer. */
export function toNat(value) {
    if (typeof value === 'bigint' && value >= 0n)
        return value;
    if (typeof value === 'number' && Number.isSafeInteger(value) && value >= 0)
        return BigInt(value);
    if (typeof value === 'string') {
        const text = value.trim();
        if (/^(?:[0-9]+|0[xX][0-9a-fA-F]+)$/.test(text))
            return BigInt(text);
    }
    throw new DcidError('invalidNat', 'Expected an unsigned bigint, decimal/hex string, or safe integer');
}
/** Unwrap a Nat, Candid opt/single-value array, or Motoko/Rust Result response. */
export function fromResponse(response) {
    let value = response;
    for (let depth = 0; depth < 16; depth++) {
        if (typeof value === 'bigint' || typeof value === 'number' || typeof value === 'string')
            return toNat(value);
        if (Array.isArray(value) && value.length === 1) {
            value = value[0];
            continue;
        }
        if (value !== null && typeof value === 'object' && !Array.isArray(value)) {
            const keys = Object.keys(value);
            if (keys.length === 1) {
                const record = value;
                if (keys[0] === 'ok' || keys[0] === 'Ok') {
                    value = record[keys[0]];
                    continue;
                }
                if (keys[0] === 'err' || keys[0] === 'Err') {
                    throw new DcidError('remoteError', 'Canister returned an error', record[keys[0]]);
                }
            }
        }
        throw new DcidError('invalidResponse', 'Expected a Nat or a supported Candid response wrapper');
    }
    throw new DcidError('invalidResponse', 'Response wrappers are cyclic or too deeply nested');
}
export function toDecimal(value) { return toNat(value).toString(10); }
export function toHex(value) { return `0x${toNat(value).toString(16)}`; }
/** JSON.stringify replacer: represent bigints as decimal strings without precision loss. */
export function natJsonReplacer(_key, value) {
    return typeof value === 'bigint' ? toDecimal(value) : value;
}
function principalBytes(value) {
    try {
        if (typeof value === 'string')
            return Principal.fromText(value).toUint8Array();
        if (value instanceof Uint8Array)
            return value;
        if (Array.isArray(value) && value.every(x => Number.isInteger(x) && x >= 0 && x <= 255))
            return Uint8Array.from(value);
        if (value !== null && typeof value === 'object' && 'toUint8Array' in value && typeof value.toUint8Array === 'function') {
            const bytes = value.toUint8Array();
            if (bytes instanceof Uint8Array)
                return bytes;
        }
    }
    catch (error) {
        throw new DcidError('invalidPrincipal', 'Invalid principal', error);
    }
    throw new DcidError('invalidPrincipal', 'Expected principal text, bytes, or an SDK Principal');
}
/** Checks the numbered-canister representation, not network existence. */
export function isCanister(principal) {
    try {
        encode(principal);
        return true;
    }
    catch {
        return false;
    }
}
export function encode(principal) {
    const bytes = principalBytes(principal);
    if (bytes.length !== 10 || bytes[8] !== 1 || bytes[9] !== 1) {
        throw new DcidError('invalidPrincipal', 'Expected a ten-byte numbered canister ending in 01 01');
    }
    let number = 0n;
    for (let i = 0; i < 8; i++)
        number = (number << 8n) | BigInt(bytes[i]);
    return number;
}
export function decode(input) {
    let number = toNat(input);
    if (number >= LIMIT)
        throw new DcidError('overflow', 'Canister number must be below 2^64');
    const bytes = new Uint8Array(10);
    bytes[8] = 1;
    bytes[9] = 1;
    for (let i = 7; i >= 0; i--) {
        bytes[i] = Number(number & 255n);
        number >>= 8n;
    }
    return Principal.fromUint8Array(bytes);
}
export function encodeWithId(principal, input) {
    const number = encode(principal);
    const objectId = toNat(input);
    let width = 1;
    while (number >= (1n << BigInt(width * 8)))
        width++;
    return (((objectId << BigInt(width * 8)) | number) << 3n) | BigInt(width - 1);
}
export function decodeWithId(input) {
    const key = toNat(input);
    const code = Number(key & 7n);
    const bits = BigInt((code + 1) * 8);
    const base = 1n << bits;
    const payload = key >> 3n;
    const number = payload & (base - 1n);
    if (code > 0 && number < (base >> 8n)) {
        throw new DcidError('nonCanonical', 'Redundant leading canister bytes');
    }
    return [decode(number), payload >> bits];
}
//# sourceMappingURL=index.js.map