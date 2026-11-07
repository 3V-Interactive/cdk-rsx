# WorkingSet FIFO victim production — batch 14

Development starts from factory `2528dd704`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This extends the existing
[load component](../../tools/working_set_load.py), replacing its supplied-victim
wrappers. The [batch-13 qualification](working-set-load-batch13.md) retains its
original source identities and phase-only scope; it is not relabeled here.
No SDK implementation changes or new runtime defects are established.

## Source and resource boundary

The complete production `load` body now executes with an exclusive State
argument. Its sole reversible change replaces the initial outer State RefCell
loan with that argument. FIFO iteration, pop/rotation, actual Rc strong-count
selection, map removal, dirty publication, inverse repair, recycling, failed
reads, uncached fallback and successful publication remain original source.
There is no supplied victim, guessed eviction result or rollback-on-Err law.
The existing eviction/refill kernels are rechecked inside the produced-victim
join; no old receipt is imported as a proof of the changed caller.

Actual std Rc, Cell, RefCell, Vec, VecDeque, initialized Scoped buffers, byte
slices and natural Drop execute. The resident map remains the executable
exclusive two-slot instance, and fresh cacheable buffers use the existing
initialized Scoped allocation seam. Two eight-byte residents and one 24-byte
backing image bound the formal callers. Public minimum 512-byte geometry,
actual HashMap/Pool refinement, outer State-loan production, arbitrary histories,
physical-provider and Rust alias permissions remain explicit lower boundaries.
Payload words and initial backing bytes are symbolic; arbitrary in-bounds byte
observations establish the declared payload/backing frames without assuming
final bytes. Actual `view` and View Drop produce and release the view counters.

## Claims and controls

- A pinned FIFO front rotates and the unpinned resident is selected. Both FIFO
  orders are reachable. Failed recycled refill preserves the pin's live slice,
  address, owner count, dirty range/inverse and view while retaining the earlier
  victim publication and exact remaining FIFO/map relation.
- A failed selected load retries through actual admission and then complete
  finish, deriving exact target/neighbor identities, final dirty state, writes
  and backing bytes from the same resources.
- With both residents pinned, the complete bounded scan restores FIFO order and
  refuses cache admission. The read succeeds using an operation-local Scoped
  buffer; it does not reject the operation. Both resident owners, byte slices,
  dirty metadata, view counts and backing remain unchanged.
- A partial uncached-read failure drops its scratch resource. A fresh successful
  retry fully initializes another uncached buffer while both pins stay live;
  no target resident or dirty/backing effect is published.

Three semantic negatives retain exactly their designated false claims: read
Err rolls back an earlier victim write, a pinned FIFO front was evicted, and an
all-pinned result entered the resident cache. Three resealed source controls
alter the pin test, omit FIFO rotation or ignore the refill error; canonical
reconstruction must reject each exact mutation. No proof assumption, stub or
new trusted primitive is introduced. The 90-second harness cap, unwind16 and
`memcmp.0:9` bound retain all safety/unwinding checks.

The separate full-module native companion keeps real HashMap/Pool and supported
512-byte segments. Its new history fills two dirty residents, pins both, reads
uncached, releases one pin, rotates the remaining live FIFO front, publishes the
selected victim, fails a recycled refill, releases that slot, retries using it
and finishes. It checks surviving live bytes and pointers throughout. This
finite execution complements the bounded theorem without generalizing it.

## Reproduction and qualification

```sh
python3 -B verification/tools/working_set_load.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_working_set_load test_working_set_coherence
```

The runner uses authenticated preprovisioned tools and canonical child
environments. Its CLI owns the common Creusot cache lease before invoking the
imported native companion. Receipts capture the complete changed formal/native
input closure, stages, exact obligations, tool/source identities, commands and
actual outcomes. `audit --output PATH --seal-sha256 HASH` independently consumes
the original artifact. Generated outputs remain ignored pending owner review.
Final clean-source qualification is recorded after execution; this design note
alone exports no new proof.
