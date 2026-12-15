# Direct ML-DSA-44 on installed wasm32 and in browser workers

13 December 2026 · [Reproduce the installed comparison](../../../../benches/crypto/pq/mldsa4/README.md) · [SDK API](../../../../cdk-rsx/crates/crypto/mldsa/README.md)

**Pair adjacent single-use keys and prepare each repeated key once.** At 85
distinct keys, the median verification interval fell from 76,588,903 to
72,405,748 instructions (5.46%). The complete local update fell from
78,332,383 to 74,149,228 (5.34%). Both used the same 28,736-byte verifier
workspace and committed three warm heap pages. The 20% goal remains open.
Matrix expansion still consumed about 60% of the isolated verifier's fuel.

The two SDK changes reduced median whole instructions in all 30 sustained
SIMD comparisons. Keep them for that reason. The prepared application grew
25,384 bytes and local round trips sometimes took longer. For large log
appends, borrowing the input removed most of the residual heap writes.
Small appends need separate tuning.

## What this measures

The reference already uses the SDK's paired verifier. The
[benchmark](../../../../benches/crypto/pq/canister/src/scratch.rs) sorts
indices by the complete public key, checks all signatures and puts each
verdict back in input order. For 85 distinct keys this means 42 pairs and
one prepared tail. A malformed lane may fall back to checking the other
one singly. The input group count is independent of the number of matrix
expansions. No key survives an update.

Showtime's Nano measurements include its own decoding and hashing. Its
checked-in fast path in `tests/integration/ic/pq-nano/src/check.rs` at
inspection prepared each key group, including singletons. The planning
note describes a paired run. Both policies appear below. This RSX fixture
carries 1,312 public-key bytes, a 36-byte message and a 2,420-byte signature
per record. The 85-signature Wire request is 320,286 bytes. The separate
append fixture uses a configured key table. Neither times trading, encrypted
transport or settlement. Do not subtract these costs from Nano's totals.

## Installed costs

Each column gives the median whole update in instructions for the policy
above. The verifier column changes only the ML-DSA implementation relative
to the baseline. Combined adds the paired SHAKE changes. Scalar uses the
combined source with SIMD disabled in the target and dependencies. WABT
validated the entire prepared scalar module with `--disable-simd`. An
earlier configuration-only build retained four vector operations and was
excluded.

| Population | Signatures | Baseline SIMD | Verifier SIMD | Combined SIMD | Scalar |
| --- | ---: | ---: | ---: | ---: | ---: |
| Distinct | 32 | 29,887,327 | 29,114,130 | 28,303,842 | 91,918,758 |
| Distinct | 85 | 78,332,383 | 76,290,538 | 74,149,228 | 242,983,619 |
| One key | 32 | 12,559,423 | 12,551,535 | 12,537,231 | 44,598,084 |
| One key | 85 | 31,143,046 | 31,135,476 | 31,121,172 | 114,756,292 |
| 13 interleaved keys | 32 | 20,383,145 | 20,285,871 | 20,099,919 | 63,024,109 |
| 13 interleaved keys | 85 | 41,988,739 | 41,891,783 | 41,705,831 | 136,205,520 |
| Mixed | 32 | 24,885,317 | 24,384,694 | 23,849,656 | 77,100,340 |
| Mixed | 85 | 64,450,561 | 63,066,856 | 61,620,244 | 202,934,180 |
| Two per key | 84 | 57,460,056 | 57,143,420 | 56,542,652 | 176,319,782 |
| Three per key | 84 | 49,164,846 | 48,958,899 | 48,558,387 | 155,671,171 |

The body counter includes sorting, key setup, verification and scatter.
It excludes Wire framing, input copy, restoration and reply. For distinct
keys the intermediate verifier build used 74,547,058 body instructions
at 85. The verifier change saved 2,041,845 and the hash change saved
another 2,141,310. At 32 the body fell from 28,899,595 to 27,316,110.
One shared key at 85 improved by just 21,874 whole instructions (0.07%).

### When to prepare a key

