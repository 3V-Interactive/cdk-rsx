# Durable leaf reservation for experimental leanXMSS

13 December 2026 · Round 4 B

**Keep public signing gated.** Eight native tests and a two-tab Chromium
test passed with a separate witness under an explicit trust assumption.
The witness is a local stand-in. Restoring it together with the device
defeats rollback detection. A real independent authority and exclusive key
custody remain open, as does full-tree generation.

## What changed

The [SDK verifier](../../../../cdk-rsx/crates/crypto/lean-xmss/README.md)
accepts any u32 leaf. The [aggregate claim](../../../../benches/crypto/lean-vm/README.md)
omits it. Neither records prior use. The [previous oracle](../2026-12-13-pq-xmss/README.md)
generated one pruned key per record with a single real leaf. The
[private fixture](../../../../benches/crypto/lean-xmss-state/README.md)
uses the pinned upstream signer repeatedly on one key per range. There
are no SDK changes, new public APIs or deployment steps.

For each authenticated key and leaf, there can be **at most one exact
message**. Even re-signing that same message is prohibited here. A single
exclusive session covers admission, signing, persistence and release. A
trusted authority must serialize all clients, bind a unique enrollment to
the key, and retain an authenticated, non-rollbackable SHA-256 commitment
to the complete request history. The seed and authorized path to it must
remain exclusive. The application supplies the seed and controls storage.
The deterministic upstream primitive provides none of these guarantees.

| State observed under that authority | Decision |
| --- | --- |
| Missing proof, failed read, wrong key or range, or mismatched digest | Refuse all use, including retries. Require a new key unless the authority proves recovery of the exact latest state. |
| New request and capacity | Persist the reservation, verify both files, then use its leaf once. |
| Reservation left by an interrupted call | Burn the leaf and the request ID. The next request receives a different leaf. |
| Saved signature | Verify and release the stored bytes, even after exhaustion. |
| Same ID and different message | Reject, including when the original reservation was burned. |
| No remaining leaves or insufficient log space | Reject new work before writing. |

Each [transition](../../../../benches/crypto/lean-xmss-state/src/protocol.rs)
flushes the new witness before appending and flushing the event, then reads
both back against the intended digest. Only the uninterrupted call may sign
after the first transition. Only bytes read from the completed second
transition may leave. A gap between files can make the key unusable.
Rewinding the witness to regain availability, relying on a local counter,
or regenerating an uncertain signature would all violate this design.

## Failure and concurrency checks

* [Native tests](../../../../benches/crypto/lean-xmss-state/src/tests.rs)
  reopened real files across 11 cuts, before and after each of four durable
  writes, on both sides of signing and before release. A per-key oracle
  recorded signing separately from emitted bytes, checked one use per leaf
  and compared repeat responses verbatim. Each trace also tried a changed
  message and a subsequent request.
* Each write was separately lost or torn with a false acknowledgement.
  Each of six reads failed in turn. Tests also interrupted enrollment,
  removed each file, corrupted the log, swapped keys, restored a stale
  backup and tried a cloned log against the shared authority. Only the
  exact current backup could resume. A wrong seed or modified cache failed
  against an independently held public key. The last two u32 leaves were
  exhausted without wraparound, followed by a successful late retry.
* Four Linux processes first observed a held file lock, then raced for
  three IDs including one duplicate. Exactly three leaves were used.
  Separate child processes exited after signing and immediately before
  release. The first request burned. The second replayed the persisted bytes.
* [Chromium](../../../../benches/crypto/lean-xmss-state/browser.cjs) queued
  two dedicated workers from separate tabs on the same Web Lock. The same
  request produced one sign and one replay with identical logs. A conflicting
  message failed while a distinct request consumed the final leaf.
  Exhaustion, reload, exact retry and restoration of the initial local log
  against the advanced witness behaved as expected.
* Every released signature, including retries, passed upstream, SDK scalar
  and SDK paired verification. SDK x2 returned [true, false] alongside a
  copy with a flipped final sibling byte. The upstream known answer passed
  before timing. These are sample traces under cooperative locking, without
  a power-cut test, malicious writer or proof over all interleavings.

## Matched timings

One release run per host, native followed by headless Chromium on the
same shared Linux Threadripper PRO 3975WX, affinity 20–23 and 52–55.
[Workload](../../../../benches/crypto/lean-xmss-state/src/bench.rs)
uses public seed byte 0x42 repeated 32 times, ranges starting at leaf 0,
and messages with the little-endian u64 request ID followed by bytes
`7*i+3` for offsets 8 through 35. Each signing row includes IDs 0–63
once in order, each immediately followed by one retry. Native and browser
used identical inputs, keys and signature bytes within each row.
Changing the range changes the key, the path and the randomizer search.

