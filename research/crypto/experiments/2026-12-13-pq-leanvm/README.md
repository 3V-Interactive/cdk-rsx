# Complete leanVM verification on PocketIC · 2026-12-13

**One replicated update verified a real aggregate at every tested size through
500**, after a separate update authenticated and prepared the guest. At 100
distinct leanSPHINCS claims the wasm64 check cost 592,771,365 instructions,
203,855 request bytes and 59 dirty heap pages. Preparation alone cost
23,045,799,226 instructions, 1,506,121 request bytes and 3,297 dirty heap
pages. Charging both operations once gives 23,638,570,591 instructions,
1,709,976 ingress bytes and 3,356 dirty page events across two updates.
Installation and proving are separate costs. The
[matched direct comparison](../../benchmarks/2026-12-13-post-quantum.md)
includes the additional proof sizes and an end-to-end local proving trial.

Keep this as an opt-in research candidate. For applications with little reuse,
budget preparation explicitly. For repeated use, budget the prover and the
incoming signatures as well as each update. This report covers the proof side.
A direct comparison requires the identical raw prefixes and full Wire ingress.
N500 is solely a capacity check. Its 2,859,000 raw bytes exceed 2 MiB before
framing. No direct crossover follows from these rows alone.

## Work and trust boundary

The [reproduction guide](../../../../benches/crypto/lean-vm/README.md) describes
the private workspace, pins, bounds and commands. The native tool checked each
raw signature, compiled the upstream fixed-point guest and round-tripped the
stacked words. It proved each prefix with the stable prover at rate 1/4, then
required agreement with upstream `AggregateProof::verify` and the isolated
verifier. The host rebuilt the canonical expected set from the same raw corpus.
N1 uses the two lines of upstream `known_answer.hex` as key and signature with
message byte `7*i + 3` for i from 0 to 35. Both lines matched byte for byte.

Verification binds the caller's exact sorted unique public-key/message pairs
to protocol 7, the pinned program and the deferred point and value. Key reuse
is legal. Require the caller to bind order and multiplicity separately.
Neither the guest nor a proof supplies application authorization. This path
only accepts leanSPHINCS, with no DA commitment. Other signature schemes need
separate qualification. ML-DSA and SLH-DSA require a different guest.

