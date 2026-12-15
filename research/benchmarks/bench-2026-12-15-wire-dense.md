# Dense Wire frames on installed wasm64 and wasm32 canisters

On 2026-12-15 IC Wire 0.34.10 with the new RSX defaults returned **exactly
2 MiB** from queries and updates for `Vec<u32>`, `Vec<u8>` and
`wire::bytes::ByteBuf`. Each held 2,097,148 ones plus a three-byte length
and one sparse tuple byte. Queries also accepted full frames as input.
**Leave space for signed update ingress.**

## What changed

| Generated query and update checks | 0.34.0 with original RSX limits | 0.34.10 with new RSX limits |
| --- | --- | --- |
| 200,000 nonzero u32 values cycling through 1–127, 200,004 bytes | Passed | Passed |
| u32 values 1–200,000, 583,494 bytes | Over 400 KiB, passed with 2 MiB opt-in | Passed |
| 409,596 ones, 400 KiB, either plain vector | Reply allocation trap on wasm64, passed on wasm32 | Passed on both |
| 2 MiB query echo and generated replies, update echo 1 KiB below 2 MiB | With 2 MiB opt-in, both plain vectors hit allocation limits and ByteBuf passed | All passed on both |

Both generated JS clients produced identical frames within their caps.
The old 400 KiB client refused larger replies locally. Its 2 MiB variant
decoded full candidate replies. Explicitly retaining 64 MiB of allocation
accounting and 9,437,184 nodes reproduced the dense vector traps on the
candidate. New defaults allow 520 MiB and 17,825,792 nodes at depth 64.

With explicit 64-byte limits, a raw 65-byte request trapped before the
handler and a 65-byte reply trapped after it incremented the counter.
Neither increment committed. A fresh 64-byte echo succeeded. A query
argument and update reply one byte over 2 MiB also trapped. In separate
builds, setting just the non-replicated query's response byte cap to 3 MiB
returned 3,145,723 ByteBuf bytes plus five framing bytes on both targets.
One more byte trapped and a short query succeeded.

The unchanged wasm64 [Hylix probe](../../tests/canisters/hylix-probe/README.md)
returned 4,913 rows on the baseline and hit the reply allocation limit at
4,914. The candidate returned **38,428 rows** (2,097,133 bytes) and hit the
byte limit at 38,429. The old generated client read 7,585 candidate rows
(409,560 bytes) and refused 7,586 (409,614 bytes).

## Local ingress and execution cost

On both targets, the signed `u32_echo` update accepted 2,096,813 Wire bytes
(2,097,119 CBOR bytes). One more byte got HTTP 413 with no Wasm execution
or state change. PocketIC's error text cited 4,194,304 bytes, but its trace
reported a 2,097,152-byte application ingress limit. This boundary applies
to the particular local method, sender and envelope. No public IC ingress,
cross-subnet calls or KEEP upgrades were tested.

| Candidate execution | wasm64 instructions | wasm32 instructions | Heap regions accessed / dirty | Local ms, 64 / 32 |
| --- | ---: | ---: | ---: | ---: |
| u32 query echo, 2 MiB | 1,128,425,946 | 1,006,783,024 | 290 / untracked | 451 / 459 |
| u32 update echo, 2 MiB less 1 KiB | 1,151,251,205 | 1,029,667,539 | 291 / 291 | 670 / 671 |
| u8 update echo, same size | 931,870,374 | 827,057,743 | 99 / 99 | 618 / 622 |
| ByteBuf update echo, same size | 121,907,474 | 121,906,372 | 68 / 67 | 532 / 558 |
| u32 update generating 2 MiB from a count | 646,941,817 | 586,643,503 | 164 / 163 | 450 / 453 |

Each [trace](../../tests/pocketic/native-memory-trace.mjs) row covers one
execution per target including page charges. All fit one slice under the
5 billion query, 2 billion slice and 40 billion update limits. The large
u32 echo grew committed Wasm capacity from 481 to 609 pages (+8 MiB).
Regions are 64 KiB. Timings are single host samples from signing through
local reply retrieval with tracing enabled, excluding JS Wire conversion.

## Reproduction

1. Compare `681509cfe05a2225d54faf76f2b869cf74f29173` (SDK tree
   `e40802183890d07770c64e4d576d0962686612ea`) with
   `1898a0490ab56e7f64f3f0d880fffb73e80bb72c` (SDK tree
   `72d9fc830c9bf1c990f5c3f6e2045e87d29b0c15`). Use `cdk-rsx new dense`
   (CLI 0.1.2), point its four dependencies at each checkout, and add typed
   query/update pairs `echo(v: T) -> T` and `make(n: u32) -> T` returning
   `v` and `vec![1; n as usize].into()` for each type. Increment the counter
   once per update. Use thin LTO, one codegen unit and the
   [canonical builder](../../docs/building.md) with rustc `7df81381d`.
2. Verify each prepared image and freeze its [generated client](../../tests/pocketic/generated-artifact.mjs)
   before switching sources. Install with count 7 on a fresh [application subnet](../../tests/pocketic/session.mjs)
   with DTS and normal limits. PocketIC 16.1.0 SHA-256 was
   `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
   Prepared Wasm SHA-256 prefixes in wasm64 / wasm32 order were
   `f629f3d7c9481ce9` / `c7414a8635cff503` for baseline, `81c6bd32be3a9bac` /
   `86a821ae77e0f288` for candidate and `d61987e0b8d16b54` / `f94dab5d4cca01b1`
   for the separate 3 MiB builds. Hylix used `da2c662e8b751462` and `6f39f46f59c93423`.
3. Use Node 24.22.3 and `@icp-sdk/core` 6.1.0 to sign requests carrying
   `encodeRequest([v])` as `arg` with Ed25519, a 180-second expiry and a 16-byte
   update nonce. POST CBOR to the instance's `/api/v2/canister/<id>/query`
   or `/call`, then await updates by request ID. Compare full replies and
   every decoded element. For Hylix, call `records_seed` from zero in batches
   of at most 512 and check all keys, values, queue entries and owner counts
   in `records_snapshot` at each boundary.
