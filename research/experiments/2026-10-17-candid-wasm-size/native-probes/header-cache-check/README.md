# Typed header cache contract probe

This standalone workspace tests the experimental typed-argument header cache.
It enables Candid's default features and `value`; the default `cache-api` feature
adds assertions against the experiment's cache statistics. Run from the worktree
root after the candidate is active:

```sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/header-cache-check/run.sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/header-cache-check/registry-baseline/run.sh
```

Both scripts source `ver1/tools/env.sh` and use its ordinary native target. They
do not build or generate the endpoint fixture. The registry manifest uses the
same test source with cache assertions disabled, because registry Candid has no
cache API. Both runs still check exact wire bytes, changed values, errors,
reentrant callbacks, and dynamic schemas.

The eight tests cover recursive and borrowed arguments through owned/reference
helpers, custom encoders whose arity changes, failed values/writers/type graphs,
reentrant value and writer callbacks, exact retained header-byte counts, and
dynamic `IDLValue` and manually changing schemas through uncached APIs.

## Experimental cache contract

Built-in `ArgumentEncoder` tuples cache a complete immutable DIDL header by
Candid's lifetime-erasing Rust tuple `TypeId`. Each argument's schema, including
any nested manual `CandidType` implementations, must be compiled and independent
of mutable runtime state. The public encode/write APIs state this requirement.
Ordinary `IDLBuilder::new`, dynamic value arguments, and custom encoders using
the default cache-key hook retain the fresh-schema path.

A miss keeps the original fresh environment, argument order, value serialization
and output order. It publishes only after successful output. A hit serializes
the current values using the retained header and skips schema reconstruction.
No cache borrow crosses user type/value callbacks or output writer calls.

`ser::header_cache_stats()` reports entry count and retained DIDL header bytes.
Those bytes exclude map nodes, keys, reference counts, allocator overhead and
the separate expected-type environment. Hits preserve that environment, so
decoding many distinct compiled schemas can retain additional type graphs.
Memory residency requires separate measurement; header size is not total heap
usage. Keys come from compiled tuple types rather than message-supplied schemas.

The native cache is thread-local. On the IC, successful updates can retain cache
population; ordinary query writes are discarded. A query warmed only by earlier
queries therefore does not acquire the same persistent cache state as one
following an update. These tests do not establish IC instruction costs, query
performance, rollback behavior or total memory usage.

The initial candidate/registry results and source provenance are recorded under
`evidence/initial-cache/`. The candidate receipt identifies the staged Candid
copy used before activation; later changes require rerunning the probe.
