# Round 8 Map experiments

- **Selected, pending final combined qualification:** `packed-edit/`, patch
  `1b473ce6`. Encoded point descent and narrow slot edits for the existing fixed
  wire profile; NodeStore delegates only for that profile. Map format 4 remains.
- **Deferred:** `object-values/`, patch `5fd968fd`, and `combined/`, patch
  `5d321f19`. Automatic fixed object values improve scans and allocated memory,
  but the actual Record16 companion retains material point-operation losses even
  with packed edits. Neither experimental format 5 nor its object-value contract
  test is part of the selected product.
- `baseline/` records the inputs used to construct the isolated patches.
- `record-companion/` is the frozen historical measurement fixture used for both
  object experiments. Its README describes that experiment's protocol, not an
  available product API. Its source-ready manifest and archived build inputs
  intentionally remain byte-identical to the executed fixture.

See [the complete decision and results](../../2026-10-17-collection-notes/2026-10-17-round8-map.md).
Frozen source patches/tests remain evidence, not legacy runtime implementations.
