# Committed pages after temporary heap writes

13 December 2026. Local PocketIC, wasm64 and wasm32. The
[canister and runner](../../../../benches/crypto/scratch/README.md)
separate page validation, reuse, the clearing instruction and the size of
the grant. The 1 MiB calibration succeeded on both widths. A zero baseline
and same-update restoration removed all 256 payload pages from committed
delta. The full update still changed two pages and paid the first-touch
charges on the restored regions.

## Commit boundary

Each row used a fresh install and a separate setup commit, except that
the two split rows shared one install. The 1 MiB range started at
17,825,792 on both widths. The host checked 1 MiB alignment, identical
addresses across cases and the complete byte image before and after each
call through independent queries. It generated the expected image
and the checksum of the written bytes. The stable test also read the
nonzero pattern back from stable memory before clearing both copies.

Initial build. Counts are 4 KiB pages. The whole-call count includes heap
and stable. Both widths produced these counts. Instruction totals include
page fees, Wire encoding and cleanup. Each row is a single calibration.

| Case | Changed heap payload | Stable charged | Whole | wasm64 instructions | wasm32 instructions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Empty | 0 | 0 | 2 | 328,120 | 167,342 |
| Fill and leave | 256 | 0 | 258 | 6,297,051 | 5,874,121 |
| Fill and restore | 0 | 0 | 2 | 7,346,067 | 6,923,137 |
| Keep one byte | 1 | 0 | 3 | 7,346,068 | 6,923,138 |
| Keep one byte per 64 KiB | 16 | 0 | 18 | 7,347,808 | 6,924,878 |
| Keep offsets 4,095 and 4,096 | 2 | 0 | 4 | 7,346,182 | 6,923,252 |
| Zero a previously nonzero page | 1 | 0 | 3 | 6,297,194 | 5,874,264 |
| Stable write and restore | 0 | 256 | 258 | 14,100,790 | 13,677,858 |
| Split, first update writes | 256 | 0 | 258 | 6,297,051 | 5,874,121 |
| Split, second update zeros | 256 | 0 | 258 | 6,297,194 | 5,874,264 |

In both the leave and restore rows, the heap tracker charged 18 regions
on wasm64 and 17 on wasm32, including 16 for the payload. On both widths
the extra heap page fee over empty was 2,560,000 instructions. Changing the
final byte image determined the committed charge. The split reversal cost
another 1 MiB. The stable control's final bytes were zero and all 256 stable
pages still counted. A 64 KiB write count alone cannot predict these costs.

## Reuse and whole-grant clearing

Initial build, 1 MiB dense, history disabled. Each batch did one complete
fill and checksum. Cold is the first update on its installation. Warm values
are medians of three updates with new nonzero seeds. Times are local
milliseconds, median / maximum. Exit is the measured counter interval after
last use, including call overhead, cleanup and Vec drop where applicable.
Whole counts already include the page fee and exit work.

| Width | Mode | Cold whole | Warm whole | Warm page fee | Warm exit | Cold / warm pages | Extra instructions / KiB saved vs dirty | Warm ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | Fresh Vec | 7,347,794 | 7,347,794 | 2,880,000 | 698 | 258 / 258 | — | 34.8 / 36.2 |
| 64 | Reuse dirty | 7,507,476 | 6,298,210 | 2,880,000 | 261 | 262 / 258 | — | 34.4 / 36.2 |
| 64 | Reuse and fill | 8,556,492 | 7,347,226 | 2,880,000 | 1,048,956 | 6 / 2 | 1,024.4 | 23.5 / 24.3 |
| 64 | Reuse and SIMD | 7,958,427 | 6,749,161 | 2,880,000 | 450,891 | 6 / 2 | 440.4 | 25.3 / 28.3 |
| 64 | SDK with bulk fill | 8,556,737 | 7,347,219 | 2,880,000 | 1,048,980 | 6 / 2 | 1,024.4 | 23.3 / 26.4 |
| 32 | Fresh Vec | 7,084,678 | 7,084,678 | 2,880,000 | 677 | 258 / 258 | — | 36.2 / 36.2 |
| 32 | Reuse dirty | 7,084,341 | 5,875,101 | 2,720,000 | 250 | 262 / 258 | — | 35.6 / 40.5 |
| 32 | Reuse and fill | 8,133,357 | 6,924,117 | 2,720,000 | 1,048,945 | 6 / 2 | 1,024.4 | 24.3 / 26.9 |
| 32 | Reuse and SIMD | 7,469,756 | 6,260,516 | 2,720,000 | 385,344 | 6 / 2 | 376.4 | 27.0 / 27.4 |
| 32 | SDK with bulk fill | 8,293,504 | 7,084,110 | 2,880,000 | 1,048,961 | 6 / 2 | 1,180.7 | 25.6 / 27.9 |

