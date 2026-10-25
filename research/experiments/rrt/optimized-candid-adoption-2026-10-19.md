# Adopt the optimized public Candid codec

The selected implementation packages the optimized codec as active SDK crates,
with direct dependencies throughout the canisters, RRT and HRRT. It keeps the
public Candid format and leaves internal Wire messages unchanged. Applications
need no patch tables. The [Candid guide](../../ver1/docs/candid.md) explains the
static-schema contract and matching management types.

Production runtime source is `553d134dc262f2ca9f4c1a4b7ef603a37982fbad`.
Host-only follow-up `37f67faf` makes qualification runners select their source root
at execution time; it does not change the canisters. The codec algorithms match
archived optimization `ee0667f9` with required edition-2024 syntax edits. This is
fresh qualification of the production packages, not relabeling the earlier
[historical HRRT candidate](hrrt-optimized-candid-heavy16-2026-10-19.md).

## Complete heavy workload

Same 16-canister topology, 1,000 admitted roots/s over thirty 600 ms arrival
rounds, 500M turn budget and identical batch/concurrency/callback settings. Each
run completes 19,200 workflows, 594,000 visits, 202,800 task attempts, 180,000
endpoint deliveries, 27,600 blocks and 360,000 Wire frames. All 1,024 block
checks pass and all sixteen certified tips reach 1,724 after the normal tail.
There are no traps or remaining domain/transport work.

| Complete workload | Previous codec | Optimized codec | Change |
|---|---:|---:|---:|
| HRRT metered instructions | 185,574,923,298 | 158,386,064,097 | −14.65% |
| HRRT ordinary cycles | 554,473,040,958 | 502,226,541,408 | −9.42% |
| HRRT completion, simulated seconds | 32.4 | 31.8 | −1 round |
| HRRT p50 / p95 / maximum latency, seconds | 6.0 / 16.2 / 24.0 | 4.8 / 14.4 / 22.8 | Improved |
| HRRT post-tail administrative logical Wasm snapshot, fleet bytes | 277,938,176 | 239,468,544 | −13.84% |
| RRT metered instructions, including publication tail | 534,809,567,869 | 531,854,008,571 | −0.55% |
| RRT ordinary cycles, including tail | 1,257,442,104,838 | 1,252,184,855,820 | −0.42% |
| RRT completion including publication, simulated seconds | 51.6 | 52.8 | +2 rounds |
| RRT p50 / p95 / maximum latency, seconds | 32.4 / 44.4 / 47.4 | 32.4 / 45.0 / 48.0 | Mixed |

The RRT result is an instruction saving with a completion-time regression;
it is not a throughput improvement. HRRT improves to 5,660 endpoint deliveries/s
and 868 blocks/s. Matched Motoko remains faster in completion at 30 seconds,
6,000 deliveries/s and 920 blocks/s, while using 202.445B instructions versus
HRRT's 158.386B. HRRT still has no persistence or supported upgrades. These
PocketIC rates are simulated workload measurements, not mainnet predictions.

Instruction totals include successful returning Wasm entries, generated wrappers,
allocation/drop, memory-tracking charges and the small observer overhead. They
exclude query calls, uncommitted traps and replica-only scheduling work. Cycles
come from ordinary canisters separately. Logical memory is committed IC capacity,
not live bytes or host RSS. HRRT ordinary/observer placement matches; RRT has a
one-round primary observation difference (86 versus 87), different packing and
a 2/1-round publication tail, so exact RRT scheduling parity is not claimed.

HRRT public `start` falls by 32.489B instructions, while receive and outgoing
callbacks increase by 3.707B and 1.690B respectively. The net improvement is
27.189B. Header reuse, static metadata, allocation history and resulting batch
packing all participate; this experiment does not isolate one cache's cost.

## Populated ordinary applications

