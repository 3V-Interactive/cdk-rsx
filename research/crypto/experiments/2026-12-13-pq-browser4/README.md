# ML-DSA-44 in desktop Chromium workers and a separate X-Wing protocol review

13 December 2026 · Headless Chromium 142.0.7444.59 · Linux x86-64

**Worker startup dominated the first signature.** In the longer run,
median startup took 13.765 ms scalar and 14.290 ms SIMD. After import the
first signature took 2.170 and 2.670 ms inside the worker. Repeated signing
medians differed by 0.010 ms. The SIMD build reduced median SDK verification
by 0.035 ms (30%), but raised p99 by 0.400 ms. Keep both
builds as controls. These results establish neither a universal SIMD win
nor production readiness.

## Measurements

The [runner](../../../../benches/crypto/pq/browser/README.md) used 100 matched
pairs per run. Each pair used two new dedicated workers, one at a time,
alternating which build ran first. Each worker signed once after import and
then 10 or 100 more times. The runs used fresh Chromium profiles. They are
separate workloads on a shared desktop host. No mobile device or mobile
emulation was used.

Times are **p50 / p95 / p99 in milliseconds** by nearest rank. Each startup,
key and first-use cell has 100 samples. Repeated signing has 1,000 or 10,000
samples per build. Verification and transfer include first use, giving
1,100 or 10,100 each. A p99 over 100 observations is sensitive to individual
delays. Percentiles of components need not sum to those of a complete call.

| Operation | 10 repeats, scalar | 10 repeats, SIMD | 100 repeats, scalar | 100 repeats, SIMD |
| --- | ---: | ---: | ---: | ---: |
| Worker ready | 15.520 / 17.785 / 18.760 | 15.860 / 18.265 / 19.065 | 13.765 / 14.995 / 15.470 | 14.290 / 15.480 / 15.970 |
| Module load | 8.815 / 11.235 / 11.990 | 9.335 / 11.830 / 12.065 | 7.585 / 8.410 / 8.820 | 8.010 / 8.915 / 9.305 |
| Loopback fetch | 6.380 / 8.340 / 8.835 | 6.605 / 8.420 / 8.900 | 5.565 / 6.370 / 6.575 | 5.795 / 6.585 / 6.920 |
| Compile and instantiate | 2.295 / 4.510 / 5.020 | 2.525 / 4.925 / 5.275 | 2.030 / 2.170 / 2.245 | 2.205 / 2.415 / 2.470 |
| Key generation | 2.055 / 4.520 / 4.900 | 2.555 / 5.445 / 6.465 | 2.090 / 2.230 / 2.290 | 2.545 / 2.740 / 2.805 |
| Checked seed import | 0.665 / 1.415 / 2.755 | 0.700 / 1.155 / 3.105 | 0.660 / 0.810 / 0.850 | 0.695 / 0.825 / 0.850 |
| First sign | 2.460 / 5.580 / 5.845 | 2.605 / 6.420 / 6.755 | 2.170 / 3.165 / 3.795 | 2.670 / 3.955 / 4.640 |
| Repeated sign | 0.645 / 2.130 / 3.100 | 0.535 / 1.810 / 2.610 | 0.430 / 1.425 / 2.210 | 0.420 / 1.315 / 1.990 |
| First sign round trip | 2.700 / 5.870 / 6.250 | 2.860 / 6.745 / 7.215 | 2.325 / 3.375 / 4.010 | 2.860 / 4.135 / 4.840 |
| Repeated sign round trip | 0.790 / 2.355 / 3.310 | 0.670 / 1.930 / 2.830 | 0.495 / 1.550 / 2.430 | 0.490 / 1.450 / 2.230 |
| SDK streaming verify | 0.210 / 0.845 / 1.205 | 0.125 / 0.915 / 1.260 | 0.115 / 0.215 / 0.455 | 0.080 / 0.160 / 0.855 |
| RustCrypto verify | 0.495 / 1.265 / 1.770 | 0.370 / 1.635 / 2.370 | 0.275 / 0.515 / 1.055 | 0.230 / 0.440 / 1.390 |
| Transfer control | 0.080 / 0.230 / 0.860 | 0.075 / 0.125 / 0.415 | 0.050 / 0.095 / 0.385 | 0.065 / 0.090 / 0.275 |

