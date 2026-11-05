# Stable adapter authority and interference

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. This work
extends the [stable capacity checkpoint](stable.md) with actual adapter traces.

## Actual authority boundary

`StableMemory::acquire` is an unsafe constructor whose caller must hold exclusive
authority over the entire stable domain for the handle's whole lifetime. Its
only runtime observation is `stable64_size`; the resulting private capacity is
a cached length. There is no generation, lease token, global ownership check or
drop-based runtime unlock. A second unsafe acquisition is not rejected.

`LeaseChanged` detects an unexpected previous count returned by a successful
growth. It is a diagnostic after that physical effect, not proof that the caller
owns the domain. A request fitting the cached length does not call size or grow;
arithmetic overflow rejects before either import; a failed physical grow maps
to Capacity before any count mismatch can be reported. Keeping a stale cache
after Corrupt can repeat the physical growth on every otherwise fitting retry.

The two-handle traces deliberately violate the constructor's exclusive-authority
requirement. They check the diagnostic boundary; they are not admitted safe
application executions, a new production capability API or a discovered SDK
defect. No Hylix/Minima domain exclusivity claim follows from them.

## Checked targets

The [runner](../../tools/stable_leases.py) stages all production
`stable_capacity.rs` bytes and the complete actual `StableMemory` declaration,
acquisition and `Memory` implementation without rewriting their bodies.
Only the signature-only Memory shell, abort endpoint and scalar stable64
primitives are proof infrastructure. Read/write methods remain present but are
not exercised by these count traces.

| Trace | Scope and guarantee |
| --- | --- |
| Sole owner failure then retry | Every admitted initial page count and every requested u64 byte length; resource failure preserves cache/physical count and a later successful retry uses the same exact delta. No-op and overflow retries perform no growth. |
| Two-handle interference | Every positive representable interference count, every requested u64 byte length and either physical failure choice; checks exact cache, observation/import counts, delta, error ordering and physical aftermath. |
| Repeated stale retry | Every admitted initial count, interference and positive requested delta whose two growths fit; each rejected retry performs its own physical growth while both caches stay stale. |
| Orderly reacquisition | Every admitted initial count and two growth deltas; after the old handle ends, actual acquisition observes the current count and the next sole-owner growth preserves cache/physical agreement. |

These are finite traces with full scalar input domains subject to explicit
range premises. They are not arbitrary-history induction. Required covers
include empty/no-op, arithmetic overflow, maximum represented capacity,
successful retries, both failure branches and actual mismatch effects.

Two exact controls falsely claim that a successful stale no-op refreshes the
cached count, or that a repeated rejected retry reuses its earlier physical
growth. Each must fail only its named assertion; all other assertions and its
reachable diagnostic witness remain mandatory.

## Assumptions and qualification

The explicit scalar System API model gives successful grow the previous page
count and extends by its nonnegative delta; a resource failure leaves it
unchanged. The maximum modeled count is the largest capacity representable in
u64 bytes, not an assertion about an actual canister's resource limit. Byte
contents, VM execution, IC rollback, Wasm ABI, arbitrary live aliases and caller
construction of physical exclusivity remain outside this theorem. Valid
sole-owner/reacquisition traces assume the caller obeys the stated unsafe
contract; merely dropping a handle does not prove another actor cannot access
stable memory.

The runner requires clean exact factory/SDK identities, complete source-derived
assertion/cover inventories, source/staging hashes, authenticated installed Kani
inputs and clean diagnostic logs. All are rechecked before report consumption.
The common validator refuses missing/unreachable semantic helpers, missing
traces, unrelated failures or matching summaries with omitted obligations.

```sh
python3 verification/tools/stable_leases.py
python3 -m unittest discover -s verification/tools -p test_stable_leases.py
```

Fresh actual qualification at factory
`c6b89d406730bfe3ec308e20dabea1a7a80a54ef` passes all four positive harnesses
and all eleven mandatory covers. Both negative suites each retain their one
reachable diagnostic witness and fail only their designated false assertion.
The positive suite took 8.609 verifier seconds; the two negatives took 0.296 and
0.507 seconds. These are solver runtimes, not canister instruction measurements.

All fifty focused/shared admission regressions pass, including the six new
lease runner tests. Documentation links, research indexes and the full baseline
diff whitespace check pass. The actual source identity above remains distinct
from this later qualification-note commit; all proof, runner, manifest and SDK
inputs are unchanged by the note.

Production builds include none of the proof source. No runtime metadata,
checks, instruction or Wasm-size change is introduced. Generated run output
remains ignored until its findings are preserved.
