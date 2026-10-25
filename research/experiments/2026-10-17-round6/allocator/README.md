# Explicit private-slot release batches

Isolated candidate against `0ad1dd5d2ebc913f440fab974686982b75f28477`, full
benchmark `045958`. Canonical production files are unchanged by this author.
`source.patch` and `source-manifest.json` reconstruct five changed files from
that commit; no expanded source tree or compatibility implementation is kept.
Actual IC performance is pending the measurement owner’s screen.

## Mechanism

Private-slot release currently publishes the adjacent slot/byte counters and
resource revision after every slot. `StoreWrite::free_private_slots` accepts an
explicit caller-bounded slice, admits the active resource once, executes each
slot’s existing admission and release, then subtracts aggregate counters and
publishes the revision. The existing single-slot method uses the same path for
one address. Migration, Birth and locality adapters forward the batch directly.

HashMap/HashSet bounded clear uses one 64-address stack buffer, shared across its
bounded directory traversal. Each entry’s reference ledger is released before
its address is queued. Structural nodes queue after their descendants drain.
Every full buffer and the final partial buffer flush explicitly; no destructor
publishes work. The clear entry budget remains independent of this buffer size.
Ordinary large entries and the ordinary root keep their checked free path.

No slot sorting, mutable slab cache, allocator layout change, scope-wide deferred
publication, journal or persistent cleanup debt is introduced. Other private-pool
consumers continue using the shared single-slot path and serve as controls.

## Proof boundaries

The batch owns exclusive mutable Store access and calls no application callback.
Active resource admission precedes every nonempty batch. Each slot still checks
placement, current independent slab live-start authority, backing owner/kind,
slot geometry and current bitmap, plus exact cached-or-admitted pool control
identity. Duplicate, wrong-owner and stale slots remain rejected. Every accepted
slot changes its bitmap immediately, so later members see its released state.

Available-list changes, warm-empty selection, excess empty backing reclamation,
reserved-byte counters and ordinary backing metadata remain immediate. An excess
slab is reclaimed only after its current bitmap has zero live slots; its existing
backing cleanup subtracts zero from the pending global slot/byte counters. The
batch subtracts exactly its successful slot count and summed stride once at the
end, with checked arithmetic. No observer can read intermediate totals. A later
error traps through `mutation`, and the IC restores all earlier changes.

The batch finishes revision publication before returning. Backing reclamation,
ancestor writes and final collection metadata may also publish revisions; this
is fewer redundant publications, not one revision per entire clear. Empty
batches make no Store changes. The existing Birth adapter still enforces its
birth restriction before forwarding, including empty input.

While Hash buffers addresses, each remains allocated until flush. Hash does not
invoke user codecs/callbacks or allocate private slots in the clear path. Reference
occurrences release individually before queueing. The traversal uses saved next
links and owned decoded directory nodes; ancestors remove obsolete links before
return. Delayed private reclamation cannot free a still-queued slot’s backing,
since its occupied bitmap bit keeps that slab nonempty.

## Measurements and qualification

For a nonempty batch of `n` slots, the source removes `n - 1` paired 16-byte counter
reads, `n - 1` paired counter writes and `n - 1` 8-byte revision writes, plus repeated
cached descriptor admission. Slab/backing transitions remain; they still perform
their own bookkeeping. These are software backing requests, not IC syscalls or
metered page charges. Shared counter and revision locations are generally already
warm/dirty after the first slot, so the hypothesis is reduced repeated CPU/copy
work, not an eliminated first-dirty charge for every slot.

Reuse the exact existing native Hash diagnostic from
`research/experiments/2026-10-17-round5/hash-clear/diagnostic/hash_clear_diagnostic.rs`
on both baseline and candidate. Its 4,096-entry population with clear budgets
1, 32 and 1,024 verifies exact remaining cursor suffixes and counts whole Store
scope backing traffic. Current baseline budget 1,024 uses 7,294 reads and 4,944
writes in retained placement; this is whole-clear traffic, not allocator-only
attribution. The measurement owner recorded matching baseline evidence under
`research/artifacts/2026-10-17-round6/baseline-diagnostics/`.

Focused tests must cover both placements, mixed slot classes, partial and excess
empty slabs, exact statistics, reopen/reuse/zeroing, zero-budget revision behavior,
duplicate/wrong-owner/stale errors after earlier mutations with rollback, and
Hash references plus large ordinary entries crossing the 64-address boundary.
Run existing private-pool, storage, Hash clear/model, ownership and conversion
suites, plus the locality adapter check. The ordinary screen should retain full
operation catalogs at 100, 10,000 and 100,000 for private-pool families, with
Map/NodeStore ordinary-allocation controls. Cold single removal and small clear
are important regression controls for the single-entry batch path. Accept only
on actual wasm64/PocketIC evidence and final lifecycle qualification.
