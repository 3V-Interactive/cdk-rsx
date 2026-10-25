# Dense control hot paths

Isolated follow-up on frozen `8313ac1e721015ef36207228de681cbd6b8dbbd2`; that
candidate and MAIN remain unchanged. Runtime scope is only `working_set.rs`, with
the same public API, arena checks, fixed controls, payload pool and FIFO policy.
The parent regressed complete Heavy16 while improving the populated-map screen;
this one attempt removes confirmed lowered overhead without estimating savings.

Before editing, WABT 1.0.36 inspected the parent's exact linked Fourcans Wasm
`0aeaf52a5053156c0e8258ff230931f0b685cde430ed9a614505f4f710b5965d`.
The copied-read body retains pin increment/decrement stores at Segment offset32,
an out-of-line Pin::bytes call and memcpy. Three linked write sites immediately
call mark_dirty then bytes_mut; each callee retains its own zero-pin check and
16-byte assertion frame. These checks were not folded together. Exact fragments
and hashes are in `rrt/tmp/hylix-round3-20261021/dense-cache-fast/` alongside the
native evidence. Opcode presence establishes mechanical duplication, not its
share of the parent's measured cost or this follow-up's IC savings.

Copied reads reuse ensure_loaded's slot result, without another hash lookup.
A short State Ref spans only the exact immutable slice/memcpy; no provider or
user callback runs while that slice is read. Every refill, mutation and discard
needs mutable State access, so this copy needs no additional slot pin. Fully
loaded resident misses use the same proof. The all-pinned path retains initialized
scoped scratch and its View guard. Provider hooks and traffic accounting remain.

Contained callbacks keep their checked slot Pin; discard's all-pin scan rejects
before any cache contents change. Empty/crossing/inactive/all-pinned callbacks
retain View because they may have no resident pin. Guards still drop on errors
and unwinds. The single zero-pin check stays in mark_dirty, before dirty metadata
changes. The three unsafe mutable-byte callers immediately follow that checked
boundary under exclusive WorkingSet access, with no intervening callback. These
are private local proofs, not an unchecked public capability or relaxed aliasing.
Read-only safety review passes for the State/pin/View and mutation boundaries.

Full pinned native qualification passes **177 SDK unit/integration +30 doctests**
and **134 RRts +5 doctests**, 346 total with none failed/ignored/filtered.
All 606 package inputs remain unchanged during the run. The new counter-sentinel
test makes even a transient copied-read pin observable, then checks resident,
crossing and all-pinned content and cleanup. Existing tests now assert the exact
resident/scoped guard routing and discard rejection before state changes; nested
one-slot reads, growth, eviction/refill failure, ownership, readonly, stale
generation, dirty spans, reopen and recovery checks still pass. SDK/RRts full
locked metadata and both canonical builder CLI entry points pass. Geometry stays
64 bytes/control, 8 bytes/pin, 16 KiB default controls and 2-byte IDs.

No new Wasm build, emitted-code qualification, actual IC lifecycle, populated map
or Heavy16 run was performed here. New linked lowering and matched whole-call
instructions, latency, memory and exact work must qualify this source separately;
neither the parent nor another engine/collection candidate supplies additive
savings. Native commands, status, raw logs and source hashes live outside this
sparse tree under the round directory above. No package README was changed.
