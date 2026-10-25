# Header-cache work and the application benchmark dependency

The Candid header caches exist in commit `ee0667f9` ("Reduce Candid codec
duplication and cache immutable headers"), merged into the repository by
`976a31e3` ("Merge Candid codec optimization research"). That merge preserved an
isolated research workspace; it did not adopt its dependencies into the SDK.

The cache implementation is under
`research/experiments/2026-10-17-candid-wasm-size/vendor/candid/`:

- [`src/ser.rs:16`](../2026-10-17-candid-wasm-size/vendor/candid/src/ser.rs#L16)
  holds finished encoded headers keyed by compiled argument-tuple identity;
  `with_header_cache` uses them on the typed encoding path.
- [`src/de.rs:349`](../2026-10-17-candid-wasm-size/vendor/candid/src/de.rs#L349)
  retains the last validated wire header and its immutable parsed types, bounded
  by header length/type count, for matching subsequent messages.

The research [workspace manifest](../2026-10-17-candid-wasm-size/Cargo.toml#L11)
explicitly labels its `candid` / `candid_derive` path patches research-only and
states that the SDK continues to use registry Candid. Its
[README](../2026-10-17-candid-wasm-size/README.md#L3) makes the same distinction.
This note locates that work; it does not reevaluate its quality or qualification.

By contrast, [the SDK dependency](../../../ver1/crates/cdk-rsx/Cargo.toml#L12)
selects registry Candid `=0.10.38`. Both `ver1/Cargo.lock` and
`bench/app-scenarios/Cargo.lock` record registry checksum
`88bc8f82a82e71cc997491ce7a019e503d404e6c41c45a364118173facf0fa50`.
The application workspace has no corresponding path patch.

A read-only check of both `ver1/.cargo-home` and `/home/devbox/.cargo` found the
cached `candid-0.10.38.crate` archives have exactly that checksum. Their extracted
`src/de.rs`, `src/ser.rs`, `src/utils.rs`, `src/types/internal.rs` and `Cargo.toml`
match the archive bytes exactly. Those files do not contain the research header
caches; the benchmark is not silently using a modified registry extraction.

Consequently, the archived wasm32 application comparison and its Candid phase
measurements, and the current wasm64 allocator comparison, all use the registry
codec without these header caches. This applies equally to retained, stable and
ordinary-heap RSX controls (and the upstream control). Their measured differences
cannot be attributed to one RSX backend receiving the cache while another does
not. Measuring the existing cache work with these applications would require a
separate, explicitly selected dependency build; it was not part of these runs.
