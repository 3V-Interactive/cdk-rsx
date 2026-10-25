# Final paired node-only edit candidate

Final selection update: this worktree win did not transfer to the actual main
artifact. The selected main implementation excludes the helper; see
[integrated.md](integrated.md). The exact source/results below are preserved.

A is exact selected source `b94755a37eae19d1c0ff2b87de18cb17ebf4c492`,
including bounded receives, sorted stable nodes, transient Box carriers and
initialized Arena prefixes. B adds only code/test candidate
`bdbdbcf3d235a74276033158925ac5d916c15f9b`, cherry-picked as `2f2dde05`.
The final decision compares matched complete Heavy16 instructions. The modest
standalone result is motivation, not a saving to add to A.

The helper borrows the execution row read-only while editing its separately
owned node. Namespace, execution, node, visit and version checks remain; a
live task may still match its exact original key after definition-version
change. Reactor address attach/clear retain exact address and attempt checks.
Runtime accounting remains before traced-key admission. Untraced edits do not
publish an unchanged execution. History-enabled edits release the read loan,
then use the path that changes both node and execution sequence. No definition,
size or runtime callback is added under these synchronous infrastructure loans.
Displaced owners still leave the edit before retirement.

Two new focused tests cover held parent read loans, unchanged execution bytes,
stale identities/attempts, duplicate address attachment, wrong address clearing,
original task keys after version change, untraced publication and traced history
sequence/retention. Full native RRts passes all 184 tests and five compile-fail
doctests, including both new tests and the generator UI harness.

## Frozen source and measurement

Frozen B is `811d6ac8173bab1ec70492e33b40966864399950`, canonical ordinary Wasm
`020e46fbb537733726f9598817ba9d6f6ab0b46ba44837d2aac709c239f42ca0`.
A is `b94755a37eae19d1c0ff2b87de18cb17ebf4c492`, Wasm
`34391bb9c52ca01ac0ce2c84c64cfc5dd5b07e4fe42fdae84860022f170faf5c`.
**Select B:** it uses **741,332,147,099 complete instructions**, saving
**3,728,127,242 (0.50037928%)** against A with identical completed work.
Both finish in 123 complete rounds. The instruction priority decides this pair;
the latency and call tradeoffs remain explicit.

| Complete workload metric | A | B | Change |
| --- | ---: | ---: | ---: |
| Replicated instructions | 745,060,274,341 | 741,332,147,099 | -3,728,127,242 (-0.50037928%) |
| Heap-page instructions, included above | 49,298,000,000 | 47,541,280,000 | -1,756,720,000 |
| Finished replicated executions | 29,178 | 29,212 | +34 |
| Complete rounds, including maintenance | 123 | 123 | 0 |
| Physical peer calls | 3,900 | 3,938 | +38 |
| Workflow latency p50 / p95 / max | 53.4 / 67.2 / 69.6 s | 54.0 / 66.6 / 69.6 s | +0.6 / -0.6 / 0 s |
| Fleet Wasm capacity after drain | 269,484,032 B | 269,484,032 B | 0 |
| Fleet stable capacity after drain | 288,620,544 B | 285,016,064 B | -3,604,480 B |

Both complete 18,000 admitted roots, 1,200 children, 19,200 workflows, 594,000
visits, 202,800 task attempts, 180,000 endpoint messages, 360,000 wire items and
27,600 dispatches. All 1,024 sampled canonical blocks verify. Rejections, traps
and reoffered frames are zero. B's primary workload uses 741,322,590,784
instructions in 121 rounds; its normal maintenance tail adds 9,556,315
instructions and two rounds. The headline includes this tail and heap-page fees.

The non-page-fee remainder saves 1,971,407,242. `reactor_turn` saves
1,742,050,712 instructions, starts save 1,152,594,839 and timer-executor work
saves 885,178,117; aggregate callback work rises 164,300,779. These complete
function totals include scheduling and allocation-order changes and do not
isolate a fixed per-node publication cost. Avoided execution publication is the
source change being tested, not a claim that all savings are codec instructions.

Canonical public Wire is unchanged. Normalizing source roots, only engine.rs
and its new engine_edit_tests.rs differ among manifest inputs. All 594 archived
source contents and 18 outputs rehash after both Heavy16 and lifecycle, before
report edits. The automatic audit passes all 49,544 raw rows and source guards.
Independent IC review reproduces every raw function/heap-fee/hash/result total,
the source/output pins, Wire, exact work/drain, capacities and same-artifact
lifecycle. It confirms the two-file source delta and recommends B.

The existing five-case Fourcans lifecycle gate passes on the exact B artifact:
typed heavy graphs/block bytes; drained KEEP preserving history, counters, peers
and metrics; fresh heavy work after KEEP; pending-work KEEP rejection without
state loss; and the original wait continuing before a successful drained KEEP.
It uses the unchanged main host support (51 files pinned equal to B), verifies
614 artifact/input files, and exits successfully. The lifecycle entry script is
`afa7203340c9f97a8bb7f2bf9c72795db0a04fd7215b34d0aeb717101ae6a31b`.

This is one matched pair. Finished replicated executions include normal
maintenance but omit aborted DTS attempts and scheduler-only accounting.
Capacity is grown logical memory rather than live payload or resident RAM;
latency is simulated IC time. Root's promotion rebuild and qualification of the
selected main source are separate: absolute source paths can affect compiler
output/layout, so this worktree artifact is not assumed identical to main.

## Reproduction and receipts

B remains isolated under
`rrt/tmp/stable-round3/worktrees/final-node-only`; outputs remain outside that
tree at `rrt/tmp/stable-round3/final-node-only`. All affected workspace members
and configuration are present; RRts/RRT/ver1 locked offline metadata resolves.
Pinned Rust and harness node_modules are linked before freezing.

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/contract-pair
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/tmp
source ver1/tools/env.sh
cargo test --manifest-path rrts/Cargo.toml --locked --offline
```

Content/checksum freshness is active. The ordinary canonical build checks the
public Wire reference; source stayed fixed through complete Heavy16, its raw
audit, lifecycle and archived-source verification. Only this report changes
after the measured freeze. There is no custom client, new diagnostic feature
or workload relaxation. Build time was 139.43 host seconds; the separate Heavy16
process took 180.11 host seconds.

```sh
python3 rrts/tools/build.py --app fourcans \
  --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/build \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/perf-round12/contract-pair \
  --pocket-ic /srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic \
  --reference-interface /srv/shared/code/icrustmem/rrt/tmp/store-round2/final/rrts-build/reactor_cell.wire.json
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 python3 rrt/tools/run-heavy.py \
  --artifact /srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/build \
  --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/heavy16 \
  --source-root /srv/shared/code/icrustmem/rrt/tmp/stable-round3/worktrees/final-node-only
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 bun rrt/tools/fourcans-lifecycle.mjs \
  --source-root=/srv/shared/code/icrustmem \
  --artifact=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/build \
  --output=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/final-node-only/lifecycle
```

The lifecycle uses explicit unchanged main host support to keep output outside
the sparse worktree while retaining its containment check; its verifier checks
B's frozen source/artifact manifest. All 51 host hashes remain unchanged after
the lifecycle and Heavy16. Candidate/control audits live under
`rrt/tmp/stable-round3/{final-node-only,final}/heavy16/heavy16-audit.json`.
The compact B `receipt.json` pins logs, paired input/comparison data, A manifest
and audit, source archive, source/host verification, lifecycle result and raw
trace shards. Its SHA-256 is
`761a7ba512471a488a511c392780561ef84f9d5c22b79ee71499bd598cb87204`.