These are whole instructions on the same combined SIMD image. Streaming
pairs consecutive records after sorting, even if a key repeats. Prepare
expands each distinct key once, including singletons. The combined policy
streams adjacent singleton groups and prepares the rest. The mixed arrays
use a shared key every third record among singletons. Three windows vary
the position of that shared key.

| Population | Signatures | Stream all | Prepare all | Combined policy |
| --- | ---: | ---: | ---: | ---: |
| Distinct | 32 | 28,302,546 | 31,783,926 | 28,303,842 |
| Distinct | 85 | 74,145,696 | 83,284,384 | 74,149,228 |
| Two per key | 84 | 76,340,524 | 56,541,422 | 56,542,652 |
| Three per key | 84 | 77,981,513 | 48,557,563 | 48,558,387 |
| 13 interleaved keys | 32 | 29,711,527 | 20,099,530 | 20,099,919 |
| 13 interleaved keys | 85 | 82,174,384 | 41,705,442 | 41,705,831 |
| One key | 32 | 30,446,941 | 12,537,190 | 12,537,231 |
| One key | 85 | 79,945,643 | 31,121,131 | 31,121,172 |
| Mixed | 32 | 29,415,797 | 26,024,575 | 23,849,656 |
| Mixed | 85 | 77,202,656 | 67,710,298 | 61,620,244 |

For each build, three policies each ran 138 captured and 138 ordinary
updates on separate installations. A further two calls provided detailed
profiles. All 830 updates per build matched across builds, including
53,348 verdicts per build. Each cell starts with a first call, followed
by 12 sustained calls that rotate three OpenSSL windows. Only the first
cell sees a cold canister. Negative cases, truncation and recovery follow.
The [comparator](../../../../benches/crypto/pq/scratch-summary.mjs) checked
request hashes, signed inputs, verdict order, grants, cleanup, binary
identity and raw trace and scheduler data. No captured call retried.

For **all 360 sustained captured calls per build**, the scheduler and page
tracker agreed on 12,288 committed heap bytes and zero stable bytes.
The first 85-key update committed 36,864 bytes. At 32 the dirty count
was six 64 KiB regions and the heap fee was 960,000 instructions. At 84
and 85 it was nine regions and 1,440,000. The 85-key grant cleared
349,022 bytes including the request. Restoring memory can avoid a changed
4 KiB page while still paying the 64 KiB access charge.

## Where the verifier spends its work

The [verifier change](../2026-12-13-ml-pair/README.md) pairs equal-length
message representatives and the initial challenge blocks, compacts
accepted matrix coefficients in groups of 64, and delays one public
transform reduction. Short prefixes replay independently from the original
input. The [hash change](../2026-12-13-ml-shake/README.md) specializes the
34-to-840-byte paired SHAKE128 output and absorbs long SHAKE256 inputs
in complete words. Signing and the external verification API are unchanged.

The [separate probe](../../../../benches/crypto/pq/mldsa4/direct.py)
attributes Wasmtime 51 **fuel** for 85 pre-sorted distinct records.
Preserving function boundaries and counting calls changes the compiled
program. The diagnostic totals include that cost. Use the installed
measurements above for IC billing.

| Phase | Baseline fuel | Combined fuel |
| --- | ---: | ---: |
| Public-key hash and setup | 5,333,274 | 4,840,404 |
| Public polynomial decoding | 377,400 | 377,400 |
| Public polynomial transforms | 2,953,920 | 2,647,488 |
| Signature decoding | 805,826 | 805,571 |
| Message representatives | 1,124,465 | 623,027 |
| Challenge sampling | 1,355,589 | 802,463 |
| Response and challenge transforms | 3,297,630 | 3,297,630 |
| Matrix SHAKE128 and row setup | 39,053,046 | 37,477,486 |
| Matrix rejection sampling | 2,040,430 | 1,502,044 |
| Products | 2,569,820 | 2,569,820 |
| Inverse transforms | 3,045,380 | 3,045,380 |
| Hints and high-bit encoding | 851,586 | 851,586 |
| Reconstructed challenge hash | 3,707,989 | 3,390,174 |
| Final comparisons | 3,740 | 3,060 |
| Other | 107,999 | 100,476 |
| Diagnostic total | 66,628,094 | 62,334,009 |
| Ordinary probe total | 66,585,882 | 62,237,540 |

