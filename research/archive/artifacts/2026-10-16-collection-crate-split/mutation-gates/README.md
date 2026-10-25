# Collection crate split: mutation gates

This fixture compares the pre-split accepted Store with the collection-crate
split, using the same rooted application, operation trace, method boundaries and
expanded 512-step gate runner. Both retained and stable placements run. The only
application changes are its collection dependency and import. The app still
attaches opaque workload memory to one root and uses generated scoped bindings.

The immutable before Wasms and build provenance live in `../baseline/mutation-gates/`.
Their source is matched to commit `dac7bd2`; the enclosing baseline records the
match. The exact existing runner is copied to `runner.bin`; `runner-origin.json`
identifies its binary and source. The new fixture is intentionally a qualification
fixture, not a separate supported application or alternative Store implementation.
No earlier evidence is edited.

Build the new canister only after production freeze and with the coordinated
heavy-build gate:

```sh
./build.sh split /srv/shared/code/icrustmem
./run.sh /absolute/path/to/pocket-ic-server
```

The runner probes 512 Map insert and sequence push prefixes, in 128-operation
batches, and 128 pop prefixes. Sequence discovery extends to 2,048 only if needed
to find positive backing growth. It then measures the union of discovered logical
prefixes on every binary, plus drained reuse and 32 pop/push rotations. Every
binary must execute a measured positive sequence backing-growth gate. Each gate
uses three snapshot-restored trials. Snapshot restore does not establish host
physical-page coldness.

The source-body interval includes normal scoped access and finalization; the
inner interval includes the service method. Candid decoding/reply, statistics and
verification are excluded. Sequence contents are checked completely after every
measurement. Map setup checks all 100,000 entries; each mutation checks cardinality,
the new entry and eight spread baseline keys.

`verify-inputs.py` checks all archived build hashes before/after the run, requires
the exact existing runner, and proves fixture parity after normalizing only the
two approved import/dependency edits. The build fingerprints source, contracts,
locks, and compiler-included package README files before and after compilation.
The new lockfile must preserve all 269 baseline registry package versions and
checksums; only local crate dependency wiring may change.
`comparison.md` is generated from raw results; complete instruction intervals,
Store counters, capacity counters, discovery traces and gate origins remain in
JSON. Net allocation deltas do not measure allocation traffic, and backing slab
growth is separate from IC memory capacity growth.

Completed: 84 verified calls, 14 before/after placement/gate groups. Every
sequence gate has exactly unchanged body and inner instructions. Map insert gates
improve by 314–461 instructions (under 0.04%). All allocation/capacity deltas are
identical. The actual backing-growth gate adds 4,096 bytes at length 400→401 in
both placements, with no IC capacity increase. All 14 fresh baseline summaries
exactly reproduce the corresponding accepted results. `audit-results.py` verifies
those claims; `audit-compiler-inputs.py` verifies 72 local compiler dependencies
against the unchanged build fingerprint. See `comparison.md` for every row.

`failed-setup-1/` preserves an initial pre-compilation provenance-path error: a
README lookup used the former management crate name. The fresh retry corrected
only that path; no application or workload source changed.
