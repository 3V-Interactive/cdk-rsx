# Next ten instruction reductions: source scan

These are candidate removals after the selected combined-ten batch, not measured
savings. Public Wire adoption uses the latest published `ic-wire` and derive,
0.5.0 (verified against crates.io on 2026-10-19). Keep finite input, allocation,
node and depth bounds. Application calls have no legacy Candid reader.

| # | Site | Work to remove | Required invariant |
| --- | --- | --- | --- |
| 1 | Takt `run_one` | Two edits of Counts around `Runtime::started`; publish logical, physical and scheduling preference together. | No intervening observer/await; traps roll back the execution. |
| 2 | Takt remote admission | Encode the complete native Request into a temporary Vec only to obtain its length. | Exact existing size accounting, including option tags and variable fields. |
| 3 | Reactor `prepare_exchange` | Materialize the full item quota before stopping at the byte budget. | Streaming reads preserve queue order, exact prefix and oversized-first behavior. |
| 4 | Reactor outgoing exchange | Lift persisted bodies into an owned Batch, encode them again, and retain the full Batch across await. | Keep exact retry bytes, ACK sequence/epoch checks and callback recovery. Borrow only inside the root scope. |
| 5 | Store raw control cache | Allocate Vec/Rc descriptor/header copies beneath already decoded descriptor/block caches. | Keep owner/generation admission and a safe backing-specific path; no broad arena references. |
| 6 | Native Map writer entry | Read/admit its Header in `reserve_for`, then repeat in `MapWriter::new`, including zero-growth updates. | Carry current facts through the no-growth path; reload after allocation if needed. |
| 7 | Native indirect Map replacement | Lift the complete previous value even when the caller discards it. | Skip for reference-free values; owning values still need exact reference maintenance. |
| 8 | Runtime realloc | `resize` reads Row and `resize_large` reads the same Row again. | Pass the current descriptor without widening its lifetime across mutation. |
| 9 | Runtime final slot release | Divide to find an ordinal and write a free-slot link immediately before reclaiming the entire slab. | Empty-slab unlinking and reuse remain correct. |
| 10 | Wire encode | Traverse values for bounded sizing, then traverse them again to serialize. | Investigate latest upstream reusable buffer / bounded output; preserve finite bounds and exact bytes. |

A separate larger requirement now replaces the fixed 1 GiB runtime/retained
partition with demand allocation from a shared 64 KiB Wasm-page provider. The
current contiguous retained-region contract and pinned runtime pointers must
both be addressed. This is not a constant change or an invitation to relocate
live Rust allocations. Empty runtime pages can be returned only after all their
allocations are dead; ordinary values remain live across calls and await. Upgrade
startup must preserve and validate retained ownership before rebuilding runtime
state. This redesign may supersede items 8 and 9 rather than keeping the old
allocator as an alternative.

Another reviewed lead is replacing single-thread Wasm CallFuture Arc/RwLock
state with cheaper ownership. It is outside the ten: Send expectations and
callback/cleanup/drop ordering require a separate proof before changing it.

Qualification batches changes before tests, checks behavior and actual upgrades,
and uses matched complete Heavy16 instructions as the primary selection signal.
Record populated SDK tradeoffs rather than rejecting a Heavy16 win solely for
those tradeoffs, as explicitly directed by the user. Claims of improvement require
new measurements; source-level removal alone establishes no instruction saving.
