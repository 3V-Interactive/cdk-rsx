# Hedged ML-DSA-44 bursts in Chromium and replay through three pair verifiers

13 December 2026 · Headless Chromium 142.0.7444.59 · Linux x86-64

**All 9,800 timed browser signatures passed native, scalar Wasm and SIMD
Wasm verification.** The median first reply took 16.405 ms scalar and
17.050 ms SIMD from worker creation. Warm signing medians stayed between
0.370 and 0.415 ms. At ten requests, waiting for the worker dominated
the median round trip. A complete ten-signature burst took 5.365 ms
scalar and 5.270 ms SIMD at the median on this shared desktop host.

## Cold workers and queued requests

The [runner](../../../../benches/crypto/pq/browser/README.md) used 100 matched
trials. Each started a fresh scalar and a fresh SIMD signing worker, alternating
which ran first. Both received the same disposable seed and returned identical
public keys. Each signature used its own 32 bytes from `crypto.getRandomValues`
inside the worker. Both modules call the existing `SigningKey::sign` backed by
fips204 0.5.0. The optional [SIMD kernels](../../../../cdk-rsx/crates/crypto/mldsa/README.md#optional-simd128-transforms)
implement public verification. The target feature also changes whole-module
code generation. Signing differences include random rejection sampling.

Times are **p50 / p95 in milliseconds**, nearest rank. Each cold cell has
100 samples. Ready spans worker creation, script startup, loopback Wasm
fetch, compilation, instantiation and the first reply. Cold through reply
continues through key generation, checked seed import and the first
signature received by the page. A new worker can share Chromium caches.
The timer excludes launching the browser.

| Signing build | Ready | First sign in worker | Cold through reply |
| --- | ---: | ---: | ---: |
| Scalar | 14.850 / 17.635 | 0.465 / 1.275 | 16.405 / 19.920 |
| SIMD | 15.335 / 17.590 | 0.500 / 1.375 | 17.050 / 19.845 |

Each worker then ran three rounds of bursts of 1, 5 and 10, rotating their
order. The [page](../../../../benches/crypto/pq/browser/qualify.js) sent the
entire burst before awaiting replies. A single worker processed the requests
serially. Each request signed a changing 256-byte message with the context
`pq-bench`. Each size has 300 bursts per build. Each row's first four timing
columns count requests and the last column counts bursts.

| Signing build | Burst size | Requests | Sign | Round trip | Queued handoff | Echo | Whole burst |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Scalar | 1 | 300 | 0.385 / 1.225 | 0.485 / 1.350 | 0.080 / 0.110 | 0.070 / 0.100 | 0.485 / 1.350 |
| Scalar | 5 | 1,500 | 0.380 / 1.210 | 1.520 / 3.470 | 1.015 / 2.875 | 0.100 / 0.195 | 2.610 / 4.355 |
| Scalar | 10 | 3,000 | 0.390 / 1.215 | 2.920 / 6.195 | 2.425 / 5.605 | 0.140 / 0.310 | 5.365 / 7.885 |
| SIMD | 1 | 300 | 0.415 / 1.190 | 0.505 / 1.370 | 0.075 / 0.105 | 0.065 / 0.095 | 0.505 / 1.370 |
| SIMD | 5 | 1,500 | 0.370 / 1.215 | 1.530 / 3.660 | 1.020 / 2.970 | 0.095 / 0.190 | 2.560 / 4.565 |
| SIMD | 10 | 3,000 | 0.380 / 1.165 | 2.875 / 6.030 | 2.380 / 5.470 | 0.125 / 0.300 | 5.270 / 7.455 |

Signing includes drawing randomness and erasing the caller's randomness
buffer. Each round trip includes staging and copying the signature out.
Queued handoff is each round trip minus its worker handler duration. It
includes waiting for preceding signatures. Echo is a separate handoff
control using the same request and reply sizes without signing. Burst
time runs from first send through final signature receipt. Verification,
public replay upload and worker teardown ran outside these times.

## Copies and memory

| Burst size | Bytes copied per request | Bytes copied per burst | Peak scalar Wasm bytes | Peak SIMD Wasm bytes |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 2,684 | 2,684 | 1,900,544 | 1,966,080 |
| 5 | 2,684 | 13,420 | 1,900,544 | 1,966,080 |
| 10 | 2,684 | 26,840 | 1,900,544 | 1,966,080 |

Each already framed request copied 256 message and eight context bytes into
Wasm. The [worker](../../../../benches/crypto/pq/browser/worker.js) copied
2,420 signature bytes into the response. Both `postMessage` calls transferred
the buffers and checked detachment. Randomness was filled in place. The
2,684-byte count excludes setup, internal Rust or browser copies and the
separate replay of each 3,996-byte public record. The signing instance's
linear memory cannot shrink. Peak capacity matched the initial 29 pages
scalar and 30 pages SIMD. Capacity after each burst gives a high-water
mark including stack reservation, smoke fixtures and the public-record
buffer. Live stack depth, JS heaps, other workers, JIT code and process
resident memory were unmeasured.

## Randomized signing and failure cases

The [shared verifier](../../../../benches/crypto/pq/browser/src/batch.rs)
checks adjacent inputs with `Workspace::verify_pair_bytes`. It prepares any
odd tail's public key and calls `verify` on the same 28,736-byte workspace.
The scalar Wasm and native paths use the scalar implementation of the pair
API. SIMD Wasm uses paired verification. Each timed burst uses one key.
The additional rotation checks pair distinct keys.

The [native replay](../../../../benches/crypto/pq/browser/examples/verify-browser.rs)
also ran upstream fips204 and RustCrypto ml-dsa 0.1.3 independently on every
row. Scalar and SIMD verifier workers received the same public bytes as
native, regardless of which worker signed. The page checked each ordered
verdict mask. The loopback runner checked every upload digest and the
complete batch, pair, tail and rejection counts. Each verifier processed
2,034 batches with 4,268 pairs and 1,434 tails. Of the 9,970 verdicts,
9,940 were positive and 30 negative. Timed signatures accounted for 200
cold and 9,600 warm rows.

- Each build signed under A, rotated in place to B, closed and restarted.
  The new worker refused to sign without import. Reimporting A reproduced
  the key and produced a distinct hedged signature on the same message.
  A second rotation supplied C. Five rows paired A/B then B/A and left C
  as a tail.
- Separate replays changed the message, context, challenge, hint count or
  public key in the first lane, second lane or tail. Each rejected only
  that row. The original batch passed again. These 17 batches per build
  reuse five signatures each. They add 170 rows including 30 rejections.
- The [earlier worker checks](../2026-12-13-pq-browser4/README.md) also ran.
  Injected providers wrote half the seed or signing randomness and threw.
  The fixture erased partial writes, released no stale output and recovered
  with fresh randomness. It rejected oversized contexts and bad imports.
  Cancellation, reload with pending output and orderly teardown passed.
  This tests caller error handling. Entropy quality and erasure on abrupt
  termination remain unverified.

The fixture uses disposable test keys visible to the page. A different
SDK tree needs a fresh run. Independent review of the optimized verifier
and compiled secret operations remains separate from this measurement.

## Published answers

Both builds separately ran the [fixed smoke suite](../../../../benches/crypto/pq/browser/src/lib.rs)
in their own Chromium profiles. ML-DSA verified ACVP sigGen 6 and 182,
and matched both key encodings for keyGen 1. The sigGen cases lack compact
seeds. The additional signing comparison used the keyGen 1 seed and each
case's inputs against RustCrypto. Those checks contributed no randomized
signatures or timing samples.

## Reproduction

The unified code commit was `16cf8d5ffb30260dace5da90de539d2a3aba5cbd`
on `3bdf9caa6a47a7574bb1a965a0674ec2239ff3d5`. The unmodified SDK tree
was `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a` and the browser fixture
tree was `1da06258ff5051483e19d625bfa9caae4926a619`. Benchmark Cargo.lock
SHA-256 was `d113b97289a484f5015788f3a0a7c1f5b2f63f2dd035425110572941bc47ea27`.
The pinned nightly-2026-10-15 compiler was
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3. Python 3.12.16
launched Chromium on Linux 6.12.119, AMD Ryzen Threadripper PRO 3975WX.
Chromium executable SHA-256 was
`a2b1971fc41ea81cdf7e3913cc8c526ec5819d431c2657f26c87651bb8001165`.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| Native replay | 630,672 | `c59ab68a8abd8c49fbe364f296710073700a3c587141a4870bf49dd09ef8e0f3` |
| Scalar wasm32 | 1,505,034 | `6c221527adcfae182b6b08b60f637f97f69421214fb37a04d66ce321e4ffa78c` |
| SIMD wasm32 | 1,593,007 | `ec2e2bef25163e45401667780ffe9def25dd2e7ae7813bd046bc4ee37576fb67` |
| Framed public replay | 39,846,222 | `4d69e9a8a952a3a2783dfbf703bcc38b4ad6d798f06c1adeb560a0c5f998bae0` |

Use the [qualification script](../../../../benches/crypto/pq/browser/qualify.sh)
from the repository root with the pinned wasm32 target, WABT and a
populated offline Cargo registry. Set `PQ_CARGO_CACHE` to that Cargo home
and `CHROMIUM` to the browser executable if needed.

```sh
taskset --cpu-list 13-16,45-48 bash benches/crypto/pq/browser/qualify.sh --workers 100 --repeat 3
```

The script checked locked metadata and used four Cargo jobs in isolated
release targets. WABT 1.0.36 accepted the scalar build with SIMD disabled
and required SIMD for the vector build. Separate development checks rejected
a SIMD artifact labeled scalar, as well as empty, oversized, truncated and
incorrectly labeled native inputs. The build hashes cover whole test
artifacts and can vary with checkout and cache paths. Randomized inputs
change on every run.
