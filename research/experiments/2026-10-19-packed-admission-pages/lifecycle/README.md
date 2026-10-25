# PageLog actual IC lifecycle

**Passed.** The private PocketIC server exited cleanly. Both final artifacts passed
canonical validation, and all 413 source pins remained equal across build and run.
The [independent review](independent-review.json) checked those Git/source pins,
18 artifact entries, the exact host/server binaries and every reported value hash.

This packet qualifies `PageLog<[u64; 22]>` through ordinary bounded Wire endpoints
and a generated actor root. It is a correctness gate, not a page-cost or throughput
measurement. The production SDK and RRT crates match main `eaf06d32`; the separate
fixture commit is `55210ab5`.

The fixture preallocates capacity for 749 records: 371 slots in each full 64 KiB
allocation, followed by seven slots. Its persistent module owns an optional log;
its runtime owns the cached appender. Normal startup reopens the appender from
that attachment after installation or KEEP.

The host checks every one of the 22 words in each requested live record and all
returned zero-based append IDs. It fills 370 slots, traps after two successful
appends and root-scope finalization, verifies the unchanged prefix and memory
capacity, and continues at IDs 370 and 371. It modifies record 371, upgrades to a
different executable with the same stored contract, and checks the complete saved
prefix before continuing through both page boundaries to capacity. A full append
and replacement of an uninitialized slot are rejected without changing values.
Finally, detaching the log invalidates the cached appender, including after a new
log is attached and populated. This last check establishes logical liveness;
it does not claim that physical reclamation or a particular storage reuse occurred.

The V2 executable changes the fixture's Reactor reader generation to two. The
host checks distinct installed Wasm hashes and that generation as well as the
saved data. The normal generated root hooks perform KEEP; there is no manual
persistent-data reconstruction or compatibility reader.

Reproduction uses the existing paired builder and typed PocketIC client:

```sh
source ver1/tools/env.sh
python3 rrt/tests/reactor-ic/build.py --output "$OUT/artifacts"
cargo build --manifest-path rrt/Cargo.toml --locked --offline \
  -p rrt-reactor-ic --bin page-log
RRT_REACTOR_IC_RUNNER="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/page-log" \
  python3 rrt/tests/reactor-ic/run.py \
  "$OUT/artifacts/v1/rrt-reactor-probe.wasm" \
  "$OUT/artifacts/v2/rrt-reactor-probe.wasm" "$OUT/results.json"
```

Set `OUT` to a new repository-local output directory and `POCKET_IC_BIN` to the
pinned server from the result. Use a short repository-local `TMPDIR` for PocketIC.
The launcher owns and reaps only its private server. Source guards include SDK,
Reactor, fixture, host and build-tool inputs; canonical artifact receipts also
record build flags, raw/output hashes and final Wire/wasm64 validation.

A first preflight stopped before compilation because the sparse checkout lacked
its tracked `ver1/.cargo/config.toml`. The failure is retained separately. After
materializing that directory, both locked/offline workspaces resolved again.
No product or fixture source was changed to bypass this setup failure.

Evidence: [raw result](results.json), [qualification receipt](qualification.json),
[build/source receipt](build-receipt.json.gz), [exact shared Wire interface](interface.wire.json.gz),
and [run/cleanup log](run.log). The record oracle made 4,097 complete-record
comparisons (90,134 words) over eight prefix sweeps and checked 1,122 committed
append IDs, plus rejection of the full append and rollback of two boundary-crossing appends.
The canister's logical capacities were 16,842,752 main-memory bytes and 65,536
stable-memory bytes at installation, before the trap and at completion; these are
whole-canister capacities, not isolated PageLog live bytes or resident memory.

The artifact files remain outside Git at
`rrt/tmp/perf-round9/page-log-lifecycle/artifacts-55210ab5/{v1,v2}/rrt-reactor-probe.wasm`.
V1 SHA256 is `8b09e2506a3110973dd8e1705166ca6d60a2779850ece72e228b0d2ca264ed5c`;
V2 is `b71f9f518559a57f45efbfaf438ff998160e40a77d47c9e786831ef3b092d9af`.
The pinned server SHA256 is `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
