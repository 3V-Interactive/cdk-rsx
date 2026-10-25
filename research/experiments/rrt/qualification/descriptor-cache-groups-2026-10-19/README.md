# Grouped descriptor cache: mixed result, held

Runtime candidate `d701f202` keeps the original 64 direct-map indices and
full-key collision behavior. It lazily allocates an eight-pointer directory and
eight-entry groups, using safe `Option` values. The eight-byte Store field and
all changing-state validation, ownership, rollback and reclamation paths stay
unchanged. Source review found no blocker. Seven focused native checks pass.

Allocator-source arithmetic gives 2,640 bytes for one group plus its directory,
20,560 for all eight, and 20,480 for the original full cache. These are rounded
allocator extents, not measured addresses. This tests footprint after the prior
occupancy-mask experiment removed initialization stores without fixing cold cost.

The same four N100 API cohorts remove the material population regressions:

| Population | No-cache control | Grouped cache | Change |
|---|---:|---:|---:|
| Cell retained | 1,040,121 | 1,039,716 | −0.03894% |
| Cell stable | 1,194,820 | 1,194,377 | −0.03708% |
| Blob retained | 1,240,306 | 1,239,604 | −0.05660% |
| Blob stable | 1,225,295 | 1,224,655 | −0.05223% |

Across 62 cases: 63,810,118 → 63,649,373 complete endpoint instructions
(−0.25191%). Nineteen cases increase; the worst is +0.01838%. Every output,
aggregate memory row, 124 step-memory boundaries, DID and observer oracle
matches. The four workers finish with source/artifact guards and cleanup
verified. The existing full `f1a1804f` control is reused unchanged.

The following populated application gate prevents adoption:

| Backend, 24 rows each | Sum of mean instructions | Best case | Worst case |
|---|---:|---:|---:|
| Retained | −0.52664% | −1.58107% | −0.02267% |
| Stable | −0.67084% | −1.54957% | −0.02514% |
| Heap | +0.03780% | −3.77116% | +12.16594% |
| Upstream stable | exactly unchanged | 0% | 0% |

All 96 rows, 288 intervals and 2,568 calls preserve exact actions, outcomes,
inspections and memory. At N100, heap preview available/missing each gains
80,449 instructions per call; the distributed preview gains the same amount on
every call, and the three-call mixed sequence gains 80,449 total. The changes
repeat in all three trials with unchanged noop counters. At N100,000, distributed
transfer gains 80,000 instructions once per 32-call interval. These are direct
whole-endpoint measurements; no noop or tracking-charge subtraction is applied.
Tracking granularity is consistent with the large increments, but address-level
causation is not established. Startup allocation remains under investigation.

Three canonical builds took 22.47/11.03/6.46 seconds; measurement took 19.06
seconds. All 352 frozen inputs remain unchanged, all native-exported DIDs match
the qualified control, and the original typed runner/observer are reused byte
for byte. Content-mode Store/Collections dependencies and derive provenance are
captured. The source changes versus `a44f211a` are the runtime patch in this
folder plus the separately identified host-only runtime-root fix `410c0310`.

The candidate is **held**, not selected. Retained/stable improvements do not
hide the heap regressions. No broad 1,024-case or RRT build follows this gate.
Raw rows, per-trial results, runtime patch, source hashes, commands and artifact
hashes are compactly tracked here. Large raw Wasms and build archives remain
frozen under the ignored paths in `receipt.json`; preserve those before cleanup.
