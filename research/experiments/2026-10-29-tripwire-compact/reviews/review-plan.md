# Compact Tripwire review — 29 October 2026

This lane reads source and frozen captures and writes review notes only. It runs
no Cargo, server, canister, benchmark or mutation of implementation source.
Factory baseline is `a5417109`; SDK baseline is
`09e68c714fa7966704d2d776df4d7e89a9091efc`.

## Stage boundary

Stage A replaces only the Tripwire codec and updates its producers, consumers,
native metadata and fixture oracles. The transport remains a 114-byte row with
two padded 30-byte principals and the original origin on every frame, including
Response and Event. Only after a matched Stage A benchmark passes may Stage B
alter that envelope. Stage B is design review until then. No scalar narrowing,
arbitrary-Nat narrowing, owned-message reconstruction, local journal, runtime
schema registry or compatibility reader belongs in either stage.

## Codec proof checklist

The compiled fixed area is `F + 4 * max(V - 1, 0)` bytes. Fixed scalar and inline
array positions are compile-time facts. The stored words are cumulative ends
relative to the payload start. First start is zero; final end is
`source.len() - FIXED_LEN`. Getters inspect at most two stored words and return
a source-backed range. They do not scan preceding payloads.

- Enforce total size and `u32` representability before a source copy; reject a
  short source before the fixed-area read. A zero-byte fixed area performs no
  source copy. Empty records encode to empty bytes.
- Prove fixed getter offsets/widths at compilation, including `[u8; 0]`, arrays
  ending at `FIXED_LEN`, interspersed variable declarations and the 2 KiB cap.
- For the selected variable interval, check `start <= end <= payload_len`
  before subtracting, enforce its declared maximum, and prove
  `FIXED_LEN + start <= source.len()` before constructing its view. Equality
  permits empty fields anywhere, including the final tail.
- A final field treats every trailing source byte as its payload. Outer packed
  frames must lend exactly the selected child span. Scalar-only records retain
  the prior minimum-length behavior; their extra source bytes remain unselected.
- Selecting a field reads no payload. Unselected payload bounds/content remain
  unchecked. Boolean representation checks and UTF-8 checks at explicit text
  reads retain their existing error behavior. Reversed/outside ranges and short
  destinations fail before an argument-copy call.
- Existing higher-ranked source scopes remain intact. IC payloads stay in IC
  source until explicitly fetched. Slice-backed nested views borrow the exact
  checked original range. Owned reads copy directly into their final allocation;
  SharedBytes retained spans keep the prior ownership and initialization proof.
- Builders validate size/capacity and descriptors before writing a field, append
  variables in declaration order, write payload-relative cumulative ends, and
  omit only the final boundary. Total output remains bounded by `u32::MAX`.
- Native metadata must describe the new format, fixed area, scalar positions,
  selected boundary positions and implicit tail. No old prefix/schema offsets
  may remain in generated JavaScript or fixture byte patching.

The direct typed route is the schema contract. With no transmitted schema
identity, producer/consumer schema changes require coordinated contract changes;
there is no generic auto-detection or fallback interpretation.

## Measured cost boundary

Measured controls use PocketIC binary
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The complete trace captures `runtime_costs`, `charge_rules` and effective
`runtime_configurations`. Those captured records define the measured pricing.
The local IC research tree `/srv/shared/ic` is at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4` with local modifications. Its
`rs/config/src/subnet_config.rs` SHA-256
`e168eb929b47908879c25267334fb7105be7239f18590875760f3e27508ac4d6`
matches the captured source, but its cycles-account-manager file SHA-256
`f5ff8a27fb89a5089ea057e1347b747fa0af6172fb987b2ee0418b8298e549a6`
differs from captured
`bdd34e3c91143c44534a21724314c85b495fc883169347bfee4b6ba92f6a778a`.
Current source corroborates mechanisms; it does not qualify the frozen binary.

Captured Normal Application pricing is 13 nodes/reference 13:
2 cycles/Wasm64 instruction, 5,000,000/execution, 260,000/call pair,
1,000/request or actual reply byte, and ingress
1,200,000 + 2,000/complete signed-envelope byte. Request bytes include the
UTF-8 method name. The response maximum is a prepayment; report only its settled
actual-byte consumption after refunds. Scheduler round capacity debits and
discarded queries are not charged canister execution totals.

`cost_breakdown.py` verifies compressed and raw shard hashes from the completed
index, sums captured cycle debits/prepayments minus refunds, reconciles against
the reported complete balance charge, and reports request bytes by method,
settled reply bytes and ingress bytes inferred from exact fees. It records the
source/artifact/server identities with every report. Stage A and Stage B each
need their own report, audit, actual artifact and fresh result directory.

## Stage B design review scope

Response processing authenticates `key.sender` and calls `deposit` with the
address ID, expected completion kind, response route and outcome. Event handling
does the equivalent without a route. `deposit` rejects a different producer,
completion kind or response route. These control-frame paths do not read the
original caller, issuer or operation. Request and Notify routing do read their
origin; preserve it there. Removing a control origin must preserve sequence,
reader gating, accepted-prefix ordering, priorities, exact retry bytes,
completion authentication and blocked/fenced behavior.

Origin elimination and principal compaction overlap: do not credit principal
savings to a frame whose whole origin was already removed. The present 512-byte
`wire_bound` constant is conservative admission accounting, not transmitted row
bytes. Bounds may remain conservative; reducing a bound must retain its complete
size proof and must not reduce business work or accepted delivery guarantees.
