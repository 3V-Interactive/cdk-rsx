# Kernel preparation and lifecycle qualification

27 October 2026. This implements the selected work from the
[allocator and Store audit](../2026-10-27-kernel-freeze-audit/README.md), then
qualifies the changed boundaries with native tests and populated canisters.
Matched Heavy16 performance qualification is still pending at this checkpoint.

## Source boundary

The integrated SDK runtime is `d922af8d8aad1ff5804c817b76c5a7361ab92fdf`;
`08da23dd83e3993835de2a9ec5d0d539277852a4` adds current SDK documentation only.
The parent runtime change is wrapper removal at
`f90b228eba1a33effbd6b37a6f408f963c849d5f`.
The separate lifecycle fixtures are composition `6db5a9a5`, Shop directory gate
`d67d551e`, explicit saved-slot presence correction `c6678838`, and dependency
lock `84f19dd4`. Unrelated crypto work was preserved and is outside this result.

The root build owner used the pinned compiler, canonical prepared artifacts,
fresh receipts and one owner per build/cache. Actual canister gates used the
frozen PocketIC binary with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The Heavy16 inputs remain separately pinned to parent `f90b228e` and SDK
`d922af8`; fixture qualification uses the SDK documentation successor `08da23d`.

## Implemented changes

- **RRts provider wrappers:** deleted 920 lines of profiling wrappers, feature
  plumbing and wrapper-only tests. Normal construction binds the exclusive
  provider directly to Arena and Store. Ordinary instruction scopes and external
  PocketIC profiling remain.
- **Store vacancies:** a persisted free head and links in vacant pointer words
  replace the live-prefix search. Selecting a vacancy is constant work;
  appending retains Vec growth costs. Global generation exhaustion precedes
  mutation, and stale bindings, conversion epochs and attachment ownership keep
  their checks. Directory high-water capacity is retained.
- **Minima growth:** the Hylix virtual image and collections share bulk page
  acquisition. It preflights consumed free generations and the fresh extent,
  reserves retained destinations, then grows once for the missing fresh blocks.
  Reused pages are cleared before admission; existing virtual mappings remain
  fixed and satisfied growth requests avoid the physical provider loan.
- **Hylix reuse:** `RSXBUF02` uses protected 64-byte descriptors in permanent
  metadata islands. The 16-byte Block keeps its offset and packs a descriptor
  address in 16-byte units into the high 40 generation bits, with a nonwrapping
  24-bit local counter. Generations are opaque, without global temporal ordering.
  Final slab release invalidates canonical authority before bytes can change
  class. Free extents split and adjacent extents coalesce within metadata
  boundaries; releasing a free tail can retreat the logical frontier.
- **Finalization:** the central Hylix frame boundary traps when provider
  finalization fails after callback execution. Retained ownership and stable
  publication therefore share IC rollback. Ordinary business errors still
  finalize; pre-entry provider rejection can remain recoverable.

Hylix can now reuse fully empty capacity across classes instead of retaining
every class peak. Live slabs and protected metadata still fragment space, and a
request needs a suitable contiguous extent. Resize within capacity keeps its
span; neither physical stable memory nor Minima's virtual-page map shrinks.
Protected metadata consumes space and can add a cold segment read; the transient
last-descriptor cache avoids repeated loads and decoding for that descriptor.
The byte cache also holds metadata. These costs require matched workload
measurement; this record claims no instruction, latency or memory improvement.

## Completed qualification

| Cohort | Result |
| --- | --- |
| Full SDK native workspace | 1,001 passed; 10 ignored |
| RRT native workspace | 275 passed |
| RRts native workspace | 264 passed |
| Fixture native workspace | 15 passed |
| Actual composed Minima + Hylix lifecycle | PASS, 8 checks |
| Actual Hylix lifecycle | PASS, 10 checks |
| Actual Store directory/Shop lifecycle | PASS, 5 checks |
| Actual Fourcans lifecycle | RRT and RRts PASS, 5 checks each |

The composed gate covers shared authority/mappings, populated KEEP, exact stable
image/query purity, reuse, stale slot rejection, update rollback and late restore
rollback. Hylix also covers nested ownership, codec/contract rejection and
owner-local conversion. The Shop gate checks committed module retirement,
survivors and refill through public business keys across repeated KEEP; it does
not observe opaque directory indices and marks intentional update-trap rollback
NOT_RUN because that API has no trap endpoint. Fourcans checks drained KEEP,
preserved history/replay state, fresh work and pending-work upgrade rejection.

The sparse native tests near 500 GiB exercise full-width address arithmetic,
reuse and reopen against a sparse provider model. Actual IC tests use bounded
populated workloads; they do not allocate or qualify 500 GiB on the IC.

## Failed attempts retained

- Initial Hylix exact-read assertions omitted the new cold descriptor access.
  The corrected fixtures account for metadata separately while preserving warm
  no-read, exact payload, stale-identity and rollback assertions.
- The first composition fixture persisted `Option<SlotId>` without an admitted
  native enum representation. Compilation rejected it. `c6678838` uses explicit
  presence flags and valid SlotId fields; no SDK admission rule was weakened.
- Initial Fourcans lifecycle launches lacked their output parent directories.
  Those infrastructure failures were corrected before the passing reruns; they
  were not product failures.

Working notes and first/final native logs remain under
`playground/kernel-prep-20261027/`. Canonical build and Fourcans launch logs are
under `/dev/shm/newstack-kernel-prep-20261027/`; the composed, Hylix and Shop
`result.json` receipts are under `tests/tmp/kernel-prep-20261027/`.
Earlier audit evidence and its failure probes remain unchanged.

Heavy16 qualification and its benchmark report remain pending. Production
freeze, general allocator/Store-directory/native-image migration and
cross-compiler conversion are not implemented. This replaces development
formats without legacy readers; same-candidate KEEP does not establish an
upgrade path from an older SDK kernel.