The manual modes share the same allocation and placement. On wasm32 the
initial SDK fixture touched one more region than the private lab during
warm calls. That adds 160,000 instructions and explains why its relative
overhead looks large at small sizes. For example, a 4 KiB warm SDK update
cost 505,902 instructions against 341,504 dirty on wasm32. The comparable
manual bulk fill cost 345,909. At zero bytes all modes saved zero pages.

The initial sweep used all six capacities, four patterns, five modes and
both history settings. The 4 KiB history page added exactly one committed
page to every paired cold and warm row. The host checked its counter, first
32 pattern bytes and padding after every call, including with history off.
Stable size and stable delta were zero throughout the sweep. Wasm heap
capacity stayed at 31,522,816 bytes. Runtime allocations fit within that
initial floor. A reserved 8 MiB still consumes allocator capacity.

| Cap | Initial SDK dense, cold 64 / 32 | Warm 64 / 32 | SDK cold / warm pages | Warm dirty pages |
| --- | ---: | ---: | ---: | ---: |
| 0 | 329,622 / 328,661 | 329,566 / 328,613 | 3 / 2 | 2 |
| 4 KiB | 672,931 / 670,816 | 507,893 / 505,902 | 6 / 2 | 3 |
| 64 KiB | 995,777 / 978,304 | 769,299 / 751,950 | 6 / 2 | 18 |
| 256 KiB | 2,507,969 / 2,441,344 | 2,084,883 / 2,018,382 | 6 / 2 | 66 |
| 1 MiB | 8,556,737 / 8,293,504 | 7,347,219 / 7,084,110 | 6 / 2 | 258 |
| 8 MiB | 65,012,747 / 62,914,502 | 56,462,608 / 54,364,488 | 7 / 2 | 2,050 |

With an 8 MiB cap, granting only 4,093 bytes cost 508,036 / 506,029 warm
instructions. It cleared 4,093 bytes and committed two pages versus three
dirty. Reusing the whole grant four times processed 32 MiB, cleared 8 MiB
once and cost 138,252,175 / 129,862,586 warm instructions. The dirty
alternative committed 2,050 pages versus two for SDK cleanup. The expensive
case was sparse writes with a full grant. On wasm64 at 1 MiB, 256 written
bytes changed four payload pages. Restoring the full extent cost 2,969,080
extra instructions over reuse without cleanup, including 1,920,000 more
page fees. That is 185,568 extra instructions per KiB saved.

## SIMD crossover

The initial canister used the same aligned allocation and changed inputs
for both manual clears. Each of 84 short lengths had one cold and one
warm call per mode. Both calls produced identical instruction differences
and held the committed delta equal. These are exit counter intervals in
instructions. The difference also held for whole updates.

| Bytes | wasm64 fill / SIMD | wasm32 fill / SIMD |
| ---: | ---: | ---: |
| 1 | 381 / 416 | 370 / 405 |
| 16 | 396 / 347 | 385 / 333 |
| 17 | 397 / 451 | 386 / 437 |
| 127 | 507 / 561 | 496 / 529 |
| 128 | 508 / 386 | 497 / 367 |
| 129 | 509 / 490 | 498 / 471 |
| 512 | 892 / 551 | 881 / 508 |
| 648 | 1,028 / 717 | 1,017 / 666 |
| 4,093 | 4,473 / 2,264 | 4,462 / 1,984 |
| 4,096 | 4,476 / 2,091 | 4,465 / 1,824 |

