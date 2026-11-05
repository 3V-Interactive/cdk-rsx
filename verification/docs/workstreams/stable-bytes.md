# Stable byte I/O handoff

This work starts from factory `430ec47887efde032f48b5e6735d3697017f0758`, with
the accepted runner/tool changes through `571e0398` merged into its isolated
worktree. SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4` is unchanged.

## Checked boundaries

The [runner](../../tools/stable_bytes.py) retains complete production
`StableCapacity` source, actual `StableMemory` acquisition and complete `Memory`
implementation, and the entire actual `checked` function. It selects those
braced items without changing their bytes. Only the external stable64 imports,
the abort endpoint and signature-only `Memory` shell are proof infrastructure.

The [direct harnesses](../../proofs/stable/kani/bytes.rs) separate two scopes:

- Full native64 `u64`/`usize` domains for the actual range checker. An independent
  `u128` oracle checks the error precedence: an excessive slice size returns
  `Bounds` before addition; representable slice size with overflowing offset
  returns `Overflow`; otherwise the exact end must fit the supplied capacity.
  Empty ranges at capacity and nonempty ranges ending exactly at capacity pass.
- Scalar IC operand bit conversions, plus actual adapter calls with all
  independent values in a 16-byte stable image window and request lengths zero
  through eight. Stable capacity/page counts and the image's base offset retain
  their full admitted native64 domains, including offsets above `i64::MAX`.

Actual read/write calls must pass exact buffer-pointer, stable-offset and size
bits to exactly one import. Reading preserves all modeled stable bytes and the
output tail. Writing changes exactly the requested modeled bytes and frames
the other modeled bytes. A symbolic queried index covers every position in the
fixed objects. Rejected actual requests make no read/write import and preserve
the complete output/image. Empty imports at zero capacity are checked explicitly.

The [primitive model](../../proofs/stable/kani/byte_support.rs) is an explicit
assumption about an exclusive stable domain and one borrowed byte window. It
uses real native owned stack buffers for the import operands, reconstructs their
native pointers and applies the modeled read/write. The 16 stable bytes and
eight caller-buffer bytes are independently symbolic. It does not constrain all
but one byte to zero. A zero-image witness follows from the same read theorem;
it does not prove that actual stable-memory growth returns zero bytes.

## What this does not export

These results do **not** prove arbitrary-length stable byte I/O, the actual VM,
the Wasm ABI, pointer provenance on IC, global authority construction, concurrent
access, record ownership, physical zero initialization, abort/rollback or Hylix/
Minima correctness. The finite byte population is a stated bound, not a bound
silently promoted by the full-domain scalar proof. The Kani native memory model,
compiler and the explicitly supplied System API semantics remain trusted.

`StableMemory::acquire` still requires the caller's lifetime-exclusive authority
over the whole domain. The fixture constructs only one adapter and performs no
external growth or concurrent operation while it is live. Its image/capacity
match at acquisition; this is a concrete satisfied premise, not a proof that all
application callers enforce the unsafe contract. Minima/Hylix sharing one domain
must still consume one real authority rather than constructing independent ones.

## Admission and reproduction

Each run requires the source-declared harness/helper assertions and named
covers, before/after source/staging hashes, content-authenticated installed Kani
inputs and a present diagnostic log. A changed proof clause needs manifest
review; omitted or unreachable required helper obligations fail closed.
The designated [negative](../../proofs/stable/kani/bytes_negative.rs) performs a
real one-byte write, checks its actual target and unchanged neighbor, then
falsely asserts that the neighbor changed. Only its named assertion may fail.
An unrelated pointer/primitive/compiler failure cannot satisfy that control.

```sh
python3 verification/tools/stable_bytes.py
python3 -m unittest discover -s verification/tools -p test_stable_bytes.py
```

Generated source, reports, solver logs and binaries remain ignored. All authored
source stays under `verification/`; normal SDK builds include none of it. No
runtime branch, stored metadata, instruction or Wasm-size change is introduced.

## Qualified checkpoint

All six positive harnesses pass, with all 14 mandatory covers. The exact
neighbor-changing negative fails only its designated assertion and has its
one-byte import witness reachable. The first complete source run took 14.226
seconds for the six positive harnesses and 0.288 seconds for the negative;
these are verifier costs, not SDK instruction measurements.

The initial probe was refused: derived array/`Result` equality introduced
standard-library `memcmp` loops beyond the explicit unwind bound, and one
full-domain error comparison timed out. Observations now use exact error
variant codes and symbolic pointwise queries. They retain the same independently
symbolic byte populations, all result alternatives and complete frame claims
within the stated bounds, while avoiding irrelevant string/array equality
machinery. No timeout budget was enlarged. An intermediate rewrite did not
typecheck; it produced no accepted report. These are proof-authoring/tool
observations, not production defects.

Fresh post-commit qualification at `443c0e75` again passes all six harnesses,
14 required covers and the designated negative (14.019 and 0.295 verifier
seconds respectively). All 186 component runner tests, local documentation
links, research indexes and whitespace checks pass. Product source remains the
SDK identity above. These counts are observations, not report-acceptance
constants; all generated reports remain ignored.
