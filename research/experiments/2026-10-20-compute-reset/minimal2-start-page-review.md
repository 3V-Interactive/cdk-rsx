# Typed-runtime ingress page attribution

The shared-payload artifact's cheaper `start` entries include a **2.88B instruction
static-placement saving**. Do not attribute the complete ingress improvement to
fewer payload allocations. This analysis reads the saved complete traces, without
another IC run or guest instrumentation. The pinned server remains `1fc9e6f5`.

| Artifact | All 18,000 start instructions | Included page instructions | Regions accessed in every start | Regions dirtied in every start |
| --- | ---: | ---: | --- | --- |
| Foundation `84f8084c` | 21,617,127,485 | 21,275,760,000 | 15,26,27,33,34,256 | 15,26,27,33,34 |
| Compact + batching `b46bf9ea` | 21,267,901,945 | 20,936,480,000 | 15,26,27,33,34,256 | 15,26,27,33,34 |
| Shared payload `b2867851` | 18,711,149,293 | 18,370,400,000 | 15,26,33,34,256 | 15,26,33,34 |
| Selected composition `700732e8` | 18,692,235,608 | 18,360,800,000 | 15,26,33,34,256 | 15,26,33,34 |
| Directory cache `cebf7d1d` | 17,156,506,967 | 16,826,560,000 | 15,26,33,34 | 15,26,33,34 |

Regions are absolute 64KiB linear-memory intervals. An accessed region costs
80,000 instructions, plus another 80,000 when dirtied, once per execution.
These charges are already included in the entry totals. Every canister has
1,125 `start` entries and the same universal regions; none were discarded.

In `b286`, four universal read/write regions plus one read-only region cost
720,000 instructions per start, or 12.96B total. That is 70.55% of its ingress
page fees. Its remaining regions cost 5.4104B. The universal extra read/write
region in `b46` costs 160,000 per start, or 2.88B. Other page fees increase by
0.31392B between these artifacts, giving the **net 2.56608B** ingress page-fee
reduction. These two artifacts have different source deltas and are not an
isolated payload-allocation comparison. Against the actual shared-payload parent
`84f`, ingress page fees fall 2.90536B, of which the same 2.88B is the universal
static-region change.

| Region | Evidence and attribution |
| --- | --- |
| 15 | Top of the 1MiB stack. Raw Wasm exports initial `__stack_pointer=1048576`; the generated entry writes its stack frame. |
| 26 | Hot SDK statics and the end of static data. The first `start` loads/stores target the executor's METHODS borrow word here. |
| 27 | Additional transient allocator header in `84f`/`b46`; the actual allocator code loads its codec byte here. It moves into region26 in `b286`. |
| 32 | Shared page-provider control area; accessed and dirtied only 64 times in `b46` and `b286`, rather than once per ingress. |
| 33,34 | Early allocator-backed regions, accessed and dirtied on every start. Exact resident object identities are **unmapped**. The saved trace has no allocation/object map or heap bytes; SDK slots, services and retained module heads cannot be distinguished from region numbers alone. |
| 256 | Protected bootstrap at 16MiB. `Image::directory` reloads its pointer at BOOTSTRAP_BASE+4104 on normal accesses; admission checks magic at +4096. Retained Heap metadata shares this region. It is accessed in all 18,000 starts but dirtied only 128 times in `b46`/`b286`. |

The raw-Wasm addresses establish the static-layout contribution directly:

| Artifact | RuntimeHeap base / bytes | Codec byte | METHODS borrow word | Header / METHODS regions |
| --- | ---: | ---: | ---: | --- |
| `b46bf9ea` | 1,769,472 /4096 | 1,770,768 | 1,763,056 | 27 /26 |
| `b2867851` | 1,757,184 /4096 | 1,758,480 | 1,752,832 | 26 /26 |
| Selected `700732e8` | 1,757,184 /4096 | 1,758,480 | 1,752,688 | 26 /26 |
| Natural header `d0ab0b00` | 1,753,480 /1304 | 1,754,776 | 1,752,872 | 26 /26 |
| Frame composition `1c6cb9d1` | 1,717,096 /1304 | 1,718,392 | 1,716,480 | 26 /26 |

The forced 4096 alignment originated in `797a8be3` as a locality choice for the
older codec heap, and remained after allocator replacement in `acb1971c`.
Nothing derives retained addresses from this transient header or requires that
alignment. Reviewed `0dbb11a5` uses the actual `repr(C)` carrier with natural
alignment 8, size 1304, and native/target offset assertions. All fixture source
policies include its new file. Its selected parent already places both hot
statics on region26, so this exact compaction predicts no universal-page win.
The actual full run confirms identical total instructions, page fees, function
counts and 51 rounds for `7007` and `d0ab`: 131,499,238,586 total and 80,646,240,000
page instructions. Natural alignment does not guarantee future co-location.

The strongest additional common-region target is the repeated directory-anchor
read. The private transient `Image` caches the admitted Directory Box pointer:
that Box never moves or retires, while only its slots Vec buffer grows. Candidate
`3210b4b9` retains the raw/ABI admission boundary, anchor magic, extent/alignment
checks, provenance handling and all namespace/generation/epoch/loan checks.
The actual `cebf7d1d` trace confirms region256 accesses fall from 18,000 to 128,
with dirty counts unchanged at 128. That removes exactly the predicted
1,429,760,000 read charges. Other start-region fees fall another 104.48M, giving
the observed 1.53424B ingress page-fee saving. The universal read/write regions
15/26/33/34 and RuntimeHeap base 1,757,184 stay unchanged. No individual module
or payload check is removed. Its five populated-app lifecycle/KEEP gates pass;
the full ordinary Heavy16 improves from 131,499,238,586 to 130,014,547,013 total
instructions (−1.129%), with 79,400,800,000 included page instructions and 51 rounds.
The existing directory-cache audit replay was independently byte-identical.
This is the isolated comparison against `7007`, not an inferred improvement
over the later `1c6c` composition.

Further SDK simplification should first establish which allocations inhabit
regions33/34. The executor inserts a MethodContext for every ingress, but that
source fact does not prove removing the insertion would eliminate an entire
region charge: argument codecs, timers and services can share the same slab.
The existing evidence does not support a larger per-object cost attribution.

Reproduce with `python3 research/experiments/2026-10-20-compute-reset/minimal2-start-page-audit.py`.
The [compact report](minimal2-start-page-audit.json) pins manifests/raw artifacts,
checks all 80 compressed/raw trace hashes and all 90,000 selected entry formulas,
and records per-canister intersections. The script also extracts the exact
header/METHODS addresses from archived raw Wasm using `wasm-objdump`. Existing
`scheduler-audit.mjs` receipts remain the full-workload qualification; independent
replays for dense `93ae`, inline `a216`, header `d0ab` and parent `7007` were byte-identical.
No builds, server mutations or external-file writes were used for this review.