Both ordinary probes used at most 1,120 measured stack bytes on that
batch. The verifier workspace did not grow and neither probe grew linear
memory. The diagnostic checked 340 key polynomial decodes, 1,360 matrix
samples, 340 products and 85 final comparisons. Rebuilding the instrumented
probe after removing a duplicate inline directive changed its binary hash
but reproduced every fuel bucket and the ordinary Wasm hash.

In the installed combined profile the fixed paired matrix sponge accounted
for 42,609,480 instructions. A separate paired permutation accounted for
9,862,482. The baseline permutation alone accounted for 51,593,674.
Inlining moves work across those symbols, so subtracting the individual
function totals would misstate the saving. For the combined second call,
71,951,220 static, 430,222 dynamic, 327,786 API and 1,440,000 page
instructions reconciled to 74,149,228. The detailed stacks truncated.
The ledger had zero unexplained work.

## Local latency

The [alternating driver](../../../../benches/crypto/pq/mldsa4/alternate.mjs)
sent identical requests serially to three installations on one server,
balancing build order across the three input windows. There were 18 timed
calls after one initial call per build and population. These selected
85-signature results are local submit-to-reply ms at p50 / p95. The last
column is the median of paired differences in ms.

| Population | Baseline | Verifier | Combined | Combined minus baseline |
| --- | ---: | ---: | ---: | ---: |
| Distinct | 29.388 / 37.285 | 29.899 / 36.026 | 29.734 / 33.825 | +0.174 |
| One key | 26.863 / 37.976 | 26.601 / 37.890 | 27.213 / 34.027 | +0.015 |
| 13 interleaved keys | 34.251 / 42.970 | 37.893 / 54.229 | 38.631 / 54.839 | +2.072 |
| Mixed | 47.379 / 83.767 | 47.354 / 65.907 | 49.752 / 74.361 | +3.802 |

The host was shared. Several medians rose even as billed instructions
fell. This evidence does not establish lower latency or a trading rate.

## Hedged signatures on the combined SDK

The [worker procedure](../../../../benches/crypto/pq/browser/README.md)
was repeated against the combined SDK after the
[baseline qualification](../2026-12-13-ml-worker/README.md). Headless
Chromium 142.0.7444.59 on the shared Linux desktop started 100 fresh
workers of each kind, alternating which ran first. Every worker signed
one cold request and three rounds of bursts of 1, 5 and 10. Times are
nearest-rank p50 / p95 in milliseconds. Caches may survive worker restarts.

| Worker | Creation to ready | First sign in worker | Creation through first result |
| --- | ---: | ---: | ---: |
| Scalar | 17.850 / 20.810 | 0.570 / 1.350 | 19.575 / 22.970 |
| SIMD | 18.695 / 22.190 | 0.595 / 1.355 | 20.715 / 24.425 |

| Worker | Burst | Sign | Round trip | Queued handoff | Echo | Whole burst |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Scalar | 1 | 0.465 / 1.520 | 0.575 / 1.750 | 0.090 / 0.145 | 0.080 / 0.115 | 0.575 / 1.750 |
| Scalar | 5 | 0.470 / 1.575 | 1.825 / 4.525 | 1.215 / 3.705 | 0.110 / 0.210 | 3.090 / 5.850 |
| Scalar | 10 | 0.470 / 1.435 | 3.345 / 7.660 | 2.760 / 6.925 | 0.145 / 0.330 | 6.225 / 10.090 |
| SIMD | 1 | 0.475 / 1.420 | 0.575 / 1.700 | 0.090 / 0.150 | 0.080 / 0.120 | 0.575 / 1.700 |
| SIMD | 5 | 0.455 / 1.490 | 1.760 / 4.430 | 1.175 / 3.580 | 0.110 / 0.225 | 3.105 / 5.700 |
| SIMD | 10 | 0.450 / 1.410 | 3.300 / 7.445 | 2.710 / 6.520 | 0.145 / 0.330 | 6.005 / 9.600 |

Signing includes sampling 32 fresh bytes and clearing them. Queued handoff
includes time waiting behind earlier requests. The equal-size echo isolates
transport without signing. Each request copied 2,684 bytes across the
JS/Wasm boundary (256 message, eight context, 2,420 signature). Peak signer
linear capacity remained 1,900,544 bytes scalar and 1,966,080 bytes SIMD.
This excludes browser heaps, JIT code and other workers.

All 9,800 timed signatures passed native and both Wasm replays. Across
2,034 batches with 4,268 pairs and 1,434 tails per verifier, 9,940
verdicts were positive and exactly the 30 intentionally changed rows
failed. Checks included changes to context, key, message, challenge
and hints in either lane and the tail. Rotation, restart, refusal before
reimport, partial entropy failure and successful recovery passed. Published
answers ran in separate profiles. The browser uses disposable keys. These
tests do not establish mobile latency, entropy quality or compiled
secret-operation safety.

The scalar browser module was 1,504,393 bytes, SHA-256
`4c697ddaccd5457fd9d1456f2f320d54bbb1d90d460f70fbf63f843d70fa21cc`.
The SIMD module was 1,615,832 bytes, SHA-256
`9fa4f9de171c7b9b34a0850200596564a36f7fe02fc18777e7f21e1c062e4136`.
The randomized public replay corpus had SHA-256
`d69a0ef118661a67f09e358f46073c44f0f8f7534ee476f494cc26e18bff8be8`.
A new run should generate different signatures.

## Independent checks

A separate reviewer checked the integrated verifier and hash changes
against `3bdf9caa6`. Each of four wasm32 configurations toggling SIMD
and the public transform feature matched RustCrypto and fips204 on 2,304
three-record cases (6,912 verdicts). The cases covered all verdict masks,
malformed signatures and lengths, key replacement, failed-lane recovery
and dirty workspace reuse. Each build also passed 1,521 streamed and 40
fixed SHAKE comparisons with OpenSSL. Running the extracted grouping
logic through 429 calls per build preserved all 28,119 verdicts.

Disposable instrumented tests exercised 8,192 matrix prefixes and 4,096
challenge prefixes, including 4,180 and 2,993 full replays respectively.
All 262,144 signed row arithmetic checks passed. The review found no
blocking correctness issue. The SDK guide now distinguishes the 65q²
bound for prepared keys from the 221q² bound for fresh pairs. This was
a focused review without a formal security audit.

The clean native harness at `ed4fdaea41ca0dd7a4788bfa3743978ec880e5de`
passed 107 tests across eight tasks. Both external leanXMSS tests passed
separately. Results SHA-256 was
`db79b12c5b68bda35394eafd5ddc69c23303c7a52bc8a379ad12811707e3acb2`.
After adding the log workspace to discovery, a second clean harness at
`d829abc883861741bf3326d3e34bea4c8a210d1d` passed the Wire prerequisite
and 17 native and host tests. Results SHA-256 was
`3fec11593c16be5fcf6d2c59877d837b29b522c9b45f185c5e0afa8e1722a5c1`.

## Temporary writes with the optimized verifier

The [log fixture](../../../../benches/crypto/ml-log/README.md) was rebuilt
against the optimized SDK and run with `--profiles`. The
[original log experiment](../2026-12-13-ml-log/README.md) gives the
baseline SDK numbers and allocation checks. Both runs use synthetic
four-action envelopes, configured keys and the same three rotating corpora.
They cannot diagnose the original Schnorr page-count change in Nano.

The integrated run compared 24 fresh installations and 408 updates.
Each sequence started with 12 consecutive appends, then one short append,
a truncated column, a bad slot, a bad signature and successful recovery.
A separate query after every call checked the stable cursor, physical
digest, decoded history digest and count. All 336 appends and 72 refusals
matched across modes and traced and ordinary runs. The scheduled work
included 19,680 signature checks. The request sequence digest was
`36488c39e716723dcf29ebd454b067980b64f3c50c843a1d7d38cb07f0215518`.

Medians cover the first 12 updates including the first allocation. Heap
and stable counts are committed 4 KiB pages per call. Warm allocation
counts cover the last 11 updates and only explicit payload requests.
The time column uses ordinary, untraced local submissions.

| Packs / keys | Input and output | Whole instructions | Heap | Stable | Warm allocations / bytes | Median ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 32 / 13 | Owned, Vec | 21,174,356 | 54 | 1.5 | 6 / 191,228 | 19.23 |
| 32 / 13 | Owned, grants | 20,999,319 | 51 | 1.5 | 4 / 182,662 | 18.90 |
| 32 / 13 | Borrowed, Vec | 20,644,696 | 11 | 1.5 | 3 / 13,942 | 18.18 |
| 32 / 13 | Borrowed, grants | 20,469,797 | 8 | 1.5 | 1 / 5,376 | 17.93 |
| 85 / 85 | Owned, Vec | 80,064,504 | 131 | 2 | 6 / 507,888 | 32.16 |
| 85 / 85 | Owned, grants | 79,076,068 | 126 | 2 | 4 / 485,187 | 32.11 |
| 85 / 85 | Borrowed, Vec | 78,962,317 | 15 | 2 | 3 / 36,981 | 28.97 |
| 85 / 85 | Borrowed, grants | 77,973,874 | 10 | 2 | 1 / 14,280 | 29.09 |

Each route copied the request from the IC once (88,646 or 235,457 bytes).
Borrowing eliminated the next 88,640 or 235,450 field-copy bytes. Grants
also switch to a one-pass projected encoder. Restoring the input, verifier
and output grants cleared 127,002 or 289,697 bytes. The two durable
cursors reached 25,600 and 66,176 bytes on every route.

To time copy and decode separately, the extra copied control has explicit
frame ownership and two owned fields. The following phase medians include
counter overhead. Fees can fall inside an interval. The columns compare
that control with the borrowed input and caller-owned output route.

| Interval | 32 copied Vec | 32 borrowed grants | 85 copied Vec | 85 borrowed grants |
| --- | ---: | ---: | ---: | ---: |
| Frame and IC copy | 570,418 | 409,509 | 1,037,374 | 876,320 |
| Wire decode | 571,569 | 1,341 | 1,038,143 | 1,367 |
| Open and hash | 795,280 | 875,280 | 2,190,089 | 2,190,089 |
| Group and verify | 17,790,386 | 17,790,386 | 72,516,027 | 72,516,027 |
| Verifier exit | 10,858 | 10,858 | 10,858 | 10,858 |
| ICWire encode | 826,597 | 494,909 | 2,191,862 | 1,048,229 |
| LZ4 and header | 219,763 | 374,260 | 562,051 | 709,225 |
| Stable append and digest | 207,747 | 207,747 | 255,320 | 255,320 |
| Output exit | 1,830 | 4,017 | 1,658 | 9,751 |
| Input exit | 2,062 | 33,015 | 1,871 | 86,919 |

On call 12, the copied control still had differences on 22 or 58 frame
pages, 3 or 8 envelope pages, 19 or 51 signature pages, 2 or 3 Wire
pages and 1 or 2 LZ4 pages. The borrowed grant route had none in these
ranges. Only four stack pages, two other pages and two or four entry
pages changed. Both routes restored the verifier. These snapshots locate
changed bytes and cannot identify the last writer to a reused address.

The full change saved 3.33% and 2.61% of long-update instructions. For
the next one-pack request, both routes appended the same 86 bytes. Heap
changes fell from eight pages to six, while dirty heap regions doubled
from three to six. The heap fee rose from 560,000 to 1,040,000, the stable
fee stayed at 160,000 and the whole rose from 1,794,251 to 2,259,826.
**Keep the small-call control** when choosing output storage. Separate
aligned grants cost 465,575 additional instructions in this case.
The 24 detailed ledgers reconciled. Call 12 paid 160,000 stable instructions
at 32 and 320,000 at 85 where the append crossed a 64 KiB boundary.
Detailed stacks truncated. The ordinary heap counter alone cannot supply
those stable fees.

## Builds and accounting

