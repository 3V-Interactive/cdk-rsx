# Logical page-profiler calibration and fee-model limits

The frozen `d967237d` diagnostic instrumenter passes 28 independently specified
normal checks on actual PocketIC 16.0, with zero invalidity flags. A separate
trapping-callback/cleanup check passes, as do deliberate incomplete-coverage and
upgrade-invalidation checks. This supplements the original 22-row uninstrumented
16.0/16.1 calibration packet; that packet is unchanged.

The final schema has 14 metrics and 1,835 words per physical-entry category.
The first twelve columns count logical 4 KiB/64 KiB reads, accesses and writes
for heap/stable memory. The last two model stable 64 KiB access/dirty transitions
using the pinned IC helper policy. These are committed successful executions;
trapped attempts, initialization and queries are excluded. Ancestor rows attribute
the same globally first event to distinct active ancestors; they are not separate
per-scope page unions. Unscoped exclusive row 0 participates; ancestor row 0 is empty.

The independent expected rows live in `logical.mjs`, outside the instrumenter.
They cover scalar accesses spanning offsets 4,092 and 65,532, zero/one/4,096-byte
ranges, fill/copy/passive init, identical/overlapping/distinct copies, unchanged
memory.grow behavior, and addresses above 4 GiB. Passive data offset 4,096 must
not invent a heap-source read. Raw argument copy and reply append test host writes
and reads; the same append mechanism carries SDK-encoded Candid replies.

Scope checks distinguish write-first from later read, repeated nested labels,
an exported update called directly, a callback called directly, and an actual
new callback execution. A self-call has exactly three successful physical
executions. A second self-call traps in its callback and succeeds in cleanup:
the launch, callee and cleanup count; the trapped callback does not. Cleanup has
a new first-touch epoch, commits its own heap/global changes, and the callback's
changes disappear. Query snapshots remain byte-identical, including ordinary
queries that access application memory. A late update trap restores both program
state and profile bytes.

ECDSA cost calls returning unknown-curve/unknown-key status read key input but
must not attribute a write to their untouched output region. A sentinel query
proves the bytes remain unchanged. Successful `cost_call` does write its 16-byte
output and is counted. Large and invalid-range `debug_print` calls return as in
the original module but set flag 64: their configuration-dependent reads are
explicitly incomplete, never invented from the requested length. A Replace
upgrade to the identical artifact sets flag 128 and makes counters unusable.
An initial KEEP attempt was rejected by the IC because this ordinary WAT fixture
does not support enhanced orthogonal persistence. There is no KEEP-continuity claim.

All normal semantic checksums, memory sizes, explicit host reply bytes and cost
output bytes match a parallel original canister. The six Counter0 work-body spans
intentionally differ: their sum is 3,215,828 original versus 7,818,539 instrumented
instructions for the operation cases. These body intervals omit argument wrappers,
reply and profiler finish work; this is not a whole-entry or application overhead
estimate. The diagnostic's scratch tracking and helper instructions remain real
IC costs even though they are excluded from logical attribution.

## Actual fee observations are separate

Supplementary uninstrumented Counter0 probes confirm the split-boundary and
high-address behavior. Both successful entries of each case repeat the result:

| Work | First minus repeat in first 64 KiB region | Another 4 KiB bucket in that region | Next 64 KiB region |
| --- | ---: | ---: | ---: |
| Unaligned eight-byte load across 4 KiB / 64 KiB | 80,000 | 0 | 80,000 |
| Unaligned eight-byte store across 4 KiB / 64 KiB | 160,000 | 0 | 160,000 |
| Copy 4,096 bytes onto the identical address | 80,000 | 0 | 80,000 |
| Copy 4,096 bytes with one-byte overlap | 160,000 | 0 | 160,000 |

Zero-length copy/fill/init adds no first-touch surcharge. A zero-length read
followed by one byte then 4,096 bytes gives differences `[0, 80000, 0]`.
Reading low address 65,536, address 4 GiB + 65,536, then the next 4 KiB bucket
gives `[80000, 80000, 0]`; writes give `[160000, 160000, 0]`. Thus high addresses
are distinct and not truncated to 32 bits.