Worker readiness includes script startup, Wasm load and the reply.
Module load spans a no-store loopback fetch through instantiation.
Compilation may be lazy and engine caches can persist across workers.
Key generation includes dropping the generated signing key. Checked import
regenerates it and compares the public half. The page supplies the same
fresh 32-byte test seed to each worker in a pair and checks identical
1,312-byte public keys. Seed generation and transport are outside the two
key timers.

The [worker](../../../../benches/crypto/pq/browser/worker.js) obtains 32 fresh
bytes from `crypto.getRandomValues` for every signature and wipes that buffer
inside the signing timer. Randomness differs across arms, so rejection
counts can vary. The [SIMD option](../../../../cdk-rsx/crates/crypto/mldsa/README.md#optional-simd128-transforms)
selects public verification code. Both builds sign with `fips204` 0.5.0.
The target feature also changes whole-module code generation. Differences
in signing times cannot be assigned to a dedicated SIMD signing algorithm.

Each sign round trip transfers a 256-byte changing message plus eight
context bytes and returns a 2,420-byte signature. It includes staging,
output copying and scheduling. The transfer control echoes the input in a
same-sized reply without crypto. No control is subtracted. These lengths
exclude structured-clone metadata. The page sends back all 3,996 bytes
of message, context, signature and key in a separate verification request.
Each verifier decodes its own inputs inside its timer. The SDK goes first.
All **22,400 timed signatures** passed both it and RustCrypto `ml-dsa` 0.1.3.

Across both runs every worker started and ended with exactly **1,900,544
bytes** of Wasm linear memory (29 pages), with zero maximum growth. This
bounds capacity for these calls only. Live stack usage, resident memory,
JS heaps, JIT code and process reclamation were unmeasured. The page's
[long-task observer](https://www.w3.org/TR/longtasks-1/)
recorded zero entries at the 50 ms threshold during timed trials. The
separate synchronous smoke checks, reload and result serialization lie
outside that window. Shorter stalls and an interactive UI were untested.

## Failure and teardown checks

Both arms passed the original known-answer suite and the following checks
before comparison. Additional negative runs rejected exchanged build
labels and a truncated module.

- Replacing a valid signing key with mismatched public bytes, a 31/33-byte
  seed or a 1,311/1,313-byte public key left no usable old key. Correct
  reimport worked. Both verifiers rejected a changed key, message, context,
  first or last signature byte, short signature and a 256-byte context.
  The bridge rejected lengths exceeding its fixed buffers, including a
  2,421-byte signature length. The valid bytes worked again.
- Injected entropy providers filled half the seed or signing randomness,
  then threw. The caller erased partial bytes, returned no stale signature
  and used no deterministic fallback. Fresh signing recovered. Two hedged
  signatures on the same input differed. This tests error handling and
  supplies no entropy-quality guarantee.
- Cancellation discarded an already computed result before release. A
  following release returned nothing. A replacement key signed and released
  a verifiable result. A real page reload with results pending left new
  workers unable to release old results or sign until initialized. Synchronous
  Wasm was never interrupted mid-signature.
- On orderly close the [fixture](../../../../benches/crypto/pq/browser/src/worker.rs)
  dropped the signing key, checked erased buffers and refused further signing.
  JS then overwrote and checked every byte of linear memory before terminating
  the worker. Reload, a trap or abrupt termination cannot promise the same
  wipe. Copies outside linear memory were unobserved.

**Independent review requested before any production signing recommendation.**
Review both exact Wasm images and the browser's compiled secret arithmetic,
rejection behavior, timing, spills, key copies and erasure on normal and
interrupted exits. This benchmark uses disposable keys visible to its page.
It establishes no private key storage or origin-isolation policy for an app.

## Reproduction and identities

The unified source commit was `d81f03e70d3a8f6e507b267fa03d1c9e08411578`
on `7359bf3930c85c28691a6cb66c030142d4579356`. The unmodified SDK tree was
`4bc170cacedffdd28b900d7070a8afaa2029e967`, the browser fixture tree
`b780828a58597808d08b33bd5d02ce1482ae3c8f`. The benchmark Cargo lockfile
SHA-256 was `92a79a604c0782fef83ccb0d81b5386a9d44724d6876c3f05aa1a76f1269925c`.
Rustc was `7df81381d027710708209f36b98d11b1c88f8d2e`, nightly-2026-10-15,
LLVM 23.1.3. Chromium executable SHA-256 was
`a2b1971fc41ea81cdf7e3913cc8c526ec5819d431c2657f26c87651bb8001165`.
Python 3.12.16 launched the browser. The AMD Ryzen Threadripper PRO 3975WX
host ran Linux 6.12.119. CPU affinity was 24–26 and 56–58.

| Whole smoke and worker module | Uncompressed bytes | SHA-256 |
| --- | ---: | --- |
| Scalar | 1,502,709 | `7f34fcfb4b33262f777356dc4e1bc05db7ccae315f6eb0b18fd0078ecfebe2d6` |
| SIMD | 1,581,751 | `9321a012ea6f6636900af60ec6a4b437c58b81a441fa6afbf1e156c2585afd25` |

The extra 79,042 bytes include all enabled Wasm code and fixtures. Neither
size estimates a standalone signer download. WABT 1.0.36 accepted the
scalar build with SIMD disabled and required SIMD for the vector build.

| Repeats | SHA-256 of ordered public keys | SHA-256 of ordered 264-byte requests |
| ---: | --- | --- |
| 10 | `7c9305eff653b6a96aa6a5dc49f6d0027bc4a32aadcc2c5cf53edd95d4630581` | `e844b6a22add57309da259f10a43cf4cebe188b45685d17c7e363c9602739f7e` |
| 100 | `d3691f62134e282da51a4ca3e427ab47a35476c99f5eca7c05efbb66e65b8930` | `1f7fe8f364c445a90b6565831e64f9aad5b81b5cef8cf0b73ad65492363b38c8` |

The [page](../../../../benches/crypto/pq/browser/bench.js) numbers requests
from zero per run and uses the context `pq-bench`. Hashes cover contiguous
bytes once per pair. Keys and signing randomness change on rerun.
Use the [build commands](../../../../benches/crypto/pq/browser/README.md)
with a private copy of the populated offline Cargo cache, separate targets
and a fresh temporary directory. The pinned environment scripts and
toolchain file matched those in the checkout hosting the compiler.
Run the following in the same shell after building with three Cargo jobs.

```sh
wasm-validate --disable-simd "$run/scalar/$wasm"
wasm-validate "$run/simd/$wasm"
for repeat in 10 100; do
  taskset -c 24-26,56-58 python3 benches/crypto/pq/browser/run.py \
    "$run/scalar/$wasm" --simd "$run/simd/$wasm" --workers 100 --repeat "$repeat"
done
```

## Separate protocol review for X-Wing

**Evaluate a full TLS 1.3 handshake with mutual certificate authentication.
Keep the client API blocked.** [RFC 9846](https://www.rfc-editor.org/rfc/rfc9846.html)
specifies the reviewed protocol. The [X-Wing TLS mapping](https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-11#section-5.7)
is an individual Internet-Draft. Its [requested group](https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-11#section-7)
25722 fell in the unassigned range 25499–27241 in the
[IANA registry](https://www.iana.org/assignments/tls-parameters/tls-parameters.xhtml#tls-parameters-8)
checked for this report. TLS review alone cannot qualify this draft group.

The browser smoke test checked all three Appendix C answers for the
[existing KEM](../../../../cdk-rsx/crates/crypto/xwing/README.md).
Decapsulation alone establishes neither identity nor key confirmation.
[Draft 11 §5.6](https://datatracker.ietf.org/doc/html/draft-connolly-cfrg-xwing-kem-11#section-5.6)
provides no HPKE authenticated encapsulation. Reject a direct KEM-to-record
API, a custom signature wrapper and reuse of the standardized
[X25519MLKEM768](https://www.rfc-editor.org/rfc/rfc10024.html#section-4)
group identifier. Despite equal share lengths, that group concatenates
64 secret bytes and checks the X25519 result for zero. X-Wing feeds the
original X25519 encodings into its combiner and returns 32 bytes.

### Conditions for a future interoperability test

- Use two independent TLS implementations, pin the same reviewed group
  definition and require fresh client and server shares. Reject the wrong
  group, version, lengths, downgrade and an invalid ML-KEM public
  key. In the draft the client supplies the encapsulation key and the
  server supplies the ciphertext. Keep PSKs, resumption and early data off.
- Require certificate chains and proof of possession from both peers during
  the handshake. Check trust, validity, usage and the expected
  [service identity](https://www.rfc-editor.org/rfc/rfc9525.html#section-6).
  Map the authenticated client credential to an authorized principal and
  role. Require the intended [ALPN](https://www.rfc-editor.org/rfc/rfc7301.html)
  protocol. Reject anonymous clients, swapped identities and cross-service
  or cross-protocol traffic. A certificate for a gateway authenticates that
  gateway. End-to-end canister identity would need separate evidence.
- Check [transcript hashes](https://www.rfc-editor.org/rfc/rfc9846.html#section-4.1)
  at matching boundaries, including retry handling. The two
  [CertificateVerify contexts and Finished MACs](https://www.rfc-editor.org/rfc/rfc9846.html#section-4.5)
  bind roles, negotiation, shares and credentials. Gate each endpoint on
  local Finished sent, peer Finished verified and peer authorization before
  application use. Disable the optional early server flight of application
  data. Reject modified shares, replayed or reflected flights, wrong
  transcripts and missing or failed confirmation, including after implicit
  rejection. Abort without releasing application data or exported keys.
- Require shared test vectors for both roles through the hello bytes,
  key schedule, authentication messages, both Finished values and protected
  records in each direction. Compare independent traces and rejection
  outcomes, including wrong record direction, sequence and authentication
  tag. [RFC 8448 §6](https://www.rfc-editor.org/rfc/rfc8448.html#section-6)
  supplies a classical client-authentication control. Neither those traces
  nor the KEM answers cover the combined handshake.

For one offered share without retry, the two KEM payloads total
1,216 + 1,120 = **2,336 bytes**. The two complete
[`key_share` extensions](https://www.rfc-editor.org/rfc/rfc9846.html#section-4.3.8)
add 18 bytes in all, including both extension headers, both entry headers
and the client vector length.
Account separately for the remaining hellos, credentials, proofs, Finished,
record framing and any retries. For `TLS_AES_128_GCM_SHA256`, one unpadded
application record adds **22 bytes** to its content, including the
[5-byte header and inner type](https://www.rfc-editor.org/rfc/rfc9846.html#section-5.2)
and [16-byte tag](https://www.rfc-editor.org/rfc/rfc5116.html#section-5.1).
These are format calculations. No TLS implementation, browser negotiation
or full handshake vectors were tested. Measure per-endpoint setup CPU and
bytes through confirmation separately from subsequent record seal/open
CPU, bytes, rekeying and failure costs. Browser transport support, trust
policy and independent review of the exact integration remain open.
The hybrid exchange supplies no evidence of post-quantum authentication.
