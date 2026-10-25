# Native descriptor-cache capacity tradeoff

Reducing the fixed cache from 64 to 16 or 32 slots preserves the focused native
checks but loses the hot 64-resource working set. It also does not resolve the
independently reported ordinary-heap IC regressions. These fixed capacities are
diagnostics, not selected runtime changes.

| Working set /touches per scope | Operation | 16-slot time /64 | 32-slot time /64 |
| --- | --- | ---: | ---: |
| 16 /16 | read | 0.998 | 1.005 |
| 16 /16 | edit | 1.004 | 1.012 |
| 32 /32 | read | 5.871 | 1.003 |
| 32 /32 | edit | 1.900 | 1.012 |
| 64 /64 | read | 19.191 | 19.151 |
| 64 /64 | edit | 4.975 | 4.966 |
| 128 /1 | read | 0.992 | 0.977 |
| 1024 /1 | read | 0.985 | 0.986 |

At 64 resources with all touched in each of 100,000 scopes, the smaller caches
miss and decode 6,400,000 times versus 64. Their measured heap allocations are
12,800,005 versus 133, including the existing control-byte cache's downstream
allocation work. With one resource per scope, smaller caches miss 100,000 times
versus 64 and allocate 200,005 times versus 133. The 128/1024 rotating sets miss
on every visit at every capacity and are near parity. Differences near one in
this small shared-host sample do not establish robust speed improvements.

All variants perform identical persistent writes and written bytes in each
matched profile. All 216 fresh processes verify exact metadata/revisions,
reopening and bounded budget-one retirement cleanup. The owner, collision,
cross-storage edge multiplicity, revision/root publication, detach/reattach,
serial reuse and abort/reopen regression file passes two tests at each changed
capacity. The six binaries also pass the harness's owner/lifetime/reuse case.

Source is exactly the SDK's isolated `8da9a436` (16), `39824f07` (32) and
`5388e6d2` (64), with the same current unsafe unique-backing contract. Timing
binaries have no probe/global-allocation instrumentation; separate counter
binaries add only the recorded cfg patch. Each profile uses three timing trials
with rotating capacity order and one separate counter run. Every process starts
fresh, performs 100,000 complete Write/finalization scopes, and excludes setup
and verification from timing. The cache reserves 4,608 /9,216 /18,432 boxed bytes
at 16 /32 /64 slots, plus 8 inline bytes, with alignment 8.

Builds use the pinned compiler, both content-freshness settings, four jobs and
one exclusive native target in `takt-descriptor-capacity`. All variant source and
binary hashes are recorded; the storage source is restored to frozen 64 after
building and after the focused tests. The frozen IC source checkout remains
untouched. No IC build or further fixed-capacity sweep was performed here.

The [producer](experiments/descriptor-cache-capacity/README.md) and
[packet](qualification/descriptor-cache-capacity-native-2026-10-19/receipt.json)
preserve the raw rows, exact medians/counters, source provenance and test logs.
Native nanoseconds and heap bytes do not predict first-region IC charges.
The remaining design question is whether measured constructor demand permits
an allocation-free small initial cache with promotion under real pressure,
while retaining the demonstrated hot-64 benefit.
