# Native Nyxus graph: three measured optimization rounds

The native relationship graph uses the Nyxus allocator directly, without stable
encodings, a Minima provider, or a Store object for each vertex. The
[graph guide](../../../docs/graphs.md) owns current API guidance; the
[dated report](../../benchmarks/graphs/nyxus-2026-10-23.md) contains per-function
instructions, heap regions, population tradeoffs and qualification limits.

Baseline B-tree adjacency, contiguous native buffers, dense visited bits/level
frontiers, and grouped sequential batches were measured as separate frozen
versions. Runtime final source is `cb126fbc`; `a8cdef7e` only clarifies its README.
All twelve steady lanes improve over baseline. Ingestion and the final hub mixed
regression relative to round two remain visible; no universal optimum is claimed.
See [research and failures](notes.md), [source paths](source-files.txt) and the
machine-readable [summary](summary.json).

The [publication packet](evidence/nyxus-evidence-publication-20261023.tar.gz)
contains canonical artifacts, exact source archives, host/raw measurements,
profiles, lifecycle checks and independent audits. Its
[verification receipt](evidence/nyxus-evidence-publication-20261023.json) records
all retained entries and nine explicit cached-server omissions. Extract it and
run `verify-publication.py`. Its `PUBLICATION.md` explains dependencies: the
runtime is not self-contained. Supply PocketIC SHA-256
`360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67`;
no copied server executable or temporary runtime cache belongs in this packet.

The source packet preserves primary Terrace, STINGER, DHB and GraphOne references.
These informed engineering adaptations; their algorithms, concurrency guarantees
and published throughput are not claimed as implemented or measured here.

A separate working-tree native qualification snapshots the unrelated Main SDK
edits without committing or reverting them. Its evidence belongs with the
combined graph experiment. IC results here remain tied to their frozen source.
