# Collection-borrow authority experiment

Base: b20da38610a9717f021a39816e6dca63bc93c960. Worktree: playground/minima-next-20261022/worktrees/engine. Source/native experiment only; actual IC acceptance belongs to matched all-26-family measurements by the root operator. Prior evidence is unchanged.

## Ranked candidates

1. Split opaque collection-origin byte capabilities from raw BlockRef. A private whole-Collection borrow proves that its unique owner has not retired and that admitted pages cannot be released. Keep the scalar-pair 16-byte ABI, pass the admitted block base by value, retain exact provider Root and block bounds. Raw Block can outlive Collection and keeps full Root/domain/live-owner/full-generation validation. Collection::validate needs exact Root identity only. This removes the owner Vec/RefCell lookup on every collection payload operation and on no-fetch validation; physical IO/work is unchanged.
2. Change descriptor placement or inline capacity. Deferred: inline16 already eliminates small-directory backing, and persistent placement changes could add charged pages. Keep representation and ownership closure unchanged in this experiment.
3. Encode a path flag into BlockRef or use one tagged union. Rejected: a third word risks repeating the 24-byte Rust ABI regression, and pointer tagging would add unsafe invariants for no required capability.

## Proof obligations

Only Collection::new calls private Root::owner, yielding a unique generation. Root::retire_owner has no production caller except Collection::drop; retire consumes self. Collection cannot be cloned or decoded, and private page admission verifies exact root/owner before disarming the actual Block. An opaque capability containing &Collection excludes move, Drop, retire and mutable truncation for its lifetime. Only private directory lookups construct its absolute offset. Claim checks the complete physical extent before admission, so block_base+local_at cannot overflow after block_range. Rc identity proves the same Root and therefore domain. Physical generations still guard release; standalone raw Block borrows do not prove Collection liveness and retain all existing checks. External CollectionId validate/allocate remains guarded. Backend mutation errors still abort; there is no local journal.

## Planned validation

Compile the complete owner catalog and preserve its native layout; assert 16-byte capability/unchanged Collection and Block layouts. Prove collection read/write/validate do not borrow authority metadata using an intentionally held private metadata borrow, while raw Block still consults it. Test foreign-root and full-range rejection before IO, inline/overflow block access and Drop/reuse, stale raw owner plus generation reuse, wrapper counts and faults. Existing unit/integration/property/fault/doctest suites must pass under one leased native batch. No Wasm build or IC call by this agent.

## Results

Frozen implementation: 430ece6988d580566ddab2d4efcf749249c45883. All four collection access paths use the new opaque capability; raw methods stay separate. No retained declaration or allocator geometry changed. All instrumentation/fault wrapper operational bodies match their raw path after the method-name substitution, including the paper io-counts path.

One native lease batch passed: 322 engine/collection/unit/integration/doctests, one existing ignore; core fixture 1; paper fixtures 5; paper io-counts native compilation. Full locked offline dependency metadata, scoped formatting and diff checks passed. New tests prove zero owner-table borrowing for collection IO, retained raw/external validation, rejection before IO and exact four narrow provider calls for one cross-block read/write pair. The complete owner-memory const Catalog is tested. No new unsafe code, manifest/lock change or shared SDK/Store/allocator change.

No IC performance conclusion. Root must compare complete instructions, first/repeated calls and charged heap regions for all 26 families, including actual normal/reject/IO install/KEEP/rollback. Payload traffic is preserved by existing count/fault tests; removing a metadata lookup may save instructions or a charged region depending on placement. No isolated native timing is presented as IC evidence.