The [upstream security statement](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f#security)
gives design targets of 125-bit ROM and 62-bit QROM soundness. The formal
statements are under review and correspondence to the Rust implementation
remains open. Signature parameters are also experimental. The differential
tests share upstream code and do not establish soundness or implementation
independence. Production use would require a security target, independent
review of both layers and a bounded allocator contract.

## Replicated updates

Fresh application subnet, normal deterministic time slicing and default
instruction limits. Each of four runs per width installed the canonical
typed-root artifact, checked its module hash, ran a no-op, prepared the guest
once and sent the complete expected set and proof on every call. No proof,
claim, key or verdict cache. Each primary row is one successful update.
Every recorded update had one physical attempt, complete memory ranges and
zero dirty stable pages. Page charges are included in totals. Dirty pages are
64 KiB trace regions. Successful proof and preparation replies were 11 bytes.
Body is the canister's performance counter delta inside the endpoint. Host
times are local traced calls with the emulator, without network finality.

| Claims | Proof B | Expected B | Wire B | wasm64 body | wasm64 total | Page charge | Dirty | Host ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 163520 | 89 | 163614 | 520949866 | 522896033 | 28400000 | 55 | 125.2 |
| 8 | 158144 | 593 | 158743 | 543800323 | 545736174 | 28560000 | 56 | 128.1 |
| 16 | 180664 | 1169 | 181839 | 545224045 | 547206691 | 28720000 | 57 | 124.3 |
| 32 | 181408 | 2321 | 183735 | 556429774 | 558576350 | 28720000 | 57 | 128.1 |
| 64 | 198416 | 4625 | 203047 | 579680627 | 582186065 | 28880000 | 58 | 141.3 |
| 85 | 196472 | 6137 | 202615 | 592251006 | 594595580 | 28880000 | 58 | 135.9 |
| 100 | 196632 | 7217 | 203855 | 590264311 | 592771365 | 29040000 | 59 | 137.2 |
| 128 | 198216 | 9233 | 207455 | 590010163 | 592684425 | 29040000 | 59 | 133.6 |
| 256 | 205264 | 18449 | 223720 | 604074878 | 606461010 | 29360000 | 61 | 136.4 |
| 500 | 215360 | 36017 | 251384 | 621045743 | 623487203 | 29360000 | 61 | 142.0 |
| 100, one key | 197240 | 7217 | 204463 | 591084514 | 593592784 | 29040000 | 59 | 133.6 |
| 100, ten keys | 197304 | 7217 | 204527 | 591191313 | 593699711 | 29040000 | 59 | 137.7 |

Each population contains N different pairs. The unqualified counts use distinct
keys. Proof size varies with the transcript. N8 took fewer proof bytes than N1.
Do not interpolate missing batch sizes.

| Claims | wasm32 body | wasm32 total | Page charge | Dirty | Host ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 488333901 | 490198687 | 25920000 | 50 | 114.3 |
| 8 | 509273160 | 511128071 | 26160000 | 52 | 118.8 |
| 16 | 510237694 | 512139284 | 26080000 | 51 | 115.3 |
| 32 | 520755411 | 522660306 | 26160000 | 52 | 116.0 |
| 64 | 541791614 | 544215972 | 26480000 | 54 | 128.0 |
| 85 | 553022422 | 555285916 | 26400000 | 53 | 134.6 |
| 100 | 551342846 | 553768820 | 26640000 | 55 | 125.7 |
| 128 | 551313483 | 553746643 | 26560000 | 54 | 127.2 |
| 256 | 563714863 | 566020028 | 26720000 | 55 | 129.8 |
| 500 | 579169076 | 581529569 | 26800000 | 56 | 129.0 |
| 100, one key | 552089706 | 554516896 | 26640000 | 55 | 127.5 |
| 100, ten keys | 552165169 | 554592487 | 26640000 | 55 | 122.1 |

The same inputs and Wire sizes applied to wasm32. Preparation used
20,544,371,045 body and 20,555,159,470 total instructions there, including
527,520,000 page instructions. On wasm64 it used 23,034,930,001 body with
527,600,000 page instructions. The four setup calls per width took
3.66–3.77 s on wasm32 and 4.34–4.48 s on wasm64. Both dirtied 3,297 heap
pages and reported 3,554 committed pages after preparation and verification.
This high-water allocation survives even when temporary buffers are freed.
No-op totals were 164,622 and 165,110 respectively, with one dirty page each.

A separate profiled N100 wasm64 update reproduced the unprofiled total.
The ledger reconciled 536,517,434 static, 27,006,626 dynamic, 207,305 API and
29,040,000 heap page instructions with zero adjustment or unexplained work.
Stack details truncated. The ledger and page detail remained complete.
The debug build's archive expanded to 588,848,471 bytes and exceeded the Node
host's string limit during source validation. The measured canonical builds
kept source archives and omitted debug sidecars. No source-level attribution
is claimed.

## Rejection and composition

Five native unit tests cover input shape, claim ordering and counts, guest
identity and maximum Wire frames. Proving diagnostics exercised altered
claim keys, messages, subsets, deferred coordinates and values, transcript
bits, truncation, appended words and oversize inputs. A known valid proof
immediately followed each native rejection on the same prepared verifier.

Both installed widths rejected the wrong guest before preparation, a check
without preparation, duplicate and wrong-scheme claims, wrong key and message,
a subset proof, a high header limb and an appended word. Selected wasm64
costs were 2,107,531 for duplicate claims, 12,361,697 for a changed key and
204,056,281 for the appended word. The deliberately false leaf changed the
witness and public input together. Upstream execution verification passed,
then both full native verifiers rejected it. Installed verification returned
the deferred error after 523,063,567 instructions on wasm64 and 490,428,512
on wasm32. The next valid call passed on both.

Composing two preverified leaves took 3.366 s for the parent alone. Its real
183,024-byte proof exercised a nonzero deferred point. The complete update
used 183,191 request bytes, 798,479,498 instructions and 57 dirty pages on
wasm64, or 748,670,546 instructions and 52 dirty pages on wasm32. This
composition has a different workload from the flat proofs above.

## Prover and memory

Shared AMD Ryzen Threadripper PRO 3975WX, x86-64 Linux, native CPU codegen,
two workers including the dispatcher and a 16 GiB virtual memory limit.
The sweep's single proof times in seconds were 0.416, 1.577, 2.597, 4.913,
9.767, 14.170, 15.742, 18.880, 37.959 and 75.862 in increasing N order.
The one-key and ten-key N100 proofs took 16.318 and 15.830 s. GNU time
observed peak RSS of 1,621,384 KiB across the first seven sizes plus
diagnostics and 6,315,228 KiB across N128/256/500. Raw input to the prover
is 5,718 bytes per claim, including 5,646 signature bytes. At N100 this is
571,800 bytes before the 203,855-byte separate verification request.

For repeatability, run the guide's prover on the first 571,800 bytes, once
per fresh output directory with arguments `2 1 100` in five processes, then
`1 1 100` once. The two-worker trials gave these median and nearest-rank p95
times. With five samples the p95 is the maximum.

| Stage | Median ms | p95 ms |
| --- | ---: | ---: |
| Read and directly verify 100 signatures | 26.668 | 26.808 |
| Cold upstream guest compile and initialize | 1994.775 | 2022.895 |
| Isolated native guest preparation | 341.431 | 345.940 |
| First proof, N1 | 440.514 | 482.853 |
| Warm proof, N100 | 15672.612 | 15820.053 |
| Warm isolated native verification, N100 | 16.442 | 16.970 |

The N100 median corresponds to 6.38 claims/s. Peak RSS across these five
runs reached 1,609,772 KiB. A single worker took 29.445 s for N100. All six
N100 proofs matched the sweep byte for byte. Timers exclude compression,
serializing output and transport from the proof stage. No wall-clock
end-to-end network or browser trial was run. The freestanding wasm32
[Node test](../../../../benches/crypto/lean-vm/test-wasm32.sh) rejected the
false evaluation and accepted the known answer in a module with no imports.
The native fixture CLI cross-compiled for wasm32, but needs filesystem and
timing APIs. Browser proving, threaded execution and browser resource limits
remain unqualified.

The single-threaded native allocation probe measured 247,418 allocation or
reallocation calls, 134,217,737 peak extra requested bytes and 11,436,808
retained bytes during preparation. For valid N1, N100 and N500 verification
it measured 12,375 / 13,079 / 13,346 calls and 1,413,156 / 1,489,532 /
1,514,764 peak extra bytes with zero retained delta. These figures exclude
inputs, allocator overhead and stacks. Upstream uses heap scratch internally.
No worst-case whole-heap bound, caller-provided arena or installed allocator
call count was established. Wire decoding also allocates before the proof
shape check.

## Identities

Unified source `c9b351488ad2073209b655366d7164b797351f8f`, base
`d120b1bb73b371f18d64f4fc6f6ead2dde46ef7a`, SDK tree
`bf328ab7e8c2c8fe3d76a529d7f674570a717f6f`. Both canonical receipts checked
1,687 archived sources. Rust 1.101.0-nightly
`7df81381d027710708209f36b98d11b1c88f8d2e`, Node 24.22.3,
@dfinity/pic 0.16.1 and profiling PocketIC 16.1.0. Upstream
[leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f)
revision `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`, tree
`712b90727f961ee91ad3ad863d6ba1a968a8de03`, MIT or Apache-2.0, unchanged.
The guest Fiat–Shamir IV was
`1d8646addbf2baab0d24fb9d57c00f3fa6b7637038b5e52c5902873b6a6cbc9a`.

| Object | SHA-256 |
| --- | --- |
| Archived source list, both targets | `08da2516f9ceda0a3b19ed77762cce338fb7a7b0a0f38150f8727678d3249c0c` |
| Workspace lock | `64bc75929e1bd3ef9a16fd9a5a1539f18f4f96c26640610a93808ab2957ef24e` |
| PocketIC binary | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| wasm64, 476610 bytes | `690410809986eff65829bc7f8b50868b5da277d5e3ca7d7b5f1f3a38cd798176` |
| wasm32, 446294 bytes | `ad60d304f63c08bc486c37afa95a080bba4461b203ea3836768093c2d6d448c5` |
| Native fixture tool | `8606d8e762eabc9ac0d95f524a4a4c59301f646e718787d26d49f4068b710435` |
| Guest source | `e66579fd5857090e6b4be3e587386bcac630b43a126f681b17d03a63f36cf8b8` |
| Stacked guest, 67108864 bytes | `3aa6dcd96329f106218fe6a50ea18584c1d7c213c4f55cd6b796cc5e9670b2f0` |
| Raw DEFLATE, 1506117 bytes | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| Distinct 100 records | `358a3f16f74e3307623e8974caa83a2e8cf466d78cb6b6014b90109d6e8b1b34` |
| Distinct 256 records | `cdb9393104314243f63c1496a5f5212c9c78943b09c8c470572c66c6a437597c` |
| Distinct 500 records | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| One-key 100 records | `64d5b649242d80f678d66251712753ef2e02a638182e8f41a1ceabb5e09112b2` |
| Mixed 100 records | `45e240d9b404e689f97e8cad172ae2179f09f02ccd71e3ad4572c888982de0f8` |
| Known-answer proof | `d9aeb8b611b4ecb43d7345c155aeeaceadfca717e2b0b2fa9ff724e1d09ba36a` |
| Distinct N100 proof | `f491b6ec0e6c39a5c4ebefeee954844b0d1f947bb79bf0f6c7052d03600fc7c7` |
| Distinct N100 expected claims | `4d3810fd9d222e93dd9773e68e13ca64409794c55ab45f00787f9900d3cdb69c` |
| False evaluation proof | `3d5b8d78c90bd425f6682d5bb262b37773a8d049cbdb935663c130467ceddaf8` |
| Recursive proof | `779d71b9080a6b0b70a7077077a9e04683224c389142e55a1675f18ca589c836` |
