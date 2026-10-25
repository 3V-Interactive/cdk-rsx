# Probation FIFO and main CLOCK experiment

Source base: `9be1a6b3`. This branch changes only stable WorkingSet admission,
replacement, focused tests and this design description. It retains the default
4-KiB segment/256-entry payload budget, existing mixed-offset hash index,
initialized 64-KiB pools and unique Rc/payload recycling.

## Primary research and choice

[PostgreSQL's buffer-manager design](https://raw.githubusercontent.com/postgres/postgres/master/src/backend/storage/buffer/README)
uses a bounded usage counter and circular clock sweep. A referenced buffer gets
another chance; pinned buffers cannot be victims. Dirty victims must be written
before reuse. PostgreSQL separately gives known sequential scans a small buffer
ring so they do not replace the entire shared cache. Our generic Storage layer
has no reliable collection-level scan classification, so a scan-specific API
would not be a generic replacement-policy improvement.

[S3-FIFO's SOSP paper](https://juncheng.seas.harvard.edu/publication/sosp23-s3fifo.pdf),
section 4.1 and algorithm 1, uses a small probation FIFO, a main reinsertion FIFO,
a ghost FIFO and capped two-bit frequency counters. Hits update a counter;
queue movement waits until eviction. This provides early rejection of pages
with little reuse without maintaining LRU order on each read. The paper's
multithreaded scalability measurements are not IC performance predictions.
This experiment borrows probation and lazy promotion, omits the ghost index
and uses one reference bit rather than implementing S3-FIFO.

[InnoDB's scan-resistance documentation](https://dev.mysql.com/doc/refman/8.4/en/innodb-performance-midpoint_insertion.html)
describes midpoint insertion and an old-page delay before a read can make a page
young. That recognizes correlated scan accesses as a source of false promotion.
The prototype substitutes an intervening cache miss for a wall-clock delay:
same-page header/payload decoding does not by itself prove reuse. It requires
neither a clock read nor per-hit list movement.

[Linux's Multi-Gen LRU documentation](https://www.kernel.org/doc/html/latest/admin-guide/mm/multigen_lru.html)
provides another OS example of separating age/reuse information from immediate
list maintenance. Its aging and reclaim machinery are broader than this small,
synchronous, single-owner cache; we do not copy those mechanisms.

## Concrete candidate

Every successful fill publishes one key in probation. A hit marks a segment
reused only if a different miss has occurred since admission. Victim selection
promotes reused, unpinned probation entries lazily. Unreused probation entries
leave immediately. A one-bit main CLOCK clears references on its first visit
and evicts an unpinned unreferenced entry. The probation target is
`max(1, max_segments / 8)`; unused main capacity can serve probation pages, so
cold startup still uses the entire configured payload budget.

Pinned-main fallback evicts the first unpinned probation page even if it has
demonstrated reuse: a promotion after main has already proved pinned would
otherwise force an unnecessary uncached fill.

Only misses change the load epoch. Promotion, reference bits, queues and epoch
are disposable cache metadata. Wraparound may affect admission quality only;
it cannot authorize bytes, mutations or a stale allocation. Victim scans are
bounded by one original probation pass plus two main passes. If no unpinned
victim exists, reads use existing callback-local scratch.

The existing dirty-flush/removal path runs before recycling a victim. A failed
fill publishes no key. Native pins, ownership/generation checks, clean retention
across writes, query discard, out-of-frame invalidation and provider teardown
remain in their existing paths. No journal, persisted schema or upgrade adapter
is introduced.

The fast hit adds one epoch comparison and at most a reference-bit store. The
queues move only under replacement pressure. Profiling builds count victim
visits, promotions and second chances so extra computation can be compared with
avoided provider calls. Extra transient metadata and dirty heap regions still
have a cost. This policy does not increase read size or assume every avoided
4-KiB fill also avoids an IC 64-KiB mapping fee.

## Focused evidence

Pinned compiler: `rustc 1.101.0-nightly (7df81381d 2026-10-14)`, LLVM 23.1.3,
native `x86_64-unknown-linux-gnu`. All Cargo work held the exclusive
`rrt/tmp/db-layout-20261021/native-b.lock`, sourced `ver1/tools/env.sh` and used
`CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target`. That environment sets
checksum freshness and content fingerprints. Build time was 0.84 s for the
final profiled suite and 0.81 s for the normal-config focused suite.

Both `cargo metadata --manifest-path ver1/Cargo.toml --locked --offline
--format-version 1` and the corresponding complete `rrts/Cargo.toml` resolution
passed, without `--no-deps`.

Commands and results:

```text
cargo test --manifest-path ver1/Cargo.toml --locked --offline \
  -p cdk-rsx-stable --features working-set-profile -- --nocapture
63 passed, 0 failed, including four compile-fail doctests

cargo test --manifest-path ver1/Cargo.toml --locked --offline \
  -p cdk-rsx-stable --lib --test working_set
24 passed, 0 failed

git diff --check
passed
```

The 16-entry scan trace reads 160 distinct segments once each despite four
consecutive header/payload-style accesses per scan segment. Both established
navigation segments remain cached after the entire scan and after the next
committed frame: those final accesses issue no provider reads. The adaptation
trace admits newly reused pages and replaces stale main pages while preserving
a recently referenced page's second chance. Mixed-queue all-pinned reads visit
exactly eight resident entries per miss in the eight-entry fixture and use
scratch; the pinned-main fixture uses the sole unpinned probation slot. Existing
tests still verify zero allocator traffic on warmed dirty/clean recycle,
failed-fill/refill cleanup, dirty-list repair during a live pin, generations,
queries, clean write-frame retention and cache-loss recovery.

Ignored raw logs and complete metadata are under
`rrt/tmp/db-layout-20261021/clock/` in the shared repository.
No Wasm, Heavy16, IC instruction, latency or KEEP result is claimed by this
lane. Root qualification must compare the final frozen source with matched
complete stable and retained Heavy16 controls.
