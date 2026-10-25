# CSR unfiltered page completion — 2026-10-23

Scope: `algorithms/ver1/crates/cdk-rsx-collections-minima/{src/graph/csr.rs,tests/graph_algorithms.rs}` only. No retained layout, shared graph API, cursor, runtime or source-policy change.

## Source and qualification

- Starting source: `e2efa69b`, with CSR identical to `56f9a747` (CSR Git blob `5b4c87e1947fe13124c26f929a856c0ad4588b0f`).
- Test-only BEFORE freeze: `7e3d6a5e`. It preserves the old implementation and provider-call assertions; its test Git blob is `89800d599a26f01ec2dd50139eb08e37754e96f6`.
- Candidate: `ec64ec14` (`perf(minima): skip unfiltered CSR page lookahead`), directly following the test-only freeze. Cherry-pick both commits to retain the new regression.
- Native compilation is exclusively owned by `graph_measure_finish`. The source-policy freshness repair must be integrated before accepting new measured artifacts. No Cargo build, cache cleaning or target mutation was performed here.
- At authoring time, the counts below are source-derived expectations asserted by the native regression, not executed measurements. Actual IC instructions, page charges, latency and lifecycle qualification remain pending. A read removed from the native provider trace does not establish an IC speedup.

## Change and proof

For `relation=None`, every edge in the validated vertex range qualifies. After an optional exclusive-anchor seek, `index < end` completely determines `has_more`. The old scan decoded one qualifying lookahead after filling the output; when the filled page ended at an edge-node boundary, that fetched an otherwise unused 4 KiB node.

The candidate returns immediately after an unfiltered output fills, using `index < end`. An unfiltered empty output returns the same predicate after range/seek validation, without a further payload read. Filtered pages retain their real-match lookahead because later edges may belong to another relation. Provider-root, vertex, reverse-index, offset-range and anchor checks still execute before either new return.

The counted fixture has 256 relation-0 edges, 256 relation-1 edges and one relation-2 edge. It exercises 25 cases in each direction by reversing the fixture edges for incoming queries. Every query compares output and `has_more` to the independent edge-list oracle, verifies unused output slots, and counts actual native `Memory::read` calls; writes and grows must remain zero. The existing small-graph arbitrary-anchor matrix and full-scan node-once test remain in place.

| Query (relation,target anchor) | BEFORE provider calls / bytes | Candidate expected calls / bytes |
| --- | ---: | ---: |
| Unfiltered zero output, no anchor | 2 / 4,112 | 1 / 16 |
| Unfiltered first 256 edges | 3 / 8,208 | 2 / 4,112 |
| Unfiltered first 512 edges | 4 / 12,304 | 3 / 8,208 |
| Unfiltered one edge after (0,255) | 4 / 12,304 | 3 / 8,208 |
| Unfiltered 256 edges after (0,256) | 5 / 16,400 | 4 / 12,304 |
| Unfiltered zero output after arbitrary (1,0) | 4 / 12,304 | 4 / 12,304 |
| Exact full 513-edge final page | 4 / 12,304 | 4 / 12,304 |
| One-edge final page after (1,256) | 3 / 8,208 | 3 / 8,208 |
| Empty vertex 511; offset pair crosses 4 KiB boundary | 1 / 16 | 1 / 16 |
| Relation 0, output 256, next node starts relation 1 | 4 / 12,304 | 4 / 12,304 |
| Relation 1, output 256, next node starts relation 2 | 5 / 16,400 | 5 / 16,400 |
| Relation 0, zero output | 3 / 8,208 | 3 / 8,208 |

Every row includes one 16-byte offset-pair call; all other reads are aligned 4 KiB edge nodes. Arbitrary anchored zero-output queries may still fetch multiple nodes in `seek`; only the subsequent lookahead is removed. The new per-edge filled-output condition can affect complete instruction costs even where provider calls are unchanged, so matched actual IC comparison is required before selecting the candidate.

## Static review: further bounded hypotheses, not implemented

1. The directory pair is already read together. A pair crossing a logical 4 KiB node still uses one provider call when it fits its owned 64 KiB block; only a 64 KiB block crossing requires two calls. Splitting normal pairs into scalar reads or fetching whole directory nodes offers no demonstrated reduction.
2. A full scan already fetches each edge node once. `seek` can fetch a candidate node, inspect an earlier node, then reload the candidate because there is one workspace. In this fixture a lower bound at relation 1 reads node 1, node 0, node 1. A changed search order or separate compact node-max directory might remove repeats, but could increase preparation, metadata, reads or scratch elsewhere. Keep the existing representation until independently measured.
3. The lower-bound key for `relation=Some(0), after=None` is the minimum possible key `(0,0)`. Starting directly at the directory's `start` would avoid the maxima-search reads and still require filtered lookahead. This is a concrete independent candidate for another counted test and complete IC comparison, not part of this change.
4. An unfiltered empty output with an anchor only asks whether the range maximum exceeds that anchor; locating the full lower-bound index is unnecessary. One final-node read could replace several seek reads in that special case. It needs its own count/reply test and measured selection; no alternate seek was added here.

No protected user research file was read, hashed or staged, and no viewer/server state was touched.
