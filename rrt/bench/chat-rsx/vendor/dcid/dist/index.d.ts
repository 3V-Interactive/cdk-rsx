import { Principal } from '@icp-sdk/core/principal';
export { Principal };
export type NatInput = bigint | number | string;
export interface PrincipalLike {
    toUint8Array(): Uint8Array;
}
export type PrincipalInput = string | PrincipalLike | Uint8Array | readonly number[];
export type ObjectId = readonly [Principal, bigint];
export type ErrorCode = 'invalidPrincipal' | 'overflow' | 'nonCanonical' | 'invalidNat' | 'invalidResponse' | 'remoteError';
export declare class DcidError extends Error {
    readonly code: ErrorCode;
    readonly detail?: unknown;
    constructor(code: ErrorCode, message: string, detail?: unknown);
}
/** Native Candid bigint, lossless decimal/hex text, or a safe unsigned JS integer. */
export declare function toNat(value: NatInput): bigint;
/** Unwrap a Nat, Candid opt/single-value array, or Motoko/Rust Result response. */
export declare function fromResponse(response: unknown): bigint;
export declare function toDecimal(value: NatInput): string;
export declare function toHex(value: NatInput): string;
/** JSON.stringify replacer: represent bigints as decimal strings without precision loss. */
export declare function natJsonReplacer(_key: string, value: unknown): unknown;
/** Checks the numbered-canister representation, not network existence. */
export declare function isCanister(principal: PrincipalInput): boolean;
export declare function encode(principal: PrincipalInput): bigint;
export declare function decode(input: NatInput): Principal;
export declare function encodeWithId(principal: PrincipalInput, input: NatInput): bigint;
export declare function decodeWithId(input: NatInput): ObjectId;
//# sourceMappingURL=index.d.ts.map