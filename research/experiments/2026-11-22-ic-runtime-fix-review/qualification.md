# SDK fix qualification

Measured on 2026-11-22 against unified commit
`d8e99603848d87935b776cdce73b6c2a213aa0c6`, SDK tree
`869a57055fb45528ab6b424b5402541765310ba1`. This branch already contained the
Takt demo slowdown, so both artifacts include it. The candidate is a frozen
working-tree snapshot. The SHA-256 of its binary SDK diff is
`34a5542fbdc47f055af203389452045a6fd2cadb2588f4f2fd63fe8fe1f1d2f9`.

## Method

Build and run the four [PR benchmark screens](../../../docs/ci-benchmarks.md)
with the canonical adapter, using an independent clean baseline and frozen
candidate. Use the baseline versions of the two edited PocketIC lifecycle
scripts in both benchmark checkouts. They run in separate correctness tests
and the benchmark fingerprint includes them even though these screens do not
execute them. The first candidate run with the lifecycle edits therefore
failed comparison admission. The rerun used the same workload definitions
with the same SDK patch. `tools/results.py` admitted matching toolchain,
flags, runtime, populations and logical work. Check increases at zero
tolerance for every reported metric.

Both sides used rustc nightly-2026-10-15 for canonical wasm64 builds, the same
locked host dependencies, and PocketIC 16.1.0 with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The runtime semantics were checked in the
[review of replica source](README.md) at
`ee8086a9773725fd1058832a9400297cf0990112`.

## Results

All four screens passed with zero increases in the canonical comparison
metrics. The Heavy16 auditor checked 44,176 execution records from the exact
installed Wasm on each side. Both runs completed 18,000 root workflows and
1,200 child workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint
messages and 1,024 verified blocks with zero traps or rejected ingress.

| Heavy16 metric | Baseline | Candidate |
| --- | ---: | ---: |
| Replicated instructions | 117,007,404,531 | 116,945,346,181 |
| Heap page instructions | 47,442,800,000 | 47,388,960,000 |
| Grown fleet Wasm memory, bytes | 504,365,056 | 504,365,056 |
| Fleet stable memory, bytes | 0 | 0 |
| Simulated drain time, ms | 29,400 | 29,400 |
| Workflow p95 latency, ms | 11,400 | 11,400 |
| Physical calls | 2,385 | 2,385 |

Replicated instructions fell by 62,058,350 (0.053%). Root p95 latency was
12,000 ms and durable queue p95 was 600 ms on both sides. The full trace also
shows 931,161 more nonreplicated query instructions (0.011%). The largest
increase came from `takt_inspect` during inspection and verification.
The 760 state queries during the primary run used 5,118,459 fewer
instructions. The per-entry audit recorded 86,741 more instructions in
the global timer hook and 7,155,759 more in the timer self-call endpoint,
with the same execution counts. Both gross increases accompanied higher
page charges. The aggregate replicated and page-instruction totals fell.

| Screen | Matched rows | Instruction change range | Wasm bytes, baseline → candidate |
| --- | ---: | ---: | ---: |
| RRT Heavy16 | 1 | -0.053038% | 2,385,854 → 2,385,672 |
| Compression | 44 | -0.001727% to -0.000001% | 328,557 → 328,347 |
| Collections | 59 | -0.173770% to -0.000587% | 425,090 → 424,872 |
| Crypto | 8 | -0.000718% to -0.000004% | 3,796,003 → 3,795,801 |

## Build identities

The adapter reported the following SHA-256 values for the installed Wasm and
the source closure.

| Screen | Revision | Wasm | Source closure |
| --- | --- | --- | --- |
| RRT Heavy16 | Baseline | `1e013e89745a3c50e272d3ac15121ede44bd4cc0b3b799e3f6281fc1c2fed3a3` | `7df5157826670ac622945678d097fa5dad290f6552643b51b4880f485149120b` |
| RRT Heavy16 | Candidate | `5d1a776f3982a717d2309b1fb23d4e129de0b19983d2b1c5bbdc46849aeba3ce` | `ee0db437986d64b696de1669ecc2b72a22d5145a2539f1e86ec64143b6e6d3ac` |
| Collections | Baseline | `f99c28d23490b3ece9ef89a49a12eeb5fa4380ab1f6aa9cd921dd26f83e0320f` | `f7ca64d908faf4e6737cc5a59cfbc18786660a7c8afea3030d25c94d09b914fa` |
| Collections | Candidate | `99c71aebc5e7d1c3b931ed4fdf8328d3d6160b77a201892a49023a16b9c4d662` | `5d41429383585a95a2b8950195332dd224bc38b2862e197c70f9097f8a7daca4` |
| Compression | Baseline | `b6dacc9e8584daa0d1253181b5104457f2fa3ce7720713fcaf1b6bdfb2f319ff` | `f5f1cb0b36e2425b11e354ad8c8878ed5ac7430c6fb2224a7e8375b4c6a644d3` |
| Compression | Candidate | `ad454664ded2738eaf4b6bdb1279140a745c7f3c428346362434f247566efe2d` | `ad332b537c5d0503eb1c782a663112427c57067931e06f9df12f39f3a20b4e3c` |
| Crypto | Baseline | `37195e3a70edee6d4c0cdea1937381083f4e6b2101933079d88cee6b7b9965e9` | `c1d882e7356b1ee9f9e2255d1162e925c3eb8da9da4ae990acd5157dc9a6575e` |
| Crypto | Candidate | `87894e0e3d2b9fa20dd1310bd051b984ca6488ac39d14c3d7bc8a8a29ce621f1` | `86a3e42321927fee17bedc7f9a0d0800eba0b89e7730d24c56b4a2c1656e754c` |

The separate Heavy16 trace audit hashed 1,666 build input records. Its source
closure digest was `a6b3a1906bbc05988f11d1fc64efa94730289af919067a549cb564413ed32b07`
for the baseline and `35c10c64975c0c2291a92ff7eb58af27e8b6de558b467fe5998ebee9329dbba6`
for the candidate.

## Correctness and coverage

The selected root harness passed 19 tasks, including native and static
checks and all 14 PocketIC RRT correctness cases. The RRT cases included
cross-subnet calls, fairness, byte-exact retries and drained KEEP.

The Takt generator rejected shared entries and accepted nested and disjoint
branches. The seven Heavy16 workflows emitted identical Rust in both builds.
Executor native tests covered method ownership and callback polling. The
PocketIC SDK lifecycle test covered an ordinary query in replicated and
nonreplicated modes and a same-subnet composite query callback. The composite
fixture used a bounded raw Wire export because the typed client generator
currently accepts ordinary query and update exports. The Candid lifecycle
test exercised the declared transform through a mocked HTTPS outcall on
PocketIC, including its management-only caller guard.

Reactor's Wire and Tripwire tests covered admission at the exact bound,
oversized replies, publication refusal and retry data. An oversized reply
traps before the outgoing frame is enqueued. A repeatedly oversized route
still needs an application-level bounded outcome. Peer limits are an
installation convention. Already queued oversized frames need owner-level
recovery or drain before an upgrade.

The timer unit test verified a rejected or uncertain periodic tick's retry
cannot open a second periodic stream. Heavy16 uses one-shot timers, so its
measurements cover the shared timer cost. The retry may still execute the
handler again. Application code owns any deduplication.
