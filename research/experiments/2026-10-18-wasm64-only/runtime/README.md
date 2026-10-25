# Runtime cleanup

Removed the platform's `WasmTarget`/`TARGET` selection, wasm32 intrinsics,
width-dependent transformer instructions/import signatures, and positive
memory32 profile tests. The fixed canister profile uses memory64, a 6 GiB
address limit, and the existing 64-bit bootstrap anchor words. Platform and
system-ABI crates explicitly reject other Wasm architectures; native host
test/tool paths remain. Canister/native `target_family` gates still serve that
required distinction.

The transformer rejects memory32 input. Its public commands and manifest shape
are unchanged. Generic artifact inspection still reads external artifacts,
including upstream wasm32 benchmark controls; that does not provide an RSX
memory32 build/startup path.

Preserved the bounded retained-region APIs, sparse growth/tail clearing,
stable64 offsets, compressed collection links, physical format checks and
guard-before-reset ordering. No collection or Store format changed.

Validation: `cargo test -p cdk-rsx-platform -p cdk-rsx-wasm -p cdk-rsx-sys`
with the pinned environment passed all 23 tests. This includes exact byte
equality against the qualified wasm64 output fixture, memory32 rejection,
startup instruction ordering, fixed-width IC ABI signatures, allocator reuse,
and stable-capacity tests. Log: `runtime-tests.log.gz`. `git diff --check` passed.
Fresh standalone and PocketIC lifecycle builds are owned by the tooling and
integration agents; those gates remain separate from this native receipt.
