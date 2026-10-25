# Optional composition

Status: rejected from the product after growth companion measurements. Preserve
this source as historical evidence; do not apply it to the selected packed-only
candidate. See [the Hash research note](../../../2026-10-17-collection-notes/2026-10-17-round8-hash.md).

This is an unselected, untested composition of packed V4 and the hint-only
candidate, both based on `80b18c3`. It requires the separate Store growth patch.
Do not substitute it for either standalone measurement.

Three source overlaps were resolved explicitly: import both `BlockWrite` and
`PrivatePoolRefill`; keep packed `replace` and `edit` publication through
`publish_update`. That function delegates general/structural mutations to
`publish`, where the hint policy is selected from the already-read metadata.
Fitting inline mutations allocate nothing and do not compute a refill tier.
The batched metadata contains the unchanged estimate along with new length and
revision. Binding and both test files are unchanged from their frozen inputs.

Independent exact-source review and selected combined measurement are required
before use. `manifest.json` pins the resulting source and patch.
