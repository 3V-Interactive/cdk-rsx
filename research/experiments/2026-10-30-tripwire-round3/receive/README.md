# Round 3 receive parser candidate

The selected Heavy control remains `/dev/shm/tripwire-opt-20261030/combined-artifacts` and its corresponding results, artifact prefix `89c6f4fe`. Its measured source pair is Newstack `9c58a3e8` and SDK `5f59c5b`; the fresh candidate starts at Newstack `c58f99e2b32d8f8eb08455253633440dafe77adc` and SDK `ca57c29142bb71a427f379d04dbde19eabb5be72`.

The fresh factory worktree is `playground/tripwire-r3-20261030/receive`; its SDK is an independent nested Git worktree at the factory pin. Only compiler/Cargo caches and the three existing host node_modules directories are linked. The factory's unrelated working changes are excluded.

## Source finding and hypothesis

`BatchRef::with_materialized` fetches the descriptor bytes once, then proves the exact row geometry, principal lengths, request boolean and monotonically ordered data ends before invoking its callback. `FrameListIter::next` subsequently discovers that same geometry and calls `parse_row`, which opens each already-validated fixed area through a generated typed Tripwire message and checks the same boolean and field ranges again.

The candidate will put validated packed rows behind a private receive-only capability and decode the already-checked scalar bytes directly during iteration. Compiler-generated constant offsets will remain tied to the typed row declaration rather than introducing handwritten field positions or a second layout definition. This removes per-frame typed fixed-header opening/copying. It does not materialize payloads before admission or retain raw references beyond the synchronous callback. Checked source-bound payload selection, authorization/version/size ordering, queue ownership, retries, integer domains and wire bytes remain unchanged.

No benchmark claim is made at the source-research stage. Native malformed-row and exact-value equivalence tests precede a frozen candidate, and the root process owns canonical build and full Heavy selection.

## Candidate implementation

The receive path now owns `receive.rs`. `ValidatedRows` and `RowsIter` have private fields and no public constructor; only the existing full external validation pass constructs them. Iteration reads scalars through declaration-derived offsets, constructs the same principal values and lazy byte views, and advances by the proven row width. The ordinary checked `BytesView::slice` boundary remains. Validation reads only the last row's sequence per segment because no intermediate sequence contributes to validation or metadata.

The SDK dependency is the isolated scalar-offset addition, cherry-picked as `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b` from codegen's `28c0336f13bb2bbd4468bde7976f8074eee0b189`. It exposes only a compiled `SCALAR_OFFSETS` Option array; native fixtures bind its order to named fields. It does not change encoded bytes or generated getters.

Added native cases exercise all 48 accepted batch width codes, including nonminimal widths, with 0/29-byte principal tails and every row variant; compare complete retained frames to the original typed values. A second fixture rejects a reversed cross-row data boundary, a malformed later principal, and every truncation of the later row before invoking the consumer or reading payload bytes. Existing admission ordering, exact payload-copy, scratch fallback, retained chunk and all-domain integer tests remain applicable.

Pinned rustfmt and `git diff --check` pass. No Cargo/build or runtime measurement has run yet; the shared target remains root-leased. The experiment pins its actual SDK gitlink; the root integrator owns the current documentation-link refresh and the canonical build/Heavy selection.


## Native qualification

Source review independently passed for factory `49225d7fb8ce62d08006c3a9694dbb81c8c87186` and SDK `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. The review checked private construction, row extents, boolean/principal domains, monotone data bounds, authorization/admission ordering and HRTB lifetime scope. No unsafe code or persisted representation changed.

The root granted an exclusive native-only lease for `/dev/shm/newstack-rrt-parity-20261027/target`. Every command in [the native receipt](native-summary.json) used the pinned compiler and locked/offline Cargo. Metadata resolved 202 packages and 16 workspace members with all manifests present and the independent nested SDK selected. Reactor passed 65 tests with Tripwire and 46 on its default path. SDK derive passed 3 tests, message passed 10, and primitive hygiene passed 2. Fourcans Tripwire passed 44 tests, with its preexisting producer-corpus printing test intentionally ignored: 170 total passed, zero failed. The protocol golden corpus, admission recipes, all seven graph effect counts, retained ownership/rebind and malformed row tests passed.

The native lease was released immediately after those checks. Product source and the candidate HEAD were kept unchanged for the root-owned canonical build. [The pre-native freeze receipt](freeze.json) and immutable native logs preserve their actual source pair; metadata is stored gzip-compressed without changing its bytes after decompression.

This qualifies native behavior only. Canonical Wasm installation, actual IC behavior and the matched full Heavy outcome remain with the root integrator; no performance result is asserted here.