Times in milliseconds are nearest-rank p50 / p95 of 64 observations,
including the first. Sign covers upstream signing through byte encoding.
Delivery covers the full call, including signing, four flushed writes,
readback, hashing and all verifier checks. Retry reads and verifies the
saved reply. Both call clocks start with an open, locked session and a
loaded key. They exclude enrollment, contention, worker and module setup,
external transfer and any real remote authority. Native used file
`sync_all` on Btrfs. Browser used synchronous origin-private file
`flush` calls. They provide no measured equivalence in crash durability.

| Host and pruned range size | Sign | Delivery | Retry |
| --- | ---: | ---: | ---: |
| Native 64 | 10.93 / 54.40 | 39.38 / 79.53 | 0.481 / 0.651 |
| Native 2,048 | 52.69 / 92.39 | 79.61 / 147.88 | 0.466 / 0.649 |
| Chromium 64 | 32.77 / 167.94 | 41.39 / 196.01 | 1.080 / 1.645 |
| Chromium 2,048 | 143.45 / 269.28 | 149.96 / 274.31 | 1.165 / 1.610 |

The 2,048-leaf median exceeded the 64-leaf median by 41.76 ms native
and 110.68 ms browser. This difference includes different randomizer
searches. The matching 2,048-leaf browser run took 90.76 ms longer at
the median for signing than native. These samples do not isolate path
time or predict tail behavior under load.

The [upstream tree](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_xmss/src/tree.rs)
caches level 10 and above. It rebuilds the entire occupied lower subtree
on **every** signature, including adjacent leaves. This recomputed 64
one-time public keys per short-range signature and 1,024 per signature
in the second range. Both runs observed 120 changed siblings across 63
consecutive path transitions. A separate test crossing 1,023 → 1,024
changed 11 siblings. The full 32 × 18-byte path is in every saved
signature. There is no separate path-update write.

## Setup, recovery and capacity

All generated keys below are pruned. Generation is one wall-clock
observation. Recovery measures 64 in-memory loads from the caller's seed,
the separately pinned public key and upstream cache bytes. It excludes
disk reads and service re-entry. Full log admission is included in each
retry above. The 65,536-leaf case measures construction and recovery only.

| Real leaves / signatures tested | Cache bytes | Native generation ms | Chromium generation ms | Native recovery ms p50 / p95 | Chromium recovery ms p50 / p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64 / 64 | 26 | 2.92 | 20.10 | 0.0199 / 0.0202 | 0.030 / 0.090 |
| 2,048 / 64 | 44 | 84.59 | 402.09 | 0.0187 / 0.0188 | 0.030 / 0.085 |
| 65,536 / 0 | 1,160 | 2,626.36 | 7,095.27 | 0.0249 / 0.0286 | 0.050 / 0.095 |

**No full specification key was generated.** Upstream builds 2³² one-time
keys on a single thread without checkpoints. Merely multiplying the
65,536-leaf observation by 65,536 gives about 47.8 native or 129.2 browser
hours. This is a scale estimate only. It assumes unchanged throughput and
omits any change in resource pressure or interruption risk. The full
cache would contain 2²² nodes plus eight range bytes, totaling 75,497,480
bytes. Keeping all upper levels expanded holds 150,994,926 node bytes,
excluding allocation overhead and scratch.

**Synthetic recovery control.** The pinned known answer supplies one valid
subtree. The fixture folds its first ten siblings and restores the other
level-10 entries from the upstream synthetic index pattern. The exact
75,497,480-byte cache loaded once and matched the original public key in
1,033.30 ms native and 2,135.23 ms browser. This times upper-level rebuilding
from memory. No leaf was signed under this synthetic tree. Native peak RSS
over all cases including this control was 424,036 KiB. End-of-case Wasm
linear-memory capacities were 2,031,616, 11,862,016, 11,862,016 and
433,455,104 bytes in case order, with fresh workers. Capacity includes
allocator space and excludes the browser process.

**Persistence cost.** The log has a 44-byte header. Each success appends
45 reservation bytes and 1,895 delivery bytes, plus two 32-byte witness
overwrites. That is four flushed writes and 2,004 logical bytes, excluding
filesystem amplification. A burned reservation consumes 45 log bytes.
Each 64-signature log measured 124,204 bytes plus its 32-byte witness.
Retries do no writes. The seed and trusted public key require another 32
and 36 bytes respectively outside the log, plus cache storage if retained.
The 4 MiB log cap permits at most 2,161 completed requests per key in this
prototype. Scanning and hashing the whole log does not scale to a full
lifetime. Unbounded retention at this format would take about 7.58 TiB of
log for 2³² completed requests. No safe compaction protocol was tested.

