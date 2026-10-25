# Fresh Hylix cache-slot read investigation

Parked after exact-profile/source inspection. No runtime or public API change
was made. This isolated evidence checkout starts from
`b5b4cf05429f1b37ae68bd365d70934df2b8582a`; MAIN and the frozen candidates remain
unchanged. The observed scope is small relative to a new provider initialization
contract and cache-slot failure/lifetime machinery.

The selected MAIN diagnostic build at `692978872787e3857d7882bb80bfec7591002f61`
has installed SHA256
`593d03a9ab3577e26b09373bb9db2fb619c1a17b9e1c01a09b3805ca579b7a76` and raw SHA256
`b58dd7d409c76688c663476e064c5f3aea94d8d038c0a6f2ab599df6fd796930`. Its
WorkingSet source SHA256 `f808f38f…14d2ab` exactly matches the experiment base.
This optimized-DWARF artifact is distinct from the release Heavy16 artifact.

Two `Pool::acquire` zero fills survive in linked `State::buffer`, function 3213:

| Function body offset | Installed byte offset | Recorded events | Dynamic length instructions |
| --- | --- | ---: | ---: |
| 236 | `0x284531` | 208 | 851,968 |
| 567 | `0x28467c` | 13 | 53,248 |
| Total | | 221 | 905,216 |

Both disassemble as `memory.fill 0`. The exact origin map matches both linked
function-body hashes; raw trace counters agree with the symbolized dynamic
sites and archived source line 106. These are 4-KiB fill events, not a full
allocation history or a count of every cache miss. The trace is not truncated;
the bounded instruction profile omits its origin dictionary and reports that
limitation. The surviving function/site mappings are checked against the exact
external build artifacts.

The captured executor reconciles **417,135,717 instructions**. Adding the
nominal 100-instruction static tariff per fill gives **927,316**, or **0.2223%**
of that executor. This is a fill-site estimate: static debits are prepaid by
blocks, setup/length work remains, and the estimate is not a guaranteed removable
saving. The complete exclusive static-plus-bulk attribution of `State::buffer`
is **1,019,536**, or **0.2444%**, including work that must remain. Neither share
establishes a whole-Heavy16 saving or upper bound. The stable read still writes
its destination; no destination-page fee reduction is established.

The current implementation initializes a slot once before exposing any byte
slice. Its bitmap preserves initialization across release/reuse and failed fills;
an unpinned eviction refills its existing initialized payload without another
zero. A generic `Memory::read` receives initialized `&mut [u8]` and may observe
or partially overwrite it before an error. Passing uninitialized storage through
that API would be unsound, even when the eventual StableMemory call fills it.

A future complete-initialization primitive could take `MaybeUninit` storage or
a checked raw destination. StableMemory can fill it through `stable64_read` or
trap; ordinary/observing wrappers need a safe zeroed fallback through their own
`read`, or an explicit forwarded initialization proof that preserves observation.
It must never form an uninitialized `&mut [u8]`, publish a failed/partial read,
move a live pin or weaken reuse/teardown/rollback. Preserving those distinctions
would need a broader unsafe provider contract and explicit initialized-buffer
transitions. The current observation does not justify adding that API yet.

Evidence is outside the checkout under
`rrt/tmp/hylix-round2-20261021/fresh-read/`: `evidence.json` pins source, raw trace,
origin map, both Wasm artifacts, tool and disassembly hashes;
`state-buffer.disasm.txt` retains the complete linked function. The inputs come
from `rrt/tmp/hylix-round1-20261021/selected-main-profile/` and
`selected-main-hylix-debug-build/`. The canonical builder's CLI help passes in
the sparse checkout. No code tests, compilation or new workload runs were needed
for this evidence-only decision. Independent source/cost review supports the
parking decision within this bounded executor's scope.
