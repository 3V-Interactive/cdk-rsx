# Runtime cleanup handoff

Candidate: `/dev/shm/newstack-takt-ux-20261027/integration/cdk-rsx`.

Removed the identity `codec_allocations` API from the SDK facade and inlined
every current SDK caller in Wire, Wasm arguments, callback response copying and
management Candid encoding/decoding. All nine Wire profiling scopes and their
labels remain in place. SDK serializer buffers continue to use the ordinary
runtime allocator. HRRT's independent, functional codec scope was not changed.

Removed the unused `NyxusAllocator` type, its `GlobalAlloc` implementation and
export. The explicit `Nyxus` allocator, its allocation/resize paths, physical
layouts and backend/provider algorithms remain unchanged. Its crate README now
describes the retained explicit allocator. Updated `docs/runtime-memory.md` and
`docs/initpath.md` allocation wording without adding performance claims or
changing source/evidence identities. No tests referenced the removed APIs.

Source inspection found no remaining `codec_allocations` or `NyxusAllocator`
references under current SDK `ver1`, `docs` or `tools`. `git diff --check` passed.
No Cargo, build, test or cache commands were run; no commit was made.

Recommended root-owned validation: pinned formatter and locked offline workspace
checks; focused `cdk-rsx`, `cdk-rsx-management`, `cdk-rsx-engine-nyxus` and Wire
tests; documentation links; prepared wasm64/wasm32 consumer builds. Existing
Wire scratch/bounds tests, management fixed-Candid identity test and Nyxus
allocator grow/shrink tests exercise the retained behavior. No new mirror tests
were added for deleted wrappers.

The Nyxus source-qualified `ALLOCATOR_POLICY` intentionally hashes `src/lib.rs`
and `src/allocator.rs`, so deleting the unused adapter changes that policy
digest even though physical layouts and algorithms are unchanged. Regenerate
normal candidate artifacts/catalogs; do not reuse earlier artifact qualification
or introduce a compatibility bypass.
