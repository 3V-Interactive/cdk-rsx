# Dynamic typed-region lifecycle experiment

The first dynamic typed-region implementation passes ten actual PocketIC lifecycle
checks. This qualifies the tested representation at `51756ba9`, with fixture
`6dfc2a05`. It does not qualify later metadata batching or slab-format changes,
select this implementation for production, or establish a performance improvement.

One root-attached region contains 713 cyclic nodes, a shared target and a
2,097,041-byte chunked Blob. A separate foreign-reference fixture owns two
references to the same Store module. The checks cover:

- Changed-binary KEEP during marking, nonzero sweep and partially completed
  foreign release; collection resumes and finishes.
- Exact foreign reference counts of two, then one across KEEP, then zero with
  denial of the retired child. Release advances at most one occurrence per unit.
- A changed local trace plan with the same ABI and geometry changes the root
  contract. The upgrade rejects it before adoption; the old program remains usable.
- A trap after the root write scope restores rooted contents, public collector
  progress, foreign counts and a marker after free/reuse mutations.
- Read-only queries preserve rooted graph/Blob digests and collector progress.
- Complete collection, local generation reuse, rejection of stale generations,
  and final KEEP with the region attachment intact.

All ten checks pass with 166 explicitly bounded collection calls. Native and Wasm
locked dependency checks pass, the three canonical artifacts have fresh matching
interfaces, and all 350 guarded source inputs remain unchanged. The three builds
take 40.29 host seconds in total; actual IC execution takes 6.12 host seconds.
Two earlier preflight failures were missing local toolchain-cache links and ran
neither Cargo nor an IC test. The independent source/artifact/IC review passes
within the same stated scope.

The trapping entry frees and reallocates a same-sized payload. It proves reuse
and content rollback, **not fresh retained growth inside that entry**. Snapshots
compare public progress, rooted contents with FNV64, and foreign identities and
counts; they are not byte-for-byte comparisons of saved program counters, stacks
or the entire backing image. FNV64 is a noncryptographic equality check. Raw local
and weak-handle probes are trusted fixture infrastructure, not a safe application
API. This is neither a large-memory scaling nor a generational-collector test.

Ignored evidence under `rrt/tmp/perf-round8/region-lifecycle/`:

| Evidence | SHA-256 |
| --- | --- |
| `qualification.json` | `7bc7b241ad4be9f6113154a79f484c85c42a51d9e4bb5e0f05182debd31a7c97` |
| `actual-v1/results.json` | `f79505db4f7a69434fd7f7cba5def3c67b7d439d62b7cd50b8ebddc9b9744ee8` |
| `canonical-v3/manifest.json` | `cfbd39e2b987d03ec08d42a57decadd55a60732c47582a62d07f2bba29cb0c4e` |
| `independent-ic-review.json` | `83cf76d27f8ca048bfac13ca796f12ff544623ec01acb79b181583fa2cf73760` |

The fixture is committed under
`ver1/research/experiments/typed-region-lifecycle` at `6dfc2a05`. The PocketIC binary
is the same pinned release used for the matched heavy workload, SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

See the separate [heavy16 experiment](typed-region-heavy16-2026-10-19.md) for why
the dynamic-region implementation remains unselected despite this lifecycle result.
