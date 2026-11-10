/** Explicit raw Candid transport helpers; byte buffers are never guessed to be Nats. */
import { IDL } from '@icp-sdk/core/candid';
import { toNat } from './index.js';
export function encodeCandidNat(value) {
    return new Uint8Array(IDL.encode([IDL.Nat], [toNat(value)]));
}
export function decodeCandidNat(bytes) {
    const data = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
    return toNat(IDL.decode([IDL.Nat], data)[0]);
}
//# sourceMappingURL=candid.js.map