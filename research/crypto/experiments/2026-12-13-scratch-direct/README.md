# Borrowing Wire input and verification scratch across a signature batch

13 December 2026 · Installed wasm64 and wasm32 · Local application subnet

**For a sustained batch of 100 distinct signatures, borrow the request once
and clear it together with the verifier.** In this experiment a warm update
committed a median 12 KiB for either signature scheme on either width. The
ordinary typed path committed 748 KiB for ML-DSA-44 and 1,136 KiB for
leanSPHINCS. The combined path also used fewer instructions. Single-record
updates and malformed requests could cost more.

## What happens across checkpoint rounds

Two fresh wasm64 installations each handled one cold update followed by
512 measured updates. Each update verified 100 distinct ML-DSA signatures
and overwrote one separately aligned 4 KiB heap page. That page holds a
little-endian counter, the first 32 record bytes and the counter's low byte
repeated through the end. Every update was followed by a query comparing
all 4,096 bytes. Both modes verified the same 51,200 warm records in order.

| Warm metric | Ordinary | Combined cleanup |
| --- | ---: | ---: |
| Execution rounds | 8–519 | 525–1,036 |
| Checkpoint round | 500 | 1,000 |
| Whole instructions, total | 57,804,363,769 | 54,649,997,305 |
| Whole instructions, median / p95 | 112,900,217 / 112,923,649 | 106,739,345 / 106,762,777 |
| Dirty 64 KiB regions, median | 17 | 10 |
| Committed heap KiB, median / p95 | 752 / 800 | 16 / 16 |
| Committed heap KiB, sum | 393,136 | 8,192 |

This saved **97.92% of cumulative committed bytes and 5.46% of instructions**.
The sum counts each execution's contribution even when later updates write
the same pages. It measures neither unique pages nor the checkpoint file
size. Each run completed one update per round. Neither hit the scheduler
limit, so this run cannot establish a stall duration or a throughput gain.
The [separate pressure probe](../2026-12-13-scratch-delta/README.md) shows
the conditions under which restoration changed eligibility by one round.

## Where the savings came from

The [ordinary route](../../../../benches/crypto/pq/canister/src/lib.rs) receives
an owned byte buffer through typed Wire. The generated handler also needs
encoded request storage. The [scoped route](../../../../benches/crypto/pq/canister/src/scratch.rs)
takes the same bounded Wire tuple from the synchronous argument source.
It copies the request once into a grant and borrows the decoded byte string
from that packet. The original selectors, entire record list, paired backend,
empty context and reply schema are the same in each mode. The reply owns
verdicts in input order. Its instruction field varies with the measured work.

* **Ordinary** uses owned decoding and the original verifier.
* **Verifier** keeps owned decoding and restores only the in-place verifier.
* **Input** restores only the borrowed packet and uses the original verifier.
* **Reuse** borrows both on the same aligned allocation, with arbitrary old
  contents on reentry. This private comparison never clears the live prefix.
* **Clean** performs the same work as reuse and restores one combined grant.

A single aligned allocation has a 2,125,888-byte logical cap and reserves
33 Wasm pages (2,162,688 bytes) on first use. Both combined modes put the
verifier first and the packet immediately after it. The typed workspace is
28,736 bytes for ML-DSA and 648 for leanSPHINCS. At N100 the requests were
376,806 and 571,806 bytes, yielding grants of 405,542 and 572,454 bytes.
Input-only and verifier-only grants cover just their respective component.
Clean, input and verifier each restore exactly the bytes granted. Ordinary
and reuse restore none. Reported Wasm memory stayed at 481 pages for the
direct runs, including the twelve small calls immediately after peak use.
Reservation still consumes allocator capacity.

ML-DSA groups complete encoded keys, prepares each unique key once and
scatters every decision. The in-place implementation uses borrowed public
key bytes, two SHAKE streams over inactive row storage and deferred public
SIMD reductions. See [bounds and stack probes](../2026-12-13-scratch-crypto/README.md).
The lean implementation keeps the paired verifier and borrows its working
storage. No secret operation or retained key is involved.

### 100 distinct signatures without history

Each line has its own new installation and one cold call before 32 changing
warm calls. Whole and heap columns give median / nearest-rank p95. Whole
instructions in millions include page charges. Exit is the median interval
from the end of the body through scope return, including counter overhead.
Times are median / p95 from the first five warm calls on a second installation
with both observers disabled. At five samples the p95 is the maximum.
Shared-host times include local transport and should only be used as checks.

| Width | Signature | Mode | Whole M | Page M | Dirty regions | Heap KiB | Exit instructions | Untraced ms |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | ML-DSA | Ordinary | 112.820 / 112.840 | 2.64 | 16 | 748 / 796 | — | 40.25 / 41.88 |
| 64 | ML-DSA | Verifier | 108.073 / 108.094 | 2.72 | 17 | 744 / 744 | 12,714 | 40.45 / 43.08 |
| 64 | ML-DSA | Input | 111.565 / 111.586 | 1.60 | 10 | 16 / 64 | 162,489 | 44.20 / 45.58 |
| 64 | ML-DSA | Reuse | 106.564 / 106.585 | 1.60 | 10 | 384 / 412 | 323 | 39.80 / 40.84 |
| 64 | ML-DSA | Clean | 106.739 / 106.760 | 1.60 | 10 | 12 / 12 | 174,800 | 40.76 / 42.51 |
| 64 | leanSPHINCS | Ordinary | 554.227 / 554.236 | 3.60 | 22 | 1,136 / 1,136 | — | 78.89 / 79.17 |
| 64 | leanSPHINCS | Verifier | 554.231 / 554.240 | 3.68 | 23 | 1,128 / 1,128 | 714 | 81.39 / 86.37 |
| 64 | leanSPHINCS | Input | 552.382 / 552.391 | 2.08 | 13 | 20 / 20 | 246,237 | 75.28 / 80.83 |
| 64 | leanSPHINCS | Reuse | 551.899 / 551.907 | 1.92 | 12 | 572 / 572 | 323 | 74.67 / 78.90 |
| 64 | leanSPHINCS | Clean | 552.145 / 552.154 | 1.92 | 12 | 12 / 12 | 246,520 | 73.71 / 74.61 |
| 32 | ML-DSA | Ordinary | 109.890 / 109.911 | 2.56 | 16 | 748 / 796 | — | 39.72 / 45.85 |
| 32 | ML-DSA | Verifier | 105.232 / 105.253 | 2.72 | 17 | 744 / 744 | 10,908 | 41.00 / 43.55 |
| 32 | ML-DSA | Input | 108.693 / 108.713 | 1.60 | 10 | 16 / 64 | 138,881 | 39.25 / 42.95 |
| 32 | ML-DSA | Reuse | 103.725 / 103.745 | 1.60 | 10 | 384 / 412 | 291 | 37.34 / 39.70 |
| 32 | ML-DSA | Clean | 103.874 / 103.895 | 1.60 | 10 | 12 / 12 | 149,404 | 38.78 / 39.00 |
| 32 | leanSPHINCS | Ordinary | 547.080 / 547.087 | 3.52 | 22 | 1,136 / 1,136 | — | 81.56 / 85.85 |
| 32 | leanSPHINCS | Verifier | 547.164 / 547.172 | 3.68 | 23 | 1,128 / 1,128 | 672 | 81.14 / 83.66 |
| 32 | leanSPHINCS | Input | 545.279 / 545.286 | 2.08 | 13 | 20 / 20 | 210,452 | 72.39 / 75.04 |
| 32 | leanSPHINCS | Reuse | 544.832 / 544.840 | 1.92 | 12 | 572 / 572 | 291 | 77.72 / 82.16 |
| 32 | leanSPHINCS | Clean | 545.043 / 545.050 | 1.92 | 12 | 12 / 12 | 210,692 | 76.15 / 79.53 |

Verifier-only cleanup left most request bytes changed. Input-only accounted
for most of the delta reduction. The isolated **price of clearing** comes
from pairing clean with reuse on identical updates. On wasm64 the median
cost was +174,490 instructions for 372 KiB saved in ML-DSA (469.1 per KiB)
and +246,210 for 560 KiB in leanSPHINCS (439.7 per KiB). On wasm32 the
respective costs were +149,135 (400.9 per KiB) and +210,423 (375.8 per KiB).
If instruction budget alone binds, reuse wins that comparison.

The cold ordinary / clean calls with no history cost 112.813 / 107.299 M
for ML-DSA and 554.228 / 552.879 M for leanSPHINCS on wasm64. On wasm32
they cost 109.884 / 104.434 M and 547.080 / 545.776 M. Cold clean committed
36 KiB for both signatures and widths, versus 800 and 1,140 KiB ordinary.
With history enabled, warm clean committed 16 KiB at N100. The ordinary
medians became 752 and 1,140 KiB. No call committed stable bytes.

## Limits of the recommendation

The following are median paired differences in **whole instructions** for
clean minus ordinary over four changing updates per size, without history.
The N100 comparison uses the 32 warm updates above. N1 after peak was
also repeated twelve times. Each series used its own full packet.

| Records | ML-DSA wasm64 | ML-DSA wasm32 | leanSPHINCS wasm64 | leanSPHINCS wasm32 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | +33,716 | +112,030 | +75,614 | +155,505 |
| 32 | −2,010,454 | −1,935,794 | −848,626 | −779,144 |
| 99 | −6,030,374 | −5,965,466 | −2,078,183 | −2,032,921 |
| 100 | −6,080,872 | −6,016,092 | −2,082,136 | −2,037,219 |
| 256 | −15,397,235 | −15,353,476 | −4,956,045 | −4,965,816 |
| 500 | −29,948,472 | −29,937,764 | Over request cap | Over request cap |

The N1 wasm64 premium bought 56 KiB less delta for ML-DSA and 20 KiB less
for leanSPHINCS. A truncated row cost an additional 250,791 and 236,848
instructions respectively. Validate cheap shape constraints early when an
application can do so. Avoid reserving this large grant for a stream of
single records without measuring its actual budget. The maximum grants
here were 1,912,742 and 1,464,462 bytes.

At N100 the one-key and ten-key ML-DSA groups took 40.837 M and 52.981 M
instructions on wasm64 clean. All groups, odd counts, alternating mismatches,
full-work invalid signatures, early invalids and the valid call following a
truncated batch matched every verdict and prepared-key count. The lean
early-counter mutation used only the independently checked first 100 rows.

## Accounting and reproduction

Follow the [direct runner instructions](../../../../benches/crypto/pq/README.md#committed-heap-delta-on-successive-updates)
with the pinned compiler, Node 24.22.3, the application subnet and
`@dfinity/pic` 0.16.1. Use a fresh private instance and result directory
per command. The source of a request advances by 17 complete records
modulo the available population on every update. The 500-row sequence
therefore wraps in the long test. Consecutive packets differ.
All measured calls use the delta-capable PocketIC executable
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
The [accounting note](../2026-12-13-scratch-delta/README.md) distinguishes
this binary from the IC checkout and explains the round and tracker checks.

The original matrix contained 4,518 traced updates and 360 controls without
observers. This includes the bulk-fill comparison, the long run, the size
and rejection matrix, and diagnostic pairs on fresh installations. Every
measured update had one committed attempt, complete memory counters and a
scheduler delta matching the 4 KiB heap and stable counters. There was no
discarded work in these direct runs. All eight instruction profiles matched
their unprofiled partners and reconciled with no unexplained instructions.
Origin stack detail was truncated. Do not assign the whole savings to
individual source lines.

For the first warm wasm64 ML-DSA update the ordinary and clean profiles
charged 5,857,185 and 1,104,670 dynamic instructions respectively. Page
charges fell from 2,640,000 to 1,600,000. The leanSPHINCS pair reduced
dynamic charges from 2,163,430 to 1,526,707 and page charges from
3,600,000 to 1,920,000. The remaining small committed pages include the
runtime and harness. These measurements do not identify their precise
owners or justify clearing the stack or arbitrary freed pages.

The first bulk-fill control used the same signed files, five modes, no
history, eight warm N100 updates per mode and five untraced warm samples.
Use `--compact --history off --rounds 8 --plain` with that canister revision
and the current host runner. The median clean scope exit went from
405,996 to 174,800 instructions on wasm64 ML-DSA and 405,956 to 149,404 on
wasm32. For leanSPHINCS the corresponding changes were 572,908 to 246,520
and 572,868 to 210,692. The ML-DSA code also changed between artifacts.
Use the [same-module clearing controls](../2026-12-13-scratch-controls/README.md)
to isolate vector stores from fill, and the paired reuse comparison above
for the cost of restoring the exact crypto grant.

### Source and artifacts

Canonical builds used `nightly-2026-10-15`, SIMD128, ThinLTO, one codegen
unit, `simd128-ntt,scratch-bench`, locked offline dependencies, debug
artifacts and source archives. Both widths at each revision shared the
archive hash. The benchmark host and offline replay tools are present at
`a7a0c49de64b928c7fb5bce8a8e142ebe9dce6fb`. An early build detected
a native-test edit during compilation and was discarded. Only builds
with unchanged source and validated canonical outputs were installed.

| Revision | Unified commit | SDK Git tree |
| --- | --- | --- |
| Bulk fill | `fec0b2518489415bec22a5d2386966ec23fa9c0e` | `8c491a35b91b4839bbc11eec5f510ee22a53adb2` |
| SIMD comparison | `02c70f8ba0db02fbf8a2e47b4f778d61cadb2139` | `d815d148f0d8d1d801a2712d53b0df7904b07480` |
| Integrated replay | `0f903ed60fd24a99f76ad353fa3f8b8afc601c56` | `403f2c30bf8870655307a093b44fc59f5519ad1b` |

| Artifact | SHA-256 |
| --- | --- |
| Bulk wasm64 | `15ea205819fb708e99c91288421cd75eb6fcdd887bd7b9bf44a7c04f56d3ce9f` |
| Bulk wasm32 | `b4ef3eb96411dfab600746ba19dde148fba6970c96cb18f53a61423ae7aeca22` |
| Bulk source archive | `5daa396c59de65897066964428ff076a35334695320b0788f848abbf1a410da9` |
| SIMD wasm64 | `a7ff919483af144e7f153e586ce8ab37a33daad2776e3dd65140a43facbe1f24` |
| SIMD wasm32 | `fa871e0e9af1aafd8b6c6610b547d63547a926bf80a96274096e9f2f7cc4187c` |
| SIMD source archive | `d2c033c9ac5737a1028b22d4eb6b11c6e8f33f2b6722fc4fbd685a0b4ea8d9c3` |
| Integrated wasm64 | `4bedae481495914f2b0544ed1bcf75377dd4410ac42eb0c0966ff335b18a4bd6` |
| Integrated wasm32 | `db69292398d9725b119cc8a3e46b9a6e99a202d07d5f0d6011c8fe6d03010b1a` |
| Integrated source archive | `2262dfca8ce5d5901bc24816e4742e73e179785ee68fd3c6bcfbb072408b1f03` |
| ML-DSA distinct, 500 | `c1bf365b016f0e24d154e7f726df8484cdb6fecf09733be22b941dbc51fbef83` |
| ML-DSA mixed, 500 | `08ec1a058ad12f340e65c8f92b71f6f6d2de72eb1128e90314172b4b7e3857cb` |
| ML-DSA one key, 500 | `cb1eecd17e91e9799788ad98482c2b26a07f0d5bb49d9d1f7359fac7928ab4de` |
| leanSPHINCS distinct, 500 | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| leanSPHINCS mixed, 100 | `45e240d9b404e689f97e8cad172ae2179f09f02ccd71e3ad4572c888982de0f8` |
| leanSPHINCS one key, 100 | `64d5b649242d80f678d66251712753ef2e02a638182e8f41a1ceabb5e09112b2` |

OpenSSL creates new public test vectors on regeneration. Use one generated
set across all comparisons. The lean fixtures come from the pinned
upstream generator. Keep generated evidence private and disposable.

The integrated SDK tree passed 97 native and documentation tests in six
isolated root harness tasks at `a7a0c49de64b928c7fb5bce8a8e142ebe9dce6fb`.
The source was clean, unchanged and qualified. The results digest was
`50cee1e47fd967f9ff469213085172d338869ae98327fcd4323106f922450b99`.
See [suspension and upgrades](../2026-12-13-scratch-platform/README.md)
for independent lifecycle evidence and [proof results](../2026-12-13-scratch-proof/README.md)
for the 512 KiB opening table. The allocator and executor retain their
existing behavior, so the shared-runtime Heavy16 comparison was outside
this opt-in evaluation.

### Integrated replay

Adding the examples and test registrations changed the source closure from
22,399 to 22,401 inputs. The prepared modules changed by 32 bytes in the
data section and 1,796 bytes in custom sections on each width. The Wasm
code sections were identical. Their SHA-256 digests were
`a35c12e32bb008c81b9c1d48aac313ec8e85c39ea93cab2b5a8a591b76170476`
for wasm64 and
`e68bb263799ba5f3daf6c7cbff1ee22e527e5e2a35e369e73bf9903f6dc52173`
for wasm32.

The integrated binaries were installed and measured again. The 4,578
updates covered 436,360 signature decisions, including 240 untraced calls
and eight detailed profiles. All matched the earlier SIMD run on requests,
replies, verdict order, key preparations, history, scope exit and body costs.
Every traced update also matched whole instructions, page charges, dirty
regions, committed bytes, attempt accounting and scheduler rounds. The
[summary tool](../../../../benches/crypto/pq/scratch-summary.mjs) checked the
replayed ledgers independently. The 512-update experiment reproduced both
cumulative totals. Elapsed times varied. On the integrated binaries the five
warm untraced N100 calls without history gave the following local values.

| Width | Signature | Ordinary median / p95 ms | Clean median / p95 ms |
| --- | --- | ---: | ---: |
| 64 | ML-DSA | 39.46 / 42.19 | 36.13 / 38.90 |
| 32 | ML-DSA | 39.59 / 44.35 | 34.24 / 36.60 |
| 64 | leanSPHINCS | 78.17 / 79.94 | 69.90 / 75.82 |
| 32 | leanSPHINCS | 75.86 / 78.02 | 69.90 / 74.12 |
