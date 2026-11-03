# Prototype static reservation

The user explicitly authorizes replacing the prototype memory layout. Do not
add old-profile readers, relocation migrations, compatibility aliases or a
multi-message transition system for this change. Normal application V1/V2
migrations within the new SDK profile remain required and synchronous under DTS.

The old 988 KiB static window is an SDK placement decision, not an IC limit:
statics start at 1,085,440 and the Store/page controls start at 2 MiB. The fixed
4 KiB hot-control area and the 1 MiB +32 KiB stack remain separate.

The selected replacement places the static/control boundary at 16 MiB, giving
roughly 15 MiB for linked constants/globals. This covers the experiment's entire
10 MiB uncompressed module planning budget without forcing applications to use
metadata optimization as the only escape from an incidental memory-map limit.

Move bootstrap from 16 MiB to 30 MiB to preserve its existing 14 MiB displacement
from the Store controls. This preserves the provider's relative free-floor and
protected-run geometry. Stack and hot controls stay at their existing addresses.
Bump the current profile/format coherently and reject old layouts explicitly.

The larger reservation is not free memory: normal initial logical memory rises
from 257 to 481 Wasm pages, an additional 14 MiB. Startup clears actual linked
data, not the whole unused static tail. Check that the new gap is not dirtied or
zeroed, and measure install instructions, warm operation instructions, logical
memory, dirty/access pages, memory growth and cycles separately. Storage rent
for the larger logical heap is distinct from per-operation instruction cost.

Static contents grow when rebuilding/upgrading a module, not during ordinary
record insertion. They can grow inside the reserved interval without dynamic
address checks. Growing beyond it after retained heap allocation would overlap
live objects; supporting that generally requires relocation or indirection.
The prototype deliberately chooses a generous fixed interval rather than such
machinery. Existing metadata reductions remain useful for Wasm size, compiled
graph storage and startup work even with the larger interval.

Qualification passed matched Ashroot populations across all three engines,
same-profile V1/V2 upgrades and rollback, and RRT Heavy16 guest instructions,
simulated latency, completed work and memory accounting. The final RRT host-wall
observation was slower (229.774 to 388.960 seconds); its cause is unresolved, so
host/CPU latency equivalence is not established. See the [final report](README.md)
for exact source identities and coverage. Old-geometry measurements remain
controls, not fresh results for the new profile.
The user explicitly removed RRts from the release gates after its completed
comparison. Its actual results remain preserved, including its regression;
Hylix still participates in the three-engine Ashroot gates.

## Focused IC measurement

The fresh Quickstart probe compares SDK `3606d7f7` with `d1db2f1b` on pinned
PocketIC `6a9a75ad`. App source and public Wire are equal. Twenty insert,
replace, get and remove operations have identical instructions and page-access
and dirty-page charges. The unchanged count query is cached: twenty logical
requests cause one physical query in each arm. Installation changes by −32
instructions and same-layout KEEP by −36; these small differences do not imply
a general speedup.

Logical heap is 16,842,752 versus 31,522,816 bytes, exactly 14 MiB larger.
Neither probe grows its heap. A separate stopped-canister experiment advances
exactly 3,600 seconds and runs 50 fixed-time rounds. Measured storage charges
are 54,173,741 versus 69,800,678 cycles, an additional **15,626,937 cycles for
that measured hour**. Status ingress costs are accounted separately, and both
liquid-plus-reserved cycle ledgers reconcile exactly. These are measurements
for the pinned binary and configuration, not a network price guarantee.

Both successful sessions closed their owned servers and state. The initial
long-socket-path failure and the first rent attempt, which stopped before the
periodic charge, are retained. These focused tests supplement the full corpus
and Heavy16; they do not replace those gates.