The [group comparison guide](../../../../benches/crypto/pq/mldsa4/README.md)
records the exact commands. Use the pinned nightly of 15 October 2026,
rustc `7df81381d027710708209f36b98d11b1c88f8d2e`, Node 24.22.3 and
OpenSSL 3.6.5. The installed runs used the canonical wasm32 builder with
debug artifacts and source archives, plus local PocketIC SHA-256
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
The [delta review](../2026-12-13-scratch-delta/README.md) explains the
scheduler comparison. A second source review used IC
`49a94778d9aff90139cadc4f9c14b98b2aae42a4` and profiler
`8af7d761dbcec25956bd4671db5e410ed6ed7f95` with IC gitlink
`ee8086a9773725fd1058832a9400297cf0990112`. These source pins explain
accounting and do not establish binary provenance. Whole instructions
include heap and stable fees once. Extra scheduler work is outside this
counter. Restoring stable bytes still counts the writes.

| Build | Source revision | Prepared bytes | Prepared wasm32 SHA-256 |
| --- | --- | ---: | --- |
| Baseline | `1d5ea0afeae12950bfd508712ac81c6d38fb7f6b` | 424,152 | `5bced8675aeb6fbb9d6481cd4887a41e14df34a219d60ecd396d284a392075be` |
| Verifier | `159371eddc9e1708733ccb0ce1d588e0cbaeb1dc` | 428,796 | `49bf682c23ca80587c25474fd8ef8d3b6828082b560a672ac21b05ff09cb890a` |
| Combined | `3116e07a8d9621aa6d7d66c8f81df920f2fd24e3` | 449,536 | `433cdb84d261bcd26a3df68bb2daae0841624c6615253c261dce505cd068ba8e` |
| Scalar | Combined, disposable feature and target changes | 383,111 | `3af7de29dab2c87b9bd91db48477c6e8f0c48fd4f9db79cf39ddb07cb1ad0e6d` |
| Log | `d829abc883861741bf3326d3e34bea4c8a210d1d` | 334,690 | `49ccbda26cee960c27a995dcc5129c12dac909569ab33c45f253a770d0896a2f` |

SDK closure digests use sorted repository-relative paths under
`cdk-rsx/` in each manifest. Each line is the file SHA-256, two spaces,
path and LF. Omit top-level hidden directories except `.cargo/config.toml`.
All five manifests reported unchanged inputs across compilation.

| Build | SDK Git tree before scalar overrides | Files | SDK closure SHA-256 |
| --- | --- | ---: | --- |
| Baseline | `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a` | 1,761 | `394f4372093e4e80b6b96d6a2426ef3ae14eb38e003a25072123832ba59490a1` |
| Verifier | `9a7ad7bbfd6ee57842769cfe1a7b1f211bc54345` | 1,744 | `8e1671bb57845a10b3040a70d8bc37326459e7c769f3caf1bd8044f3e39419d4` |
| Combined | `260a885b2569c9b9440ee6c9e9671b4b36617760` | 1,761 | `9c81d185b4922b3742190ee49d4c0d9b010996705194309a605db6c167a2ca18` |
| Scalar | `260a885b2569c9b9440ee6c9e9671b4b36617760` | 1,744 | `a192088df8ff51afc5576987fec0badaf0f72fb88f0c7b6d30b49a1e6b592e8b` |
| Log | `c7fdc50136209c2ecd0e23770d60abfa5130f640` | 1,761 | `f4e603ac8ca9f72e9fb0a29a9f8802bb4a406d09ec079ac8f926232c24857478` |

The verifier and scalar builds used Git exports, omitting 17 local Takt
test source sidecars. The surrounding checkout recorded by the builder
was `72e0e46ca8c84b47d844266e80925fec153cfdde` for verifier and combined,
and `023b4ce6ffc709019dae0054a74b602e25cf6be7` for scalar. The combined
build also included the browser fixture in the wider benchmark source
inventory. The log build started at `67b7dc74f` before research notes
and harness registration landed. The SDK changes between the combined
and log builds were a test and the ML-DSA README. Rebuilding in a new
directory can change identities. Retain the new receipts for comparisons.
