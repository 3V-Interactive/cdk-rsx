# One-GiB runtime heap

The production wasm64 profile now reserves a 1 GiB address span for ordinary
Rust allocations. Retained Store data starts at 1026 MiB; stable storage keeps
its separate address space. This changes the platform's physical format to 2
and requires a fresh installation of this unreleased prototype.

## Layout and allocation

| Range | Use |
|---|---|
| 0–2 MiB | Stack, statics and runtime ownership roots |
| 2 MiB–2 MiB + 32 KiB | Reusable codec allocation arena |
| 2 MiB + 32 KiB–16 MiB | Lower general heap |
| 16 MiB–16 MiB + 64 bytes | Fixed retained bootstrap, excluded from allocation |
| 16 MiB + 64 bytes–1026 MiB | Upper general heap, initialized on first use |
| 1026 MiB–6 GiB | Retained Store data, subject to the canister memory setting |

General requests try the lower arena first. Its boundaries and free-end policy
match the preceding 14 MiB profile. The upper arena uses the same allocator;
there is no second allocation policy or legacy implementation. Free and realloc
route by allocation origin. Realloc can move a live allocation between arenas,
preserves its bytes and leaves it intact on failure. Size-class bitmaps now cover
the larger extents while offsets and block sizes remain checked 32-bit values.

The span includes the codec partition, bootstrap and allocator metadata, so it
is not a promise of 1 GiB of simultaneous payload or one 1 GiB allocation. The
largest initial general extent is just under 1010 MiB before class rounding.

With the 6 GiB profile limit, retained capacity is 5118 MiB. The IC's default
3 GiB canister memory setting instead leaves 2046 MiB above the retained base;
applications needing more must raise that setting. Moving the retained base
adds 1010 MiB to reported linear capacity and memory accounting compared with
the old profile, even when most runtime pages remain untouched. It does not
eagerly initialize that much payload or imply that many live objects.

## Startup and upgrades

Startup validates the fixed bootstrap before resetting any runtime bytes. It
clears only the 2 MiB stack/static range, replays initialized data and rebuilds
allocator ownership. The old runtime heap becomes unreachable; its payload is
not scanned or cleared. Ordinary zeroed allocations still explicitly initialize
their contents. This is an ownership reset, not secure erasure.

The root graph in retained/stable storage survives a supported KEEP upgrade;
ordinary runtime values do not. Their lifetimes across normal calls and async
suspension remain unchanged. A saved image with incompatible geometry is
rejected. The IC can reject a too-small old memory before executing the new
startup guard; a sufficiently large incompatible image reaches our bootstrap
check. Neither rejection is a physical migration mechanism.

## Performance decision

The first experiment represented the bootstrap as a permanently allocated block
inside one general arena. Small allocations then updated a distant successor
tag near 16 MiB. Matched complete-endpoint measurements showed about 160,000
additional instructions in several operations, with a worst increase of 36.34%.
That implementation was removed. Its
[rejected evidence](../2026-10-18-runtime-heap-1g/bench-initial-rejected/README.md)
remains separate from the selected split allocator.

The [final matched matrix](../2026-10-18-runtime-heap-1g/bench-split/README.md)
contains 432 measured intervals, 3,852 updates and
144 aggregated comparison rows, over sizes 100, 10,000 and 100,000, four storage
controls and three trials. All action results and inspected states match. The
summed complete-endpoint instructions across all measured calls change by **+0.00694%**; the
largest individual increase is **+0.0300%**, or 344 instructions. Upstream stable
control counts are unchanged. These are measured instruction costs, not cycle
debits or a guarantee for every allocation history.

At 100,000 primary records (210,000 across the three application maps):

| Mean complete endpoint instructions | RSX retained | RSX stable | Rust heap |
|---|---:|---:|---:|
| Transfer | 1,822,826 | 2,204,754 | 1,704,423 |
| Three-item checkout | 2,410,221 | 3,167,954 | 2,526,949 |
| Preview | 1,681,160 | 848,157 | 2,177,006 |

The [complete dated report](../../archive/benchmarks/reports/bench-2026-10-18-172544-app-scenarios.md) includes
all four controls, complete endpoint counters, cycle debits and memory metrics. The
selected packet preserves source fingerprints, artifact identities, exact raw
results and the reused baseline's provenance.

## Qualification

The selected source passes the [full native/static check](../2026-10-18-runtime-heap-1g/native-final.json):
1,517 Rust test executions in 275 groups, zero failures and three ignored cases.
Formatting, build tools, contracts, architecture and actual wasm64 authoring
compile probes also pass. Counts include repeated feature configurations.

The [actual PocketIC qualification](../2026-10-18-runtime-heap-1g/qualification.md)
uses three fresh wasm64 artifacts. It populates 100 MiB across committed calls,
holds the allocation through async suspension, forces a move to 120 MiB, verifies
every initialized byte, and checks query discard, trap rollback, free and reuse.
After a changed-binary KEEP upgrade, runtime ownership is empty and a new zeroed
100 MiB allocation overlaps previously dirty bytes and verifies entirely zero.
The saved root survives. A sparse 900 MiB allocation exercises capacity and
bootstrap exclusion without pretending to populate all 900 MiB.

Separate gates cover new-profile retained markers across absolute and relative
4 GiB boundaries, KEEP and continued writes; old-profile IC minimum-memory
rejection; and a sufficiently grown old image rejected by our bootstrap guard.
Both rejected upgrades preserve the old executable, root, live runtime values
and capacity, followed by successful new writes. The codec lifecycle suite also
passes against the new artifacts. This does not qualify a densely populated
1 GiB heap, every collection API workload, or automatic physical migration.

The [IC source review](../2026-10-18-runtime-heap-1g/ic-review.md)
records memory accounting, startup limits, sparse backing and the selected
allocator's invariants against the pinned PocketIC release.
