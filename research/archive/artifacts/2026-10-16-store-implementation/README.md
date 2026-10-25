# Shared Store optimization evidence

These are diagnostic snapshots, not supported legacy implementations.
The current production Store is format 6 with one current implementation.

- `before-source.tar.gz` / `before-manifest.json`: original source baseline.
- `map-before.json`, `collections-before.json`, `store-trace-before.csv`: original
  instruction cohorts and native structural trace.
- `ic-before.json`, `apps-before.json`: previously qualified artifacts, before
  this implementation pass.
- `phase1-source.tar.gz` / `phase1-manifest.json`: first implementation attempt.
- `phase1-ic.json`, `phase1-apps.json`, `phase1-store-trace.csv`: its qualification.
  `store-trace-after.csv` is the same intermediate trace, retained as an input to
  the original intermediate report. `locality/` is its locality diagnostic.
- `final-source.tar.gz` / `final-manifest.json`: final production source snapshot.
- `final-ic.json`, `final-apps.json`, `store-trace-final.csv`, `locality-final/`:
  final qualification and native structural evidence.
- `store-trace-phase2-key-inline.csv`: intermediate key-buffer diagnostic.
- [Allocator probe](allocator-probe/README.md): isolated actual-IC comparison of
  old/first/final allocators, including controlled fragmentation.
- [Region probe](region-probe/README.md): actual-IC first/repeated read/write
  behavior on the exact benchmark PocketIC server.

The final IC instruction/memory tables and immutable raw cohorts are in
[bench-2026-10-16-164814.md](../../../bench-2026-10-16-164814.md).
The [implementation record](../../2026-10-16-store-shared-optimizations.md)
explains the changes, limits and review gates. Native counts do not stand in for
IC instructions; isolated probes do not attribute whole-application cost.
