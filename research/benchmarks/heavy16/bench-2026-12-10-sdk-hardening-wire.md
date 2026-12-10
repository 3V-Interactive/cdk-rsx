# SDK hardening and IC Wire 0.37 measurements

The standalone hardening keeps IC Wire 0.34 and the released package versions.
The migration is measured separately against that hardening so its protocol
changes are not attributed to the runtime fixes. All runs use the canonical
builder and the fixed Nyxus Heavy16 population. The qualified PocketIC binary
reports 16.1.0 and has SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The compiler is the pinned `nightly-2026-10-15`. No storage-engine control is
used as a substitute for Nyxus.

## Installed runtime source review

The consulted upstream PocketIC 16.1.0 IC source was
`e9e42a6dd74acb9049017863e944cd5799be5b2b`. This identifies reviewed source, not
a provenance claim for the qualified executable above. Current replica source
at `46e650dd1c335cd409fa39b41d3f447c9ca4ce69` corroborated the cleanup sequence.
[16.1.0 response rollback and cleanup](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/execution_environment/src/execution/response.rs#L1282-L1299) · [Cleanup invocation](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/execution_environment/src/execution/response.rs#L1381-L1396) · [Later replica source](https://github.com/dfinity/ic/blob/46e650dd1c335cd409fa39b41d3f447c9ca4ce69/rs/execution_environment/src/execution/response.rs#L1450-L1466)

Native unwind guards do not run on canonical panic-abort Wasm traps. On a
failed reply callback the IC restores pre-callback state before its separate
cleanup invocation. Takt's taken finish/ticket is therefore restored before
cleanup releases its permit. Reactor's normal priority, selection and budget
points are unchanged. The new guard restores a selected driver's dirty mark
when its step fails. Timer equality now uses the same time and counter key as
its existing ordering. Fixed stack buffers avoid allocation while formatting a
trap diagnostic. This does not claim that every OOM reaches a panic hook.
[IC trap dispatch](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/embedders/src/wasmtime_embedder/system_api.rs#L4102-L4116)

The platform source changes affect Nyxus and Hylix fingerprints, and the Wire
manifest pin affects the Wire policy even in the standalone patch. Fresh installs
and performance do not establish KEEP. The
[populated Quickstart rehearsal](../../experiments/2026-12-10-sdk-wire-037-keep/README.md)
records raw rejection and provisional acceptance on exact images. No alias was
approved and no live canister was changed.

At `7424dae2dd82bf09d70579250b90e91164cb8dac`, 146 focused harness checks
passed, including verification-source admission, timer recovery and Reactor
wake recovery. The installed callback-safety and timer-cancellation probes
also passed. They exercised actual IC rejects and callback traps, exact saved
retries, once-only release in fresh frames, and atomic rejection of KEEP with
live work. Proof source pins were restored without reassigning them to new
source or claiming a new solver run.

## Local performance measurements

The hardening image passed the Heavy16 exact-work audit with 18,000 root
workflows, 594,000 steps, 2,418 physical calls and zero traps. On that run,
complete replicated instructions were 95,998,321,408, p95 workflow latency
was 11,400 simulated ms, and grown Wasm and stable capacity were 504,365,056
and zero bytes respectively. Its prepared Wasm SHA-256 was
`d3e431398d23aa7b1e34d1bcdbaf88174e31aec4b19230c3b22ee984ab8a848b`, and its
canonical source-closure digest was
`18b6c022ee654dd35a8c313460c443259386c8bc7cf923054514623f9c68d32f`.
The paired Heavy16 controls were still running when this entry was written.
This audit result alone makes no before-and-after performance claim.

Collections, compression and crypto compared the exact hardening
`7424dae2dd82bf09d70579250b90e91164cb8dac` and migration
`8229b8c6cc218913c4c3638d6735a8082c5d429c` SDK checkouts. The respective
SDK trees were `8fbbcf47ad978a9b59a9e2c535fe7c3e07203125` and
`8c392d22cb4e2b98ec5da4a5544d062c27c706ef`. Exact guest sources differed only
at the reviewed Wire limit and native codec test inputs. Both sides used the
same measurement harness and matched every logical row. None exceeded the
configured instruction, memory or latency warning thresholds. Crypto used the
same Clang 21.1.8 compiler and resource headers on both sides.

| Screen | Matched rows | Replicated instruction deltas |
| --- | ---: | ---: |
| Collections | 59 | -0.0012% to -0.0004% |
| Compression | 44 | -0.0011% to -0.0000% |
| Crypto | 8 | -0.0005% to -0.0000% |

| Screen | Build | Wasm SHA-256 | Source-closure SHA-256 |
| --- | --- | --- | --- |
| Collections | Hardening | `897c88c9ce7d15bd95b04bc638c30d3a6ac016add606bd2fd2bdef83cc1a47b2` | `8e22654f39dc62e792b2737bc24f3986730d249ca3db025bb369bb27a0298fbc` |
| Collections | Migration | `2e153789ce1fef8c09ddd3cf44b09f280b600bdcd325399f5e4830a6b3e6d18f` | `76af0ee6139492e1f803bed01a1a73cb52a488af91a67c571b74f57802458920` |
| Compression | Hardening | `c6acb8f93cf9ee509091fc377e6906f246e762b3737839240b9ffe311fef8713` | `418c84c748bf13b94a8c74d0933780a0e0a81b11df27ba35333b6c1ac9904127` |
| Compression | Migration | `a2a877e0caf84a6be2974bd01aa95dd86a914b777ab33fc87ede681e8254e519` | `16b466a2f1ef68c1998f46b5b6878ceb2a286da1663eb9694d6eefd837cde02b` |
| Crypto | Hardening | `820c69be56745a785d70fab8ebdc72fb2b4952acc36510ef0bd11a92cd98cac8` | `ab31e8557d0af5eb89c810234d4fc560621483881082ab2082d2890f0d9033f5` |
| Crypto | Migration | `b067c971a3d839b6a3eb82aa0191cf2668c4ab23c51c33c3444072cf885fffea` | `39bf4f966dfc7450a8afde95d44667ac1b2ab618a0d8dc80c9ca414a504fdbb1` |

Run the same bounded comparisons through the
[PR benchmark adapter](../../../docs/ci-benchmarks.md) with the exact base
revision and qualified executable. These local runs predate the final migration
commit that adds the golden-vector test, documents dense reply limits and
refreshes the Minima fixture. The report does not reassign the measured source
or artifact identities to that later commit.
