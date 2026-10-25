The Candid cleanup preserves the original native Wire forum's ordinary execution
costs. Both actual PocketIC runs pass: all 25 operation phases, the five-call mixed
interaction, their response digests, and same-code KEEP. Across Small and Large,
all **3,456 ordinary execution vectors match exactly**, including full guest
instructions, page fees, accessed/dirty page counts, completion and state disposition.
The [compact receipt](performance.json) contains every phase and raw-trace proof.

| Original workload | Replicated instructions, both artifacts | Query instructions, both artifacts | Ordinary instruction delta | KEEP instruction delta |
| --- | ---: | ---: | ---: | ---: |
| Small | 1,537,985,177 | 682,584,636 | 0 | +180 |
| Large | 2,309,978,006 | 1,110,064,753 | 0 | +180 |

The totals include the mixed interaction and exclude population, warmup and
observer management calls. Each fixture contains 1,728 ordinary executions:
64 samples per phase, 32 for dashboard, and 32 mixed interactions of five public
calls. Replicated and executed-query totals remain separate; included page fees
are not added again. Raw cycle debits are separate diagnostics. All windows have
the expected execution count, complete instruction and memory counters, and no
aborted attempts, truncation, dropped records or query-cache substitutions.

KEEP preserves the same full business state and selected post in both fixtures.
Small rises from 25,849,030 to 25,849,210 upgrade instructions; Large from
25,900,772 to 25,900,952. The measured difference is +52 in pre-upgrade and +128
in post-upgrade, with unchanged page fees and accessed/dirty page counts. This is
cold lifecycle cost. Ordinary business operations have no measured increase.

Wasm and stable-memory capacities match at install, after population, before
KEEP and after KEEP. Small stays at 16,842,752 Wasm bytes; Large reaches
120,258,560 after population and 120,586,240 before/after KEEP. Stable memory is
zero. These are allocated capacities, not live object sizes. The prepared Wasm
file grows from 563,079 to 564,051 bytes (+972); the deployed gzip and IC's
`wasm_binary_size` accounting grow from 122,319 to 122,545 (+226). Other recorded
memory metrics are unchanged; total IC memory accounting consequently adds 226
bytes.

The candidate uses MAIN SDK commit
`e3a3429137673a984748128f2b0c79087bb7465c` and the byte-identical original
`round1-snapshot/rsx/app/src` business source. Only the copied manifest's four SDK
paths change. The app's complete 64-package metadata contains no Candid package.
Its Wire descriptor is identical to the control:
`14d6e01ba4682849a012d8f0f8db97085025532d9ac4d39effe9c27d1b9f0ba5`.
The original host scenarios, population and measurement helpers are imported
from the frozen snapshot; the recorded runner changes only moved imports,
artifact paths and before/after source guards.

The candidate prepared Wasm is
`7364c44a8e8c60072129f7b5bb1986e494bb0ba25e8c746f29494025c102dd69`;
the reused control is
`7e88568776490cbce1d26cfd9e54586b55ee90a78608c685bab4c7455f92e02f`.
The original [Small control](../../benchmarks/forum/evidence/2026-10-21/results/rsx-benchmark-small-01/result.json)
and [Large control](../../benchmarks/forum/evidence/2026-10-21/results/rsx-benchmark-large-01/result.json)
were preserved before the separate heavy-endpoint extension. That extension is
outside this matched protection pair.

The canonical MAIN builder completed in 8.67 seconds with the pinned
nightly-2026-10-15 compiler, normal wasm64 release flags, locked offline metadata,
checksum/content fingerprints and a private target copied from existing release
caches. It prepared and checked the current native-derived Wire descriptor and
archived the exact build sources. All 412 guarded source/artifact/host inputs
match before and after both actual runs. The comparison independently checks
raw gzip and decompressed hashes, installed module hashes, instruction values and
accessed/dirty page ranges against the per-execution receipts.

Each run owns a new auto-port server and instance using exact PocketIC binary
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`,
pic-js 0.16.1, ordinary application-subnet limits and DTS. Both owned servers and
instances are shut down, and their temporary state is removed. Logs, artifacts,
source archives, receipts and bounded memory traces remain in
[the private qualification directory](../../../playground/forum-comparison-20261021/measurement/candid-protection/).
The build target is released; no other target or shared viewer was modified.

Wall latencies are preserved per operation in the receipt. For the mixed
five-call interaction, control → candidate p50/p95 is 200.47/210.35 →
171.28/176.43 ms for Small and 205.27/212.14 → 185.97/201.07 ms for Large.
Runs were made at different times on a shared host while other forum benchmarks
could run. These descriptive timings do not establish a speedup from the cleanup.

This check protects ordinary native Wire execution and records its cold KEEP
cost for the shutdown-only runtime change. The separate SDK lifecycle evidence
establishes Candid cleanup behavior. No new Heavy16 qualification or Candid
encoding throughput claim is made, and no additional benchmark was run after
the matched pair passed.