At tested multiples of 16, SIMD saved instructions starting at 16 bytes.
Nonempty scalar tails lost through 127 bytes. Every sampled length from
128 bytes up saved instructions. The host checked endpoints with one- and
15-byte tails around the first 24 vector lengths. This supports a 128-byte
cutoff for this compiler and aligned kernel. It does not establish a
universal threshold for different code generation or arbitrary alignment.

The raw names and canonical origin map identify the installed functions
on both widths. In `wasm-objdump -d`, the sample closure (79) fills and calls
the checksum (80), which actually executes word and byte loads. It selects
bulk clear (81, `memory.fill`) or the volatile kernel (82). The calibration
update (127) also retains its writes, checksums and calls to 81. In 82 the
compiler uses a remainder loop and eight distinct vector stores per
128-byte iteration. The last scalar tail still uses `memory.fill`.
Representative instructions in the initial installed wasm64 module follow.
Offsets are hex, and intermediate stores are omitted.

```text
005018  v128.store 4 0
00501c  local.get 0
00501e  i64.const 16
005020  i64.add
005021  local.get 5
005023  v128.store 4 0
...
005069  v128.store 4 0
00506d  local.get 0
00506f  i64.const 128
005072  i64.add
005073  local.tee 0
005075  local.get 2
005077  i64.ne
005078  br_if 0
```

Adding 512 bytes from 512 to 1,024 raised the manual interval by 220
instructions on wasm64 and 188 on wasm32. That is 55 / 47 instructions
per additional 128 bytes, compared with 128 for bulk fill. A metering
advantage need not save wall time. For 1 MiB, warm local medians were
slightly higher for manual SIMD on both widths. Three samples on a shared
host cannot rank latency or throughput.

## SDK range and SIMD follow-up

The follow-up selected SIMD at 128 bytes and added `with_range`. It
repeated all calibration cases and every dense and sparse size on the two
new builds. The comparisons below are **within each new build**. The
canister and implementation both changed since the initial sweep.
Installed function 326 is the SDK restore path on both widths. The sample
update calls it. Its short clear and scalar edges use `memory.fill` and its
main loop has the eight vector stores shown above.

The two sparse SDK paths wrote the same ordered 64-byte islands 257 bytes
into each 256 KiB block. The full grant restored every exposed byte.
The range path used one allocation per installation and one grant per
island. It borrowed, wrote and cleared 256 bytes for 1 MiB and 2,048
bytes for 8 MiB. In every cold and warm range update, the host intersected
both accessed and dirtied regions with the allocation. It required the
exact sequence 0, 4, 8, …, 124 for 8 MiB, or the corresponding shorter
sequence for smaller caps. No intervening region was touched. Unlike the
fixed prefix, these disjoint ranges are initialized again on entry. The
query verified the next grant and base address. The reconciled delta
counters establish the committed charge independently.

Warm medians of three updated patterns with history off. Page fee and exit
are instructions within the whole call. The range exit sums all intervals
from final use to return. There is one pair of counter calls per island,
so this comparison includes additional measurement overhead. Times are
median / maximum milliseconds. The savings ratio compares against the
matched private dirty control on the same cap, shape, width and history.

