# Round 8 packed Hash: emitted Wasm evidence

This inspection uses accepted control run `2026-10-17-114639` and standalone
packed-v4 candidate run `2026-10-17-135116`. Each artifact was checked against
its archived `merged/provenance.json` for SHA-256 and byte length before
`wasm2wat --enable-memory64`. No build, live target inspection or product edit
was performed. The candidate is
[`hash/packed/v4/manifest.json`](../../hash/packed/v4/manifest.json), source
`40ec0366` and test `85d87632`; original source `6bf3ef87` was never built.
The measurement receipt is
[`hash-packed-retry/candidate.json`](../../../../archive/artifacts/2026-10-17-round8/hash-packed-retry/candidate.json).

`inspect_hash.py` produced the eight `baseline-` / `packed-` JSON inventories
here: HashMap and HashSet, retained and stable. They contain exact artifact and
provenance hashes, function symbols, stack reservations, bulk-operation sites,
allocation-call contexts and direct callees. Selected retained function bodies
are the adjacent `function-NNN.wat.txt` extracts. Function numbers below refer
to those inventories, not the original module's function indices.

## The intended fitting paths are present

Control `HashMap::decode_node` allocates `count * 32` bytes, aligned to 8, for a
nonempty decoded leaf. Control `node_bytes` reserves 784 bytes and contains a
776-byte zero-fill followed by a 776-byte return copy; `write_node` publishes a
776-byte write. These are actual submitted-Wasm constants.

Candidate HashMap callback `function-046` reads an ordinary branch's selected
child directly. An inline hit returns the selected key and pair with scalar
stores; an append returns its count and mask. Neither successful fitting path
reaches `decode_node`, allocates a leaf Vec, executes `memory.copy` / `memory.fill`
in the callback, or constructs a full encoded node. The callback's sole direct
allocation and 128-byte fill are on the missing-child branch path. Its
`decode_node` call is on the full-leaf / collision fallback.

Candidate `publish_update` (`function-026`) branches past the inlined generic
publication code for `Inline` and `Append`. Its fitting paths select a 16-byte
overwrite or a 24-byte appended group plus an 8-byte header. They submit one or
two writes together with metadata. The root-block branch also copies 88 bytes
of metadata into its publication argument; the private-block branch passes the
metadata pointer. Neither fitting branch calls `node_bytes` or `write_node`.
The 776-byte encoding operations remain in the generic fallback machinery for
non-fitting cases, including structural splits/new nodes and collision handling;
they have not disappeared from the artifact.

## Larger outer results remain

The small callback does not make the enclosing result small. These per-function
reservations match in both HashMap placements:

| Helper | Control frame | Candidate frame |
|---|---:|---:|
| `put_inner` | 544 B | 544 B |
| `location` / `update_location` | 320 B | 416 B |
| `publish` / `publish_update` | 1,184 B | 1,232 B |
| Candidate route decoder callback | — | 160 B |
| Candidate route callback bridge / vtable bridge | — | 64 B each |

Candidate `put_inner` (`function-007`, line 220) still executes a 128-byte tail
copy after every successful `update_location` result, before its variant-specific
work. Control `put_inner` also has that successful-result 128-byte copy. Thus
this cost remains once per operation on that path; it is not a new copy at every
tree level.

Candidate `update_location` (`function-029`) has three static bulk-copy sites:
128 and 152 bytes on the missing-child/full-branch return, and 160 bytes on the
general leaf fallback return. Its inline and append returns write their active
fields directly. Both 64-byte callback bridges have no bulk-copy sites. The
larger enclosing frames are still reserved even when those fallback copies are
not executed; individual reservations are not a peak-stack measurement.

## HashSet code generation is not identical to HashMap

The HashSet route callback and its bridges have the same 160 / 64-byte frames
and the same missing-child 128-byte fill. Other helpers were inlined differently:
the scoped insert helper reserves 1,360 bytes versus 1,280 in control, while the
scoped remove helper reserves 832 versus 384. The latter incorporates directory
traversal that control called through `location`; its new local copy sites must
not be counted as wholly new work without accounting for the removed call.
The inventories record these differences rather than extrapolating HashMap's
whole-operation ABI to HashSet.

This evidence establishes code paths, widths and static sites. It does not
measure dynamic execution frequency, peak stack, rounded allocator capacity,
or IC dirty/accessed-region charges. Acceptance and instruction deltas belong
to the matched benchmark report; these standalone artifacts do not establish
the code shape of a later combined build.
