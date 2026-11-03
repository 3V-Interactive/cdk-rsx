# Ashroot core simplification

3 November 2026. User-authorized library work following the two authoring rounds.
Baseline: factory `96ffd1d990be3dfb36f67b404f3826d0013d326a`, SDK
`0cad0e28baf8383def0a7ab515fd6b67a83bba39`. Existing playground applications and
all frozen evidence stay unchanged. They are validation inputs, not the target
of this work.

## Chosen changes

- Complete `table!` with optional inline validation and selected validator-body
  policy capture. Calls without validation keep their supplied policy unchanged.
  `record!` forwards ordinary field attributes; conditional fields reject with an
  explicit diagnostic because all generated codecs/proofs must name the same
  fields. Ordinary declarations remain available for conditional layouts.
- Add a real primary-presence primitive. Hylix uses the existing header, key and
  child validation primitives in an explicit `contains_by` traversal that skips
  value decoding. Ashroot selects it internally; ordinary SDK key lookup keeps
  its existing implementation. Minima checks the slot's owner, bounds, live state and
  generation through its header. Public presence, foreign existence and deletion
  graph checks use it. Presence no longer incidentally validates value payload
  codecs; `get` retains that obligation. No payload owner is adopted or retired.
- Preflight complete-domain clear by counts and existing logical work admission,
  then reset each table's row/index ownership directly. Remove the global ID list
  and one-off key-collection recursion. Keep module identities and exact owning
  retirement. The existing logical byte charge remains an admission rule, not an
  assertion that a corresponding temporary allocation exists.
- Convert native owned rows and build their indexes together with the existing
  migration sink. Stream final foreign references into validation callbacks;
  remove the heap collector and duplicate row-count traversal. Preserve the
  final target graph pass, source IDs, unique validation and ownership transfers.
  Keep Hylix's balanced owning-value builder; replacing it with ordinary inserts
  could lose its linear construction advantage.

Migration limits now constrain actual source/target populations and conservative
foreign-edge work. With no reference collector, the shared `bytes` field does not
cap migration mapper/backend allocations and zero bytes is valid. Empty migrations
can also use zero rows/edges. Author callbacks and actual provider/workspace/peak
allocation still need independent deployment qualification. No staged migration
messages, local journals, overlays or generalized transaction objects are added.

## SDK errors and qualification

The user additionally authorized SDK error propagation where involved. Preserve
an already-typed callback StoreError instead of replacing it with Conversion.
Keep existing public signatures and normal-path behavior; genericizing every frame
callback would introduce ambiguous error inference into existing RRT clients.
Domain callbacks can use nested results at frame boundaries; unexpected
construction failures trap with their original cause.

Use real native tests and counters for zero value decoding, slot-header bytes,
exact retirement, validation/interleaving and publication refusal. Run fresh
canonical Ashroot install/KEEP/migration/trap checks, prepared/code/gzip size and
matched ordinary/bulk work. Independently captured baseline and selected RRT
Nyxus/RRts Hylix Heavy16 runs compare exact work, instructions, simulated latency,
call counts and memory on the pinned PocketIC binary. Source relocation requires
fresh builds and receipts; old absolute paths do not become current qualification.
IC source review remains separate from the measured server identity.

The initial shared generic Hylix lookup helper passed correctness checks but
failed the RRts performance gate: complete instructions rose 0.179%, stable
capacity rose 1.6MiB, and root p95 grew one round, despite faster overall drain.
The second candidate preserved ordinary value lookup and used a small bool-only
presence loop. It lowered instructions but still grew Hylix's stable capacity
and p95 latency. The chosen scope adds `contains_by`, alongside `get_by`, and
selects it in Ashroot's adapter. Existing SDK `contains_key` retains its point-read
path. Source and WABT inspection found changed ordinary-read bodies in
the initial variant; complete-run attribution also depends on changed batching.
Both rejected candidates' complete evidence remains separately recorded.