| Width | Cap | SDK grant | Cold whole | Warm whole | Warm page fee | Warm exit | Extra instructions / KiB saved | Warm ms |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 1 MiB | Dense | 7,958,701 | 6,749,199 | 2,880,000 | 450,927 | 440.4 | 23.0 / 23.8 |
| 64 | 1 MiB | Sparse, full | 4,552,298 | 3,342,867 | 2,880,000 | 2,370,927 | 148,190.4 | 22.9 / 24.3 |
| 64 | 1 MiB | Sparse, islands | 1,135,848 | 975,028 | 960,000 | 1,604 | 200.4 | 23.6 / 23.8 |
| 64 | 8 MiB | Dense | 60,228,599 | 51,678,476 | 20,800,000 | 3,604,847 | 440.1 | 32.3 / 34.9 |
| 64 | 8 MiB | Sparse, full | 32,979,006 | 24,428,940 | 20,800,000 | 18,964,847 | 148,164.3 | 30.0 / 30.2 |
| 64 | 8 MiB | Sparse, islands | 5,654,321 | 5,492,969 | 5,440,000 | 12,832 | 227.1 | 22.9 / 23.7 |
| 32 | 1 MiB | Dense | 7,629,924 | 6,420,544 | 2,880,000 | 385,368 | 532.7 | 23.2 / 23.7 |
| 32 | 1 MiB | Sparse, full | 4,485,574 | 3,276,264 | 2,880,000 | 2,305,368 | 154,094.0 | 20.5 / 20.6 |
| 32 | 1 MiB | Sparse, islands | 1,134,627 | 973,929 | 960,000 | 1,596 | 10,198.1 | 21.2 / 24.0 |
| 32 | 8 MiB | Dense | 57,606,058 | 49,056,058 | 20,800,000 | 3,080,536 | 395.6 | 29.5 / 29.7 |
| 32 | 8 MiB | Sparse, full | 32,452,883 | 23,902,939 | 20,800,000 | 18,440,536 | 145,318.3 | 29.3 / 29.6 |
| 32 | 8 MiB | Sparse, islands | 5,651,896 | 5,490,666 | 5,440,000 | 12,768 | 1,472.4 | 21.0 / 22.2 |

All SDK rows here committed six cold heap pages at 1 MiB or seven at
8 MiB, then two warm pages. Dirty dense committed 258 / 2,050 warm pages
at those caps. Dirty sparse committed 6 / 34. Stable remained empty.
The fixed history added one page for every configuration. On wasm32 the
lab still used one fewer charged region than the SDK, which explains most
of the range overhead against dirty. Comparing the two SDK paths avoids
this difference. At 8 MiB the island grants saved 18,935,971 / 18,412,273
whole instructions over the full grant on wasm64 / wasm32 at equal
committed bytes. For sparse data, bound the loan to the islands if the
algorithm can consume them separately. For dense batches, reuse one
right-sized grant and clear it once.

## Inputs and measurement boundaries

The unified base was `c065dfbfa508bdecedf2345ef0b2d395d426e13a`. Both
measurements used the private local build identities below before integration.
The initial workspace implementation was
`10ce967458319e4561022f91fa36a6151c0dbbd5`. The follow-up added the
platform patch with source SHA-256
`965fec198ee57fb42ea1ec6ad65527e241d85fb4f6e3cd6b8287ff68b9c1c3b4`
for `cdk-rsx-platform/src/scratch.rs`. Its SDK tree also excludes later
test and documentation changes. These are historical identities. Build
fresh receipts after integration or relocation.

| Build | Unified commit | SDK Git tree |
| --- | --- | --- |
| Initial | `b5164703dee36e4501ccee65ae9753072e2361fb` | `581e63e4d252d7d720912a78a8fe8dd35391aeaf` |
| Range and SIMD | `f621d8a11962200b20febe7859a8049ce0d1b307` | `69ac0a44a703fa03ef79daaed6e6761ab2e2fefc` |

Both commits had the same two local workspace changes. The crypto manifest
added `scratch/canister` after `pq/browser`. Its lock entry listed
`cdk-rsx`, `cdk-rsx-platform` and `cdk-rsx-store`. The exact manifest and
lockfile SHA-256 values were
`c3d54946e4798d774adb061161c2ea7dd4662ab63d99b693e41f0066b58344af`
and `92a38c69cddec16ec07c3b4f0c00f327176353e56e7498764c70bfa20ab6d600`.
The private canonical source archives contained 22,378 verified files
per build, including the registry dependencies and the workspace changes.
The source archive SHA-256 was
`f7423020dda3e0791ee6e188371d29816631ed207e1c1d1c57409cde941fcbeb`
initially and
`89cdd50f0118d8400da2c946cc2cf1b9b7619b062ea061e78594e73736dd9ed7`
for the follow-up, identical between widths for each source revision.

