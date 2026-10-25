# Installing a compressed archive module

IC `install_code.wasm_module` accepts a gzip stream directly. This is a replica
feature, not a dfx-side decompression convention. It lets an application embed a
compressed canonical archive Wasm in immutable data while keeping the SDK's
existing static-data boundary. The archive decompresses in the replica, not in
the calling application's runtime heap.

Primary evidence in local IC revision
`60344996b38c27481445fb45b8f4372cb2673768`:

- `rs/types/wasm_types/src/lib.rs::CanisterModule` documents raw Wasm and gzip
  encodings and hashes the supplied module bytes.
- `rs/embedders/src/wasm_utils/decoding.rs::decode_wasm` identifies gzip magic,
  checks the footer's expected decoded length against the configured maximum,
  decompresses with a bounded reader, verifies the actual decoded length, and
  returns the complete decoded Wasm for ordinary validation/instrumentation.
- `rs/config/src/embedders.rs::WASM_MAX_SIZE` is 100 MiB for decoded Wasm.
- `rs/execution_environment/src/canister_manager/tests.rs::canister_status_module_hash`
  installs and reinstalls both raw and compressed modules, then asserts that
  `module_hash` equals the SHA-256 of the bytes actually supplied.

The measured PocketIC 16 server also accepts this in practice: both the fresh
Motoko controls and Rust chat use the original PicJS harness's
`gzipSync(finalWasm)` before `installCode`, and execute successfully. Exact server
and raw artifact hashes are retained in their qualification reports.

Compress the entire **final canonical transformed module**, including its Candid
and memory-contract custom sections. Use one deterministic gzip member with a
fixed timestamp. Do not append sections after compression, use concatenated
members, or depend on trailing-byte behavior. A decompression equality check
can verify the build-time packaging without changing any execution semantics.

Record raw and compressed hashes separately. The IC management module hash is
the compressed supplied-byte hash when installing gzip; a health check expecting
the raw executable hash would incorrectly reject a valid install. Compression
does not enlarge request, decoded-Wasm, static-data or runtime memory limits.
