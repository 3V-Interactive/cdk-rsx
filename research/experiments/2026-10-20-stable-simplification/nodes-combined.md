# Sorted stable nodes on the Box and Arena candidate

This paired experiment starts from exact main `fe4e703d`, which includes the
transient Box-carrier and initialized Arena-prefix changes. It applies only the
NodeTable/Vec candidate `de970fa8`, cherry-picked as `aac933f8`. The sole merge
conflict was adjacent whitepaper text; both existing carrier and new Vec field
read descriptions are retained. The standalone c575-based node measurement is
separate evidence in `nodes.md`; its saving is not added to this combination.

## Source and behavior

Takt's small sparse live-node set uses a sorted stable Vec instead of a generic
B+tree. It reserves one row for its common singleton, grows geometrically, and
retires the empty allocation when the last node is removed. Sparse u32 IDs,
ordering, replacement, ownership transfer and inclusive/exclusive range behavior
remain unchanged. IDs are keys, not allocation indices.

For larger sets, binary search reads only the compile-selected encoded ID field
through `Vec::get_field`; singleton get/get_mut read the full node once. The
existing typed field proof supplies the encoded offset and type. Collection slot
bounds, provider borrow, allocation generation, logical extent and byte-range
checks remain in place. A decoded `Read` is nonowning. Insert/remove move actual
owners, while relocation copies encoded rows without acquiring or releasing
their child ownership. There is no cache, extra durable metadata, retry or work
policy change.

The Vec field test uses a 1,024-byte unrelated cold field and confirms it is not
decoded during ID projection, checks exact logical/provider bytes, zero writes,
and no I/O for an out-of-bounds slot. Node tests cover sparse keys, ordering,
range endpoints, replacements and exact owner retirement. Full native RRts
passes 179 tests and five compile-fail doctests, including the generator UI
harness; all seven focused stable-sequence tests pass. These checks precede the
canonical build.

## Matched measurement

Frozen candidate `245598c46a24c7bb34134497f6c1538b0208f982` produces canonical
ordinary Wasm
`4c991a43160539b542442367d4d8738ea3061417a182d9a995a128ea6d2a0d77`.
Its exact Box+Arena control is `fe4e703de1ece4bdf3dbe0fb622a530bef8650a0`,
Wasm `83a9b6160df001ae634572421027d1c5e618b2e973ba9d6784b37cf64045d632`.
The node addition saves **16,818,835,483 complete instructions (2.15027692%)**,
with identical work, lower latency and lower stable capacity. Retain the node
candidate in this combination. This is a measured addition on Box+Arena;
standalone c575-based savings are not added to it.

| Complete workload metric | Box+Arena control | Plus sorted nodes | Change |
| --- | ---: | ---: | ---: |
| Replicated instructions | 782,170,673,574 | 765,351,838,091 | -16,818,835,483 (-2.15027692%) |
| Heap-page instructions, included above | 47,737,600,000 | 47,596,560,000 | -141,040,000 |
| Finished replicated executions | 29,478 | 29,494 | +16 |
| Complete rounds, including maintenance | 126 | 120 | -6 |
| Physical peer calls | 3,982 | 4,030 | +48 |
| Workflow latency p50 / p95 / max | 55.8 / 67.8 / 71.4 s | 48.6 / 64.2 / 67.8 s | -7.2 / -3.6 / -3.6 s |
| Fleet Wasm capacity after drain | 269,484,032 B | 269,484,032 B | 0 |
| Fleet stable capacity after drain | 377,815,040 B | 285,147,136 B | -92,667,904 B (-24.52732003%) |

Both runs complete 18,000 admitted roots, 1,200 children, 19,200 workflows,
594,000 visits, 202,800 task attempts, 180,000 endpoint messages, 360,000 wire
items and 27,600 dispatches. All 1,024 sampled canonical blocks verify.
Rejections, traps and reoffered frames are zero. The candidate is already
certified through the final block with no extra maintenance round; the control
includes its nine-execution, 7,047,028-instruction normal maintenance tail.

`reactor_turn` instructions fall by 16,814,503,144; receive work falls by
900,158,138, while timer-executor work rises by 1,670,652,388. Aggregating all
callbacks saves 492,305,932; table indices change between artifacts and are not
paired by numeric label. The non-page-fee remainder saves 16,677,795,483. These
are complete workload/function observations, including changed scheduling and
batching; they do not isolate one collection call or a pure workflow-body cost.

The canonical public Wire is unchanged. All 592 archived source contents and 18
manifest outputs rehash after the run, before report edits. Normalizing source
roots, exactly five manifest inputs differ from the paired control: NodeTable
implementation/tests, its memory declaration, Vec and focused sequence tests.
The automatic complete audit passes all 49,754 raw rows and source guards.
Independent IC review reproduces all raw function/page-fee/hash totals, the
592-source/18-output pins, exact work/drain, Wire and capacities. It confirms
the callback remapping and the five intended source differences.

This is one matched run. The trace counts finished replicated executions and
the maintenance tail; aborted DTS attempts and scheduler-only accounting are
absent. Capacity is grown logical memory, not live payload or resident RAM.
Latency is simulated IC time. Applicable lifecycle qualification remains part
of final integration.

Source and outputs are isolated under
`rrt/tmp/stable-round3/worktrees/nodes-combined` and
`rrt/tmp/stable-round3/nodes-combined`. All affected RRts, RRT and ver1 workspace
members/configurations are materialized and their locked offline metadata
resolves. Harness node_modules are linked to the pinned installations before
freezing. Export paths before sourcing the pinned environment:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/contract-pair
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/nodes-combined/tmp
source ver1/tools/env.sh
cargo test --manifest-path rrts/Cargo.toml --locked --offline
cargo test --manifest-path ver1/Cargo.toml --locked --offline \
  -p cdk-rsx-collections --test stable_sequence
```

The target uses content/checksum freshness. Native/build/run logs, archived
source contents and a compact receipt remain outside the worktree. Source stayed
fixed through the canonical ordinary build, complete matched workload,
automatic raw audit and archive verification. Only this report changes after
that freeze. No diagnostic feature or relaxed workload is enabled.

The canonical build took 137.67 host seconds, separately from the 182.67-second
workload process. From the isolated worktree after the environment above:

```sh
python3 rrts/tools/build.py --app fourcans \
  --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/nodes-combined/build \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/perf-round12/contract-pair \
  --pocket-ic /srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic \
  --reference-interface /srv/shared/code/icrustmem/rrt/tmp/store-round2/final/rrts-build/reactor_cell.wire.json
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 python3 rrt/tools/run-heavy.py \
  --artifact /srv/shared/code/icrustmem/rrt/tmp/stable-round3/nodes-combined/build \
  --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/nodes-combined/heavy16 \
  --source-root /srv/shared/code/icrustmem/rrt/tmp/stable-round3/worktrees/nodes-combined
```

Candidate and control audits are respectively
`rrt/tmp/stable-round3/nodes-combined/heavy16/heavy16-audit.json` and
`rrt/tmp/stable-round3/combined/heavy16/heavy16-audit.json`.
The compact candidate `receipt.json` pins native/build/run logs, paired source
inputs, the control audit, source archive, post-run verification and raw trace
shards. Its SHA-256 is
`cc6a13c5a0b41041dd1ccf9568f0ad349b3bf02c822285ab85933554eb0c7794`.