Fresh control `d651b13d` is current-main `06288b1f` with only its stale lockfile
resolved to already-declared Wire dependencies. Candidate is `37f67faf`, whose
canister sources equal `553d134d`. Both use the same application operations,
measurement protocol, compiler and PocketIC. The independent upstream stable
control retains registry Candid. No old application artifact is substituted.

Each side passes 96 measured intervals / 856 updates over sizes 100 and
100,000. Actions, replies and inspected state match exactly. At size 100 the
original and observed artifacts also match outcomes, state and memory. All
four observer artifacts preserve original instruction bodies and memory/data
sections. This is one trial per case, not a repeatability distribution.

At the larger size there are **210,000 records across three maps**: 100,000
accounts, 100,000 inventory items and 10,000 receipts. Each row below averages
32 separate calls with different inputs, including every call. Population is
committed beforehand; one no-op precedes the sequence and is not subtracted.

| Backend | Operation | Previous instructions/call | Optimized instructions/call | Change |
|---|---|---:|---:|---:|
| rsx-retained | transfer | 2,000,675.22 | 1,907,958.81 | -4.63% |
| rsx-retained | checkout | 2,854,854.09 | 2,746,915.88 | -3.78% |
| rsx-retained | preview | 1,922,714.28 | 1,837,868.03 | -4.41% |
| rsx-stable | transfer | 2,191,562.84 | 2,098,846.44 | -4.23% |
| rsx-stable | checkout | 3,149,244.34 | 3,041,306.12 | -3.43% |
| rsx-stable | preview | 847,259.72 | 762,413.47 | -10.01% |
| rsx-heap | transfer | 1,706,298.38 | 1,613,581.97 | -5.43% |
| rsx-heap | checkout | 2,526,277.28 | 2,418,339.06 | -4.27% |
| rsx-heap | preview | 2,016,800.94 | 1,931,954.69 | -4.21% |

Across all measured intervals, summed instructions change −5.40% for retained,
−5.51% for stable and −6.11% for ordinary heap. No RSX row regresses. Upstream
stable is instruction-for-instruction identical in all rows. These sums describe
this matrix's weighting; they are not a universal application speedup.

## Safety and evidence

Differential native tests compare bytes and values to published Candid, including
recursive records, primitive vectors, big integers, optional subtyping, changing
values under cached headers, nested user deserialization, stricter limits,
malformed/trailing input and ownership after the input buffer is dropped.
Management types and a standalone SDK consumer use the same trait identity
without patches. Full locked offline metadata resolves for affected native and
wasm64 workspaces; independent upstream benchmark Wasm remains wasm32.

Actual codec lifetime and upgrade qualification is recorded in the accompanying
[production evidence](qualification/optimized-candid-production-2026-10-19/README.md).
Source guards, fresh interfaces, artifact hashes and independent review identify
the exact tested binaries. The existing codec allocation/KEEP fixture checks
suspension, compact exhaustion and fallback, query discard, trap rollback,
reallocation and changed-binary upgrade. It does not claim arbitrary heap
persistence or a rerun of every Store/collection API test. The KEEP upgrade occurs
after suspended work completes; this does not preserve an active future across
upgrade.

The full workspace formatting check remains unsuccessful: seventeen new copied
codec/test files differ from workspace formatting, as do fifteen pre-existing
Store/Collections files. The audited codec source keeps its recorded formatting;
no unrelated formatting sweep was mixed into runtime qualification. This is not
a claim that the full workspace check passed.

Both application runs completed before a report-only containment assertion
rejected their external evidence directories. The reporting helper was corrected
to separate source authority from evidence location, preserving every source,
artifact, counter and business-state assertion. The canisters were not rerun to
replace those measurements; the original reporting failures remain in the logs.

The shared codec is selected for the substantial HRRT and general application
benefits, with the small persistent-RRT completion regression retained above.
Other allocator, coordinated-scheduling and borrowed-receive candidates remain
separate experiments and are not included in these figures.