The identical-address copy is a material model limit. Wasm logically names both
source and destination, but native memmove avoids the real dirty fault. Therefore
`80000 * (heap64.accessed + heap64.dirty)` can overestimate actual charges. The
profiler reports logical dirty/write-touched ranges, including unchanged stores;
it does not report a final persisted-byte difference or exact billed memory costs.

Stable logical columns are also separate from modeled mappings. Six wholly new
4 KiB reads across three 64 KiB regions yield logical reads/accesses but zero
modeled mapping access. Repeats yield modeled accesses, write-first yields access
and dirty, and mixed old/new ranges crossing 64 KiB touch both mapped regions.
The original charge packet independently establishes why these helper branches
differ. No 5,000-per-logical-page formula is used.

## Pins, raw evidence and reproduction

`scope-transform.json` pins original and transformed Wasm, method/scope inventory,
scratch geometry and the model. `tool-build.json` and `tool-source-pins.json`
pin the existing producer, its ten committed inputs and checksum/content build
controls. `tool-independent-review.json` verifies all ten current/Git hashes,
reviews rewrite/runtime invariants, and reproduces the exact output using the
immutable native tool. It reports limitations rather than claiming exhaustive
validation of every accepted opcode or host API. DTS preservation follows entry
wrapper placement; this packet does not add a dedicated long-running DTS probe.

`logical-summary.json` is compact; `logical-results.json.gz` contains every
expected/actual label row, input and Counter0 span. `raw-snapshots.tar.gz` contains
the exact compressed query responses, trap/rejection strings and upgrade headers.
The unchanged [independent review](independent-review.json) directly decoded all
69 snapshots and recomputed the 28 normal deltas, cleanup commits and flags.
`boundary-results.json`, `high-results.json` and `copy-results.json` contain the
original body measurements, exact work descriptions, commands and server hashes.
Their exact WAT/build receipts are included. No copied server or Wasm binaries
are required in this packet. `SHA256SUMS` covers all evidence files.

The release-LTO marker API is checked separately with standard WABT output:
two enter/two exit calls and exact marker signatures survive when enabled;
the small disabled fixture has no marker calls, exports or scope metadata.
This is specific API proof, not whole-SDK default-off equivalence. Enabled label
metadata also occupies linear data. `marker-abi-review.json` pins all three
SDK artifacts; app default-off comparison belongs to the integration lane.

The initial 12-column prototype's source/result are preserved as historical
evidence only. The selected runner has one 14-column parser. Intermediate host
oracle and KEEP-option failures are listed in `attempts.json`; no invalid module
was silently substituted.

Run from the repository, using fresh output directories and the existing tool:

```
python3 rrt/research/experiments/page-profile-calibration/generate.py --profile-scratch --output=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-fixture
/srv/shared/code/icrustmem/rrt/tmp/page-profile/tool-final/cdk-rsx-page-profiler instrument /srv/shared/code/icrustmem/rrt/tmp/page-profile/new-fixture/probe.wasm /srv/shared/code/icrustmem/rrt/tmp/page-profile/new-fixture/profile.wasm /srv/shared/code/icrustmem/rrt/tmp/page-profile/new-fixture/profile.json
RRT_PIC_STATE_DIR=/srv/shared/code/icrustmem/rrt/tmp/pic bun rrt/research/experiments/page-profile-calibration/logical.mjs --repository=/srv/shared/code/icrustmem --artifact=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-fixture/profile.wasm --original=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-fixture/probe.wasm --pocket-ic=/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic --output=/srv/shared/code/icrustmem/rrt/tmp/page-profile/new-logical-run
```

The fixture uses standard WABT 1.0.36 and the existing PocketIC JS session/client.
No Cargo build, new client, IC runtime fork, server pin change or sibling write
was needed by this calibration lane. All successful sessions reaped their servers.