| Build and width | Bytes | Installed uncompressed Wasm SHA-256 |
| --- | ---: | --- |
| Initial 64 | 223,150 | `d18c8756b63649d2e848c9c0584528a66815995bc9a39288d2ef1573b47a0d47` |
| Initial 32 | 205,216 | `0f0a8f22464bd7c28ffd569847800c43cc48eb0dcc426cca71cdc75460b1718a` |
| Range and SIMD 64 | 231,041 | `66f6ceafe5f6145a04abab468e687703c30fda26fa9a5e46c8d866ed73674df3` |
| Range and SIMD 32 | 210,340 | `524f766ca001b103866340a5b5c2e42e4748646f063e5ab6d0246ca71101f0c8` |

[Build and replay commands](../../../../benches/crypto/scratch/README.md)
use the canonical typed-root builder with `--debug-artifacts --archive-sources`,
offline locked dependencies, no optional features and
`nightly-2026-10-15` (rustc `7df81381d027710708209f36b98d11b1c88f8d2e`,
LLVM 23.1.3). Thin LTO, one codegen unit, panic abort, SIMD128 and
debuginfo 2. Stack first, 1,081,344 bytes, global base 1,085,440.
Memory maxima were 6,442,450,944 / 4,294,901,760 bytes for wasm64 / wasm32.

Node 24.22.3 and pic-js 0.16.1 ran on a shared Linux x86-64 Threadripper
PRO 3975WX. The profiler was PocketIC 16.1.0 at SHA-256
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
The earlier frozen `6a9a75ad9b45…` binary lacked the system profiling
command. It was excluded. An initial gzip trial exposed the transport hash
in the ordinary trace. Every reported installation instead submitted the
small prepared Wasm directly, verified against the management hash and
every measured execution. No inference about a different IC binary or
source revision is needed for these results.

Each width and run used an owned server, one quiescent application subnet,
DTS enabled and ordinary instruction limits. Other experiments could run
concurrently in separate processes. The [capture](../../../../benches/crypto/delta-capture.mjs)
and [accounting](../../../../benches/crypto/profile.mjs) joined the single
completed ingress and all slices, checked coverage and reconciled bytes to
4,096 times the sum of heap and stable dirty OS pages. The initial main run
used accounting from `979076e76`, then passed offline replay with the
stricter checks from `cf3ca73d1`. Every measured update passed this check.
There were no discarded attempts. No observer query entered a timed call.

The table hashes the newline-joined list of lowercase request SHA-256
values, in measured order without a trailing newline. Each pair of widths
matched. The setup calls and observation queries were excluded.

| Run | Host source | Updates per width | Ordered corpus SHA-256 |
| --- | --- | ---: | --- |
| Initial full, three warm, profiles | `5df68fa48` | 980 | `d7ce9efe84fcfb3aa392360c47b95ce563ec56d68cdfe7924b7029560850f7c9` |
| Initial short, one warm | `212589420` | 336 | `0c186f84ecdb642b0951dc2480b8c4714668827372277a87614db42084192e95` |
| Follow-up ranges, three warm, profiles | `df2fb11f9` | 548 | `bb124ac744096a976551c02f74b21d126bb7833a39ef19cb26c08f92c4da5bf5` |

Use the host matching each source when replaying a historical matrix.
The current full suite additionally includes the range mode. Each main
run included ten diagnostic calls across five fresh installs per width for
the 1 MiB dense modes, paired with the ordinary memory-traced measurements.
Their instruction totals and committed bytes agreed. Detailed instruction
profiling added substantial wall time. Every diagnostic had truncated
physical stack detail but a complete, reconciled instruction ledger and
complete page details. No stack footprint or stack cleanup benefit was
inferred. This synthetic control does not qualify sustained throughput,
a cryptographic workload, a live upgrade or secret erasure.
