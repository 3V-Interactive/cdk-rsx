# SharedCell stable layout experiment

Status: this is the historical isolated-component record. The combined
actual-main implementation is now selected and qualified by fresh canonical
stable/native runs, lifecycle checks and independent audits; see the
[actual-main report](README.md).
The component hashes and dense-baseline measurements below remain historical;
their savings must not be added to the combined result.

Frozen implementation: `28425b560a6ae1c7e7101dad49070f2a9fe96335` plus constructor fix
`fbeb144b49bfa2ad0e9a2d9cc81a0dea8bc17637`, from dense baseline
`259047365d51268f2a37f70466d904b6f6638d48`. Final ordinary artifact:
`b31a0e80d4044195432a85608e896266b2faf50b84dee639951ef1ed964cb2a4`.

`stable::SharedCell<T>` stores a u64 owning-edge count followed by T's exact
positional codec in one stable allocation, with one Block carrier. Takt's private
cell facade uses it for Nodes, parallel results and history, retaining CellLoan
and Store Loan. Immutable Rc values are unchanged. Explicit share adds a counted
edge; snapshots remain uncounted. Nonfinal counter updates may occur during a
payload borrow; final retirement acquires the exclusive full-Block loan before
changing ownership. The constructor drops its input after releasing provider
access. The implementation/codec/allocation recipe enters COLLECTIONS_POLICY,
which the typed workflow contract explicitly pins. Fresh installation replaces
the prototype layout; there is no compatibility reader or conversion chain.

This removes one stable allocation and the cold outer Cell-descriptor read and
Box allocation. Both old allocations might already share one cached 4-KiB fill;
no physical stable-read saving is inferred.

| Complete measurement | Dense control | SharedCell |
| --- | ---: | ---: |
| Small64 instructions / rounds | 2,004,780,470 / 13 | 1,987,920,119 / 13 |
| Heavy16 instructions / rounds | 653,114,199,925 / 105 | 644,198,198,701 / 105 |
| Admission p50 / p95 / max, seconds | 43.8 / 55.2 / 58.2 | 44.4 / 55.2 / 58.2 |
| Receipt p50 / p95 / max, seconds | 45.0 / 56.4 / 58.8 | 45.6 / 55.8 / 58.8 |
| Heavy16 physical calls | 3,218 | 3,169 |
| Fleet grown heap bytes | 269,484,032 | 269,484,032 |
| Fleet grown stable bytes | 295,043,072 | 291,962,880 |

Heavy16 instructions fall **1.36515%** (8,916,001,224); stable growth falls
3,080,192 bytes. Median latency rises 0.6 seconds in both vectors; receipt p95
falls 0.6 seconds. This is an instruction improvement with mixed latency, not an
overall latency improvement. Complete totals include 104 primary rounds plus
one maintenance round: six extra executions and 5,660,170 instructions.
Exported heap fees fall 608,560,000; the remainder falls 8,307,441,224 and still
contains stable API and other metered costs. Small latency/calls/memory match.

Settings and work match: 18,000 root requests, 1,200 child workflows, 594,000
steps, 202,800 attempts, 180,000 endpoints, 360,000 frames and 27,600 dispatches;
1,024 canonical block samples checked. No rejection, trap or reoffered frame.
Both source/runtime audits pass, including 47,252 raw rows and 672 launch pins.
All five same-artifact lifecycle checks pass: heavy graph/typed blocks, drained
KEEP preservation, fresh heavy work after KEEP, atomic pending-work rejection,
and completion of the original wait followed by successful KEEP. Lifecycle
retains 673 unchanged input/output/host pins. Its external runner differs from
the frozen five-check fixture only by an explicit evidence-root containment
option, preserving worktree-selected source and every check.

The precursor passes Collections 69 tests/docs, RRts 187 tests/docs and 19
standalone Takt tests, plus both intended compile failures. Final constructor
fix reruns nine focused cases, four Collections unit cases and 19 standalone
Takt cases. Coverage includes the one-allocation byte recipe/logical read,
refcounts under readers/writer, rejected final retirement, overflow/zero counts,
stale generations, reopen, complete host rollback, provider-pin ordering,
constructor Drop and Global loan backing cleanup. Independent source and IC
reviews pass through final fbeb144b. Canonical final build took 122.14 seconds,
uses pinned compiler/checksum freshness/full locked offline metadata, features
`[]`, and matches the public Wire reference.

Evidence root: `/srv/shared/code/icrustmem/rrt/tmp/stable-round5/shared-cell/`.
Use `comparison.json`, `review-and-fixed-native.json`, `build-fixed/manifest.json`,
`heavy16-api42653/heavy16-audit.json`, `lifecycle/result.json`,
`lifecycle-process.json` and `lifecycle-runner-receipt.json`.
Small64: `rrt/tmp/stable-round4/shared-cell-fbeb144b-small1/`.
The unmeasured constructor prototype build and terminated wrong-port attempt
are preserved separately; neither contributes performance evidence.

`runtime-files.json` lists seven runtime and four test files with exact hashes.
`runtime-and-tests.patch` is the full-index 25904736-to-fbeb144b diff of only those
11 files, excluding convention/kernel/locality/research documents. Apply it to
actual main with a three-way merge, preserve inline4 CellLoan and page-reuse
diagnostics, and adapt the mixed cleanup test from entries to len/overflow.
The combined implementation needs a fresh artifact and matched qualification;
independent savings must not be added. No main source was changed by this lane.

Reproduction commands are recorded verbatim in `build-fixed-process.json`,
Small64/Heavy16 `launch.json`, and `lifecycle-launch.json`. API port is 42653;
2256 names the server generation suffix. All owned instances and processes are
closed; both shared build targets are released.
