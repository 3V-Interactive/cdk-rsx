# Compact ValueSlot physical ABI rejection

This current fixture uses only `ValueSlot<T>`. Two minimal roots isolate a real
persisted `Cell<ValueSlot<u64>>` and a medium error whose native slot is 112 bytes.
The separately frozen old control at `e1b345a7` uses the old SDK at `2ef15ee4`,
with the same fixture except its 384/64-byte type arguments. It is negative test
evidence, not a legacy reader or migration in the new SDK.

The [compact candidate report](../../../../rrt/research/compact-values-2026-10-19.md)
records exact builds and execution. The seven-artifact driver includes these four
old/new binaries and the three current owning lifecycle binaries. It uses the
normal canonical native `root::candid()` and Wasm builder with both content-cache
flags, frozen source inputs and separate exclusive native/Wasm targets.

```sh
source ver1/tools/env.sh
python3 ver1/research/experiments/value-slot-abi-ic/build.py \
  --control-root /absolute/frozen-abi1-checkout \
  --out /absolute/shared-results \
  --wasm-target /absolute/exclusive-wasm-target \
  --native-target /absolute/exclusive-native-target
TMPDIR=/absolute/short-inrepo-temp node \
  ver1/research/experiments/value-slot-abi-ic/run.mjs \
  /absolute/shared-results /absolute/tool-repository
TMPDIR=/absolute/short-inrepo-temp node \
  ver1/research/experiments/value-slot-ic/run.mjs \
  /absolute/shared-results /absolute/tool-repository
```

Both old roots reject new ABI2 on KEEP with `SchemaMismatch`; the host verifies
unchanged state, old module hash, memory size and another successful old-code
write. Fresh new roots independently prove the small 8-byte inline selection and
medium 112-byte inline selection, versus old 384-byte inline and 64-byte
Cell-backed storage. The existing lifecycle runner checks ABI2 ownership, fallback,
custom/generic conservative storage, trap rollback, compatible KEEP, stale copies
and bounded cleanup. It supplies no asynchronous transport or throughput claim.

The report's packet retains the frozen control fixture source and exact hashes;
there is no second implementation selected by the candidate.
