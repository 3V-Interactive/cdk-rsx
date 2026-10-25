# Saved-completion native probe

See the [mechanism report](../../reactor-saved-completion-2026-10-19.md) and
[compact receipt](../../qualification/reactor-saved-completion-native-2026-10-19/receipt.json).
This standalone native executable uses ordinary Reactor bindings and explicit
Store scopes. It includes the real Fourcans reply DTO source to measure encoding
widths. Its owned Memory wrapper and global allocator only observe traffic.
Window sizes are borrowed extents, not copied bytes. No IC cost is inferred.

Keep candidate `1ee070bf` and control `dacd875f` in separate source roots. Copy
this unchanged probe directory into the control. Source pinned `ver1/tools/env.sh`,
choose one exclusively owned native target, set `CARGO_BUILD_JOBS=16`, then run:

```sh
python3 rrt/research/experiments/saved-completion/run.py \
  --control /absolute/control --candidate /absolute/candidate \
  --out /absolute/new-output --trials 7
```

The runner requires both content-fingerprint environment settings from `env.sh`,
guards all source inputs, confirms only the Reactor runtime/tests differ, and
copies each binary before switching checkouts. It alternates process order,
checks exact bytes/resource drainage, and preserves every trial and comparison.
The checked-in lock restricts registry versions to the selected RRT lock's set.

The qualification directory contains complete phase rows as CSV, source hashes,
build/test receipts and actual DTO sizes. Full producer JSONL and compiler logs
remain at the receipt's immutable raw paths, with their original hashes. No heavy
Wasm application or lifecycle qualification is part of this native screen.
