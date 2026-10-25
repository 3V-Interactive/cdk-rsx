# Research links and final documentation reconciliation

Read-only main-tree audit, 2026-10-18. The initial link snapshot is main
`385b08c270a6a870e92573e5b8c11c253a22c31e`; current design prose was also read
during the parent's ongoing reconciliation. This report makes no global-doc or
SDK edit and does not replace the final source/artifact performance gates.

The new-round research tree contains 18 Markdown documents and 61 local links
outside fenced examples. Four targets were not yet imported into main:

- `ic/comparison-allocator-zero.json` from the allocator README.
- `ic/comparison-consuming-candidate-repeat3.json`,
  `ic/comparison-consuming-p1-worst-repeat3.json` and
  `ic/comparison-research-peaks.json` from `map/peer-consuming-map-review.md`.

All four existed in the IC peer's lane. These were pending evidence imports,
not missing experiments. The remaining 57 links resolved. The initial document
hashes and resolved targets are retained in
[main-research-link-audit-initial.json](evidence/main-research-link-audit-initial.json).

After IC evidence integration, the follow-up at main `30e2f86` checks **24
documents / 97 local links, zero missing targets**. Exact document hashes and
resolved paths are in
[main-research-link-audit.json](evidence/main-research-link-audit.json).
This proves links for that source snapshot; the later final benchmark packet
still needs its own review.

The original flat driver and P1 have complete archived source-only patches,
baseline pins, final inventories and exact reconstruction proofs. The native
trace now reconstructs the original from that committed patch, verifies all
190 selected SDK files and needs no surviving experiment branch. Its duplicate
raw JSON, native binary, SDK snapshot and target are intentionally omitted; all
source, lockfile, compressed traces and input/binary hashes are preserved.
Instrumented peak/reuse artifacts remain separate from performance artifacts.

The following is a concrete reconciliation checklist, not a request to change
already accurate historical claims:

| Document | Current claim / final action |
| --- | --- |
| Root `README.md` | The Store-follow-up paragraph describes the preceding round's zero-increase full benchmark. Keep it historical; add the new round's exact selected source and final qualification separately. “Rejected bulk builders” there describes prior designs, not the newly accepted allocation-history writer. |
| `ver1/README.md` | The migration and collection tables can link the new construction evidence after selection. Distinguish optimized Map copies/ordered Set merges, bounded Hash batch insertion and ordinary arbitrary-order iterator loops. |
| `ver1/design/kernel.md` | The Map writer and rejected consuming-policy paragraphs already match the reviewed implementation. Keep source-preserving conversion semantics; no consuming API is selected. Hash batch prose is provisional: after this snapshot, root directed all public arrays to existing point methods under one writer, with grouping private to unique migration output. Preserve the collision-heavy resumption caveat: a saved logical key still reconstructs its collision prefix at each bounded turn. |
| `ver1/docs/status.md` | Its bounded frames, source-preserving replay and collision-heavy resumption statements remain correct. New selected helper algorithms and the final native/static counts need a new-round record; do not claim the grouped writer removes all quadratic collision resumption. |
| `ver1/docs/map.md` | The current private migration-writer paragraph is correct. After the public helper follow-up's own gate, mention that existing `copied` and ordered Set merges also prove sorted unique output internally. `from_iter`, `extend` and arbitrary-key `filter_map` remain successive insertion. |
| `ver1/docs/modules.md` | Map session flushing before frame publication, direct located reads and ordinary-format output are correct. If the Hash candidate is selected, add its saved-hash/located source scan and bounded grouped target session without changing staged cursor/replay guarantees. |
| `ver1/docs/hash-and-prefix.md` | Owned-array methods are not a streaming iterator API. Root's final intended policy is sequential existing point methods for every public array under one scoped writer. Describe it as a bounded batch primitive, not a grouped public loader; private migration grouping has a different proof and gate. Stored representative, last Map value and duplicate-only Set cursor validity are real semantics. Remove provisional product claims if that candidate fails. |
| `ver1/docs/verification.md` | The opening 1,349-test / 356-input / 2,940-case Store-follow-up qualification belongs to its recorded source `19e0…`. Add the new combined pin/counts after qualification. Record allocator zero-budget +30 and any accepted Map +1 residuals explicitly; isolated component/migration gates do not establish a universal normal-operation speedup. |
| `ver1/design/automatic-locality.md` | The new eight-class trim and allocation-history paragraphs are accurate. The independent-copy source-placement statement is also correct for scoped helpers: bound Map/Set `copied` explicitly restore source placement before calling raw construction. No fix is needed there. Keep native page unions, replica tracking, committed capacities and instrumented peaks separate. |

The allocator's final isolated count is 84 scopes: 78 lower and six higher by
exactly 30 instructions for zero-budget no-ops; all observed results/state/memory
match. The source comment-only clarification is separate from its frozen IC
artifact source. The rejected consuming paths demonstrate exact source-address
reuse and lower allocator peaks while failing later-operation instruction gates.
Those findings must not be presented as a selected general consuming loader.

## Integrated source pin

An independent read of main's 361 shared SDK inputs reproduces the parent's
final inventory SHA256
`53ddf74fc172661a194002faec58abf423ea2a161273e4f61aaec06cbfa09e4f`.
The inventory is preserved as
[main-final-sdk.sha256](evidence/main-final-sdk.sha256).
All five Hash implementation/binding files match lean `0a702c8` exactly; the
Hash conversion section also matches. Both Map bulk/writer files match `6395913`.
Allocator placement matches `2de2dea` except the single documented comment
clarification. Both rejected consuming modules are absent. These comparisons
and per-file hashes are in
[main-final-source-review.json](evidence/main-final-source-review.json).
No integration source blocker was found; compiled artifacts, full benchmark
residuals and final qualification remain distinct checks.
