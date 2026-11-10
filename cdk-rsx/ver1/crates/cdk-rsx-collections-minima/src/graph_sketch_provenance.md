# External graph sketch implementation provenance

Reviewed 2026-10-21 against Bender, Farach-Colton, Jacob, Komlós, Tench and West,
[The Case for External Graph Sketching, arXiv:2504.17563v1](https://arxiv.org/html/2504.17563v1).
Its concrete model and mechanisms appear in sections 2, 4.1–4.3 and 5, including
the vertex-based definition, endpoint copies, contiguous vertex groups, durable
update buffers, geometric row/column sparsity and sketch extraction. The arXiv
version is CC BY 4.0. This implementation is independently authored from those
algorithmic descriptions; no source code, text, images or paper archive is
redistributed.

The cited prerequisite, Ahn, Guha and McGregor,
[Analyzing Graph Structure via Linear Measurements](https://people.cs.umass.edu/~mcgregor/papers/12-dynamic.pdf),
sections 2–3, was also reviewed. It motivates composable neighborhood/cut
sketches and warns that arbitrary adaptive reuse of randomness does not preserve
independent sample guarantees. No source from that paper is copied.

## Concrete supported variant

`ExternalGraphSketch` is a buffered GF(2) cutset-sampling instance of the
paper's vertex-based externalization. It stores only linear measurements of
incident edges, plus pending endpoint updates; it never stores an adjacency map.

- Universe: 1–4,096 fixed vertex IDs. Edges are simple, undirected, unweighted,
  non-self-loop pairs. Canonical ID is `(min(u,v) << 32) | max(u,v)`.
- Updates: strict insert-absent/delete-present, authorized exactly once by the
  caller's authoritative graph. Both toggle an edge's GF(2) contribution.
  Duplicate insertions/deletions violate this model and cannot be detected by a
  lossy sketch. This is the paper's explicit validity assumption, not an exact
  membership API. Bounds and structural endpoint validity are still checked.
- Measurements: 4 rows × 32 geometric levels per vertex. Each cell stores XOR of
  64-bit edge IDs and XOR of a separately domain-seeded 64-bit checksum. Every
  edge contributes at level zero and at subsequent levels through the number of
  trailing zero bits in its row hash. All words are little endian.
- Extraction: XOR the selected vertices' measurements. Each internal edge appears
  at both endpoints and cancels, leaving cut edges. Accept only a nonzero edge
  ID with a matching checksum, matching row/level inclusion and exactly one
  endpoint in the requested subset. Output is at most one candidate.
  `NoSample` is inconclusive, never an empty-cut or disconnectedness certificate.
- Seeds use the existing pinned XXH64. This finite practical instance has no
  cryptographic adversary resistance, formal pairwise-independent hash proof,
  uniform-sampling guarantee, or independent-adaptive-query guarantee. A rare
  XOR/checksum collision can produce a spurious candidate. Applications needing
  exact proof must verify the edge against authoritative data.

## External layout and bounded work

Each vertex has a fixed 2,048-byte sketch. Two neighboring vertices share one
aligned 4 KiB group node in a collection that exclusively owns complete 64 KiB
blocks. A second collection owns update buffers: each group reserves a 256-byte
region containing up to sixteen 12-byte endpoint records. Occupancy counts and
flush cursor are inline retained metadata, separate from stable payloads.

A call accepts at most 256 edges, duplicates them into at most 512 endpoint
records, sorts those records by group/vertex and appends contiguous spans to the
corresponding durable buffers. A full group buffer is applied by reading its
occupied span and the corresponding 4 KiB sketch node, then writing that node
once. Pending tails drain with an explicit cursor visiting at most 128 groups
per call. No update or query interleaves an unfinished drain. The cursor and
pending records survive provider reopen without reapplying committed prefixes.

Queries accept strictly sorted subsets of at most the configured 4,096 vertices.
Each selected group is read once: 2 KiB for one vertex, 4 KiB for both. Scratch is
2 KiB of XOR accumulators plus the borrowed 4 KiB workspace. Update grouping
scratch is at most 512 16-byte entries (8 KiB), plus a 192-byte flush buffer and
the same workspace. No transient allocation is retained. The descriptor is
move-only NyxusData owning two Collection descriptors and inline scalar/array
configuration and progress; it belongs beside the shared Root in private rooted
Nyxus Data, never across a live provider/workspace loan.

At the maximum configured universe the payload ceiling is 8 MiB sketches plus
512 KiB buffers, rounded to complete owner blocks; allocator directories and
retained descriptor metadata are additional. Payload allocation is lazy but
extends a bounded configured prefix, so the first high-ID update/flush can
initialize that capacity. Each configured nonempty owner costs at least 64 KiB.
The inline maximum-group occupancy array costs 2,048 bytes per descriptor.
Backend mutation failures trap and rely on IC rollback. Native tests discard
aborted images; there is no undo journal. One hundred twenty-eight populated
flush groups mean up to 512 KiB of sketch writes, excluding allocation zeroing.

The implementation uses bounded online sorting/routing, not the paper's full
external permutation/sort machinery over an O(V polylog V)-update disk batch.
It therefore does not claim the paper's asymptotic optimal I/O bounds. Full
Boruvka connected-component extraction, independent sketches per round, batched
union-find, redundant merge elimination, k-connectivity, MST, bipartiteness,
minimum cuts and sparsification are outside this primitive's scope.

## Validation and measurement limits

Native tests compare every vertex cell to an independent strict edge-set model,
validate recovered candidates against real crossing edges, test cancellation,
deletions, scalar/grouped equivalence, occupied-buffer recovery after provider
reopen, ownership/input/capacity rejection, Drop and mutation-fault trapping.
A provider log checks one actual bounding read span per selected group.
Traffic counters report copy/access counts excluding allocator initialization;
they are not IC instructions or charges. Repeated reads of a physical 4 KiB
region can lose first-read eligibility; eligibility resets every execution.
Actual wasm64 install/KEEP/rollback and complete endpoint costs belong to the
integrated fixture and cannot be inferred from these native tests.