## Reproduction and identities

Use the [commands](../../../../benches/crypto/lean-xmss-state/README.md#reproduce)
with `taskset -cp 20-23,52-55 $$` in the benchmark shell. A private copy of
the Cargo registry index, package cache and pinned leanVM Git database
allowed offline lock resolution and builds. Test and release targets were
separate. Native peak RSS used Python `resource.getrusage(RUSAGE_CHILDREN)`
after running the binary alone. Both native and wasm32 Clippy passed with
`-D warnings`. Only the isolated fixture was tested.

Unified base `7359bf3930c85c28691a6cb66c030142d4579356`, fixture commit
`c7836182ce32bd51525fa33a08399bc68fb83c11`, Rust nightly-2026-10-15
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3. Thin LTO, one
codegen unit, panic abort, default target features, x86_64-unknown-linux-gnu
and wasm32-unknown-unknown. Node 24.22.3, Playwright
`1.60.0-alpha-1777669338000`, Chromium 142.0.7444.59.
[leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_xmss)
provided the unmodified signer and verification control under the
[MIT license](../../../../cdk-rsx/crates/crypto/lean-xmss/LICENSE-leanVM).

| Git tree | Identity |
| --- | --- |
| Private fixture | `3b3a67933d5b420bcedb0cf59b0943726e929e31` |
| SDK lean-xmss | `576e48eea5d7fcd5a6c93f5dbee85ede8155efb8` |
| SDK hash | `af5e53ab22729e54283dda636956a4b6dd99e1e8` |
| SDK BLAKE3 | `8462d7b7347a587388064c40401053b13295ecb7` |
| Upstream lean_xmss | `144fb969bb2091111aec3d1315375df2d4029034` |
| Upstream keccak256 | `5cb777769aae4512045971c5e33461488c42a281` |

| Input or artifact | SHA-256 |
| --- | --- |
| SDK manifest | `c7f320e8989c449ba7d31ebf7863121204a9b8f2bc852f41ed867b24e01666b8` |
| Fixture manifest | `2103dcda2c392f966e2f44e7b8f30404d617110413dd526486278d8dc544125f` |
| Private lock | `9cba895b4752d18527986ebd79797976d81a05b2c37e1b26f374bdf4833960af` |
| Native tests | `4fd85b91edb6c9626dc2f89876c92634f3b213b09b1d77fb512802bcd95fba11` |
| Native release, 675,128 bytes | `af353c16242c660dfd87e552f89932c556120e3faadc9a099e41e2b23ae1e566` |
| Browser Wasm, 207,280 bytes | `345d9999ed51fb5f568d67bfd45ad741f512adc46667e9fadb8b590ed7253140` |
| Browser harness | `d9bffb4976031bef5ea55aee3f58ba8e6d3c2b86f49ed1ef5fc5d287d89d60f0` |
| Chromium executable | `a2b1971fc41ea81cdf7e3913cc8c526ec5819d431c2657f26c87651bb8001165` |
| Matched 64-leaf log | `a65a6101030f8b6fb79f815bebfb50252ffb441b428f015aa3bccdb6994d266d` |
| Matched 2,048-leaf log | `21b5a38e985fb0b614dca089fc794cfd78967ce37dd93407bc6a7582f1f5cfa0` |
| Matched 64-leaf cache | `e95e5a4f21905473dd892b6f7704b3fcae97747f629462b49516d42b8576bf66` |
| Matched 2,048-leaf cache | `ff1f02395e9236e72c7ff03d9d2ab0a5ada9f809194212d18c8626656e1cf2f8` |
| Matched 65,536-leaf cache | `daeb63e9f6bcee4617f47bbb6d7b2947567dba1adf5ebc0b7593b01a5de6cf15` |
| Matched synthetic cache | `3af7e2c93f17616cefe4d61bd127a4a8b9e4084ee7e39c4af32560701a378b2a` |

No independent cryptographic, compiled side-channel or key-erasure review
ran. The public test seed wrapper wipes its input on normal drop. Upstream
copies secrets internally and uses a variable-time search. No mobile
device, full-profile rollback defense, external authority, deployment,
canister or prover qualification is implied. Prefer independent device
keys for offline clients.
