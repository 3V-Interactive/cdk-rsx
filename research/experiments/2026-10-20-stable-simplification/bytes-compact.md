# Compact RRts immutable byte descriptors

Frozen source `d928ee74a971752d19c8220f8505bbad0271fe14`, canonical Wasm
`6a0c501628527d14d5f1017a2126bb7c80c311c49a70b6e660694dd9fc607b6a`.
The complete Heavy16 correctness audit passes, but complete instructions rise
**0.431358%** against the qualified [24-byte carrier candidate](bytes.md).
**Reject this isolated compact variant under the instruction-cost objective.**
It improves rounds, latency and grown stable capacity; those do not establish
the requested instruction improvement.

## Representation and bounds

Only RRts's private `ByteBlock` codec changes. Its first word packs a checked
40-bit allocation offset and 24-bit length; the second word preserves all 64
generation bits. The native descriptor remains a `Block` and `usize` length.
The IC review pins local IC source `ee8086a9`: `MAX_STABLE_MEMORY_IN_BYTES` is
500 GiB (536,870,912,000 bytes), below 2^39. The 40-bit encoding covers offsets
below 1 TiB. Constructor and encoder reject an out-of-range offset instead of
truncating it. This is an RRts IC-platform carrier contract; SDK `Block`, Arena,
Blob and Vec retain their general offset contracts. The reviewed IC source is
not claimed to be the measured PocketIC binary's build revision.

A strict 24-bit length cap would change existing behavior. Reactor constructs
encoded request bodies before its size rejection, `publish` does not impose a
universal 2-MB body cap, and the generic byte/slice carriers support larger data.
The one current compact format therefore reserves `0xffffff` for an extended
body. Pure codec decoding records an unknown native length. Only a later
length/data/key access resolves `Storage::len(block) - 8`, checking subtraction,
native conversion and typed-element divisibility. The eight bytes are the
unchanged owning-edge refcount. There is no additional metadata allocation,
ordinary-heap authority, length admission cap or change to ownership.

Short persisted bodies retain descriptor-only lengths. New large bodies retain
their known native length until encoded and decoded. Extended bodies may pay a
separate header read before payload access. The IC review warns that this can
lose the first-read bypass across a large source range; the full workload does
not qualify rare-large path performance. Opaque descriptor codecs perform no
storage access. Fresh payload reads still validate generation and bounds.

## Checks and corrected fixtures

The complete final RRts workspace passes **178 native tests and five doctests**.
Locked offline metadata and diff checks pass. Tests exercise zero length,
16,777,214 bytes, the exact 16,777,215-byte sentinel and 16,777,216 bytes; pure
decode/encode outside a storage context; full-width generation preservation;
constructor/encoder offset overflow; deferred typed divisibility; extended
sharing and exact final retirement; and oversized UnknownPeer/TooLarge rejection
with the original owning edge retained.

The first full run exposed a test-only raw-layout assumption in Rechain's reopen
probe: it interpreted the packed byte descriptor as a plain `Block`. The probe
now extracts the offset while preserving the entire generation. Reactor's
existing raw allocation/refcount probes use the same test-only interpretation.
The failure is preserved in `native-workspace-first.log`; no production reader
required an adapter.

Review also found a preexisting gap in the 24-byte candidate: the slice
constructor relied on the default bulk codec's zero-size assertion, which a
custom override could bypass. The explicit constructor `T::SIZE > 0` check is
restored, with a custom override test proving rejection before allocation. Keep
this fix independently of descriptor selection. A standalone patch containing
only that guard and test is available below the output root as
`shared-slice-size-guard.patch`; `git apply --check` passes against the unchanged
wide candidate worktree. Standalone commit
`2b7c2a1bf07f64978c1d3299762b18819fc03ce8` applies only that guard/test on exact
main `c5750e15`, with no compact-codec or cache changes. No new build was requested
for that isolated commit; the identical guard/test passes in the final compact
workspace suite.

## Complete matched Heavy16

| Artifact | Complete instructions | Rounds | Grown stable capacity | Admission-to-completion p50 / p95 / max |
| --- | ---: | ---: | ---: | --- |
| Wide control `77ec1b8c…` | 1,069,865,439,113 | 176 | 373,227,520 B | 84.6 / 96.6 / 100.8 s |
| Compact `6a0c5016…` | 1,074,480,392,112 | 168 | 320,077,824 B | 81.0 / 93.6 / 97.2 s |

The compact variant adds **4,614,952,999 complete instructions**, while grown
stable capacity falls **53,149,696 bytes (14.24056%)**. Fleet-grown Wasm capacity
remains 269,484,032 bytes. Capacity is neither live payload nor resident memory.
The included heap-page instruction field rises from 45,660,000,000 to
48,318,240,000 (+2,658,240,000). This is already part of complete instructions;
neither this field nor the remaining difference isolates codec bit packing,
geometry, scheduling or stable-provider costs.

Both artifacts complete the same 19,200 workflows, 594,000 visits, 202,800
attempts, 180,000 endpoint deliveries, 360,000 transport frames and 27,600 blocks.
The compact audit verifies 1,024 canonical blocks and seven unchanged graph byte
sequences, with zero traps, rejected admissions or reoffered frames. All 54,476
trace rows, 586 build inputs, public Wire equality and the post-run source guard
pass. Independent IC review rehashes all archived/current source inputs and 18
outputs and recomputes raw trace/function/page-fee totals without a mismatch.

The compact variant remains 5.15740% below the older qualified stable baseline
of 1,132,909,046,630 instructions, but the wide candidate is better. A future
combined layout may justify a new matched comparison; this result is not
transferred to an unmeasured combination. Application lifecycle/KEEP/rollback
qualification was not added for this rejected source candidate.

## Evidence and commands

Outputs remain outside the worktree under `rrt/tmp/stable-round3/bytes-compact/`:
[build manifest](../../../rrt/tmp/stable-round3/bytes-compact/build/manifest.json),
[Heavy16 audit](../../../rrt/tmp/stable-round3/bytes-compact/heavy16/heavy16-audit.json),
[post-run source guard](../../../rrt/tmp/stable-round3/bytes-compact/heavy16/process-receipt.json),
[final native log](../../../rrt/tmp/stable-round3/bytes-compact/native-workspace.log),
[independent constructor fix](../../../rrt/tmp/stable-round3/bytes-compact/shared-slice-size-guard.patch).
The [compact receipt](bytes-compact-receipt.json) pins their hashes. The canonical
SDK build stage took 128.99 host seconds and Heavy16 took 188.62 host seconds,
overlapping other lanes; neither is a selection metric. No binary or duplicate
raw trace packet is committed.

Commands export the same allocator target and pinned environment as the wide
candidate, using `TMPDIR=…/stable-round3/bytes-compact/tmp` before sourcing
`ver1/tools/env.sh`. Checksum/content freshness remains enabled.

```sh
cargo metadata --manifest-path rrts/Cargo.toml --locked --offline --format-version 1
cargo test --manifest-path rrts/Cargo.toml --locked --offline --workspace --message-format=short
python3 rrts/tools/build.py --app fourcans --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes-compact/build --target-dir /srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/allocator --pocket-ic /srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic --reference-interface /srv/shared/code/icrustmem/rrt/tmp/store-round2/final/rrts-build/reactor_cell.wire.json
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 python3 rrt/tools/run-heavy.py --artifact /srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes-compact/build --output /srv/shared/code/icrustmem/rrt/tmp/stable-round3/bytes-compact/heavy16 --source-root /srv/shared/code/icrustmem/rrt/tmp/stable-round3/worktrees/bytes-compact
```
