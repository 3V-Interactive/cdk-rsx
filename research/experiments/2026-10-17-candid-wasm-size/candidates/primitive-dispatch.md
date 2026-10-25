# Primitive dispatch size attribution and sharing candidates

The structural and compact stages are measured artifacts. The later single-element
and seed-sharing candidates below were staged separately; their native checks are
not substitutes for Wasm-size and IC-instruction measurements.

## Measured structural versus compact artifacts

Sources: `artifacts-structural/distinct-128/size.json` and
`artifacts-compact/distinct-128/size.json`, and their matching `prepared.wasm` files.
Function-body attribution uses `wasm-objdump 1.0.36 -x -j Code`. Names include
inlined work, so these rows locate duplicated code rather than isolating causal
instruction costs. The selected rows overlap and must not be summed.

| Measure | Structural | Compact | Change |
| --- | ---: | ---: | ---: |
| Prepared Wasm bytes | 7,420,659 | 8,946,006 | +1,525,347 |
| Replica code-body bytes | 5,895,427 | 6,411,370 | +515,943 |
| Name-section bytes | 1,140,955 | 2,147,892 | +1,006,937 |
| All defined functions | 6,440 | 9,806 | +3,366 |
| Bodies containing `PrimitiveVecAccess` | 690,226 | 1,632,903 | +942,677 |
| Functions containing `PrimitiveVecAccess` | 392 | 4,295 | +3,903 |
| `Vec<Record>` primitive visitor bodies | 228,608 | 550,016 | +321,408 |
| `Vec<Criterion>` primitive visitor bodies | 223,744 | 548,864 | +325,120 |
| `Vec<Permission>` primitive visitor bodies | 225,536 | 497,024 | +271,488 |

Each of those three fixture families grows from 128 primitive visitor functions
to 1,408 (eleven scalar access types for each of 128 Rust destination types).
Disassembly of compact function 1772, `Vec<dto_000::Record>` with typed u8 access,
shows a 375-byte body that allocates a tentative Vec, reads the first primitive,
constructs an invalid-type error, then drops the Vec. The analogous bool body is
470 bytes because it also validates the byte. This machinery exists to support
the generic Serde visitor contract; it is unused by the fixture's valid record
payloads, but cannot simply be deleted by assuming all custom Deserialize
implementations match their CandidType declarations.

Composite sharing itself did save some bodies. Record, Envelope and Audit's
combined `deserialize_struct` plus `visit_map` groups total 2,139,264 structural
bytes versus 1,899,520 compact bytes, a 239,744-byte reduction. The typed primitive
visitor expansion more than offsets that saving.

Reproduce the selectors from the experiment directory:

```sh
python3 - <<'PY'
from pathlib import Path
import re
import subprocess

for stage in ("structural", "compact"):
    wasm = Path(f"artifacts-{stage}/distinct-128/prepared.wasm")
    text = subprocess.check_output(
        ["wasm-objdump", "-x", "-j", "Code", str(wasm)], text=True,
    )
    rows = [(int(i), int(size), name or "") for i, size, name in re.findall(
        r" - func\[(\d+)\] size=(\d+)(?: <(.*)>)?", text,
    )]
    selected = [(i, size, name) for i, size, name in rows
                if "PrimitiveVecAccess" in name]
    print(stage, "primitive functions", len(selected),
          "body bytes", sum(size for _, size, _ in selected))
    for ty in ("Record", "Criterion", "Permission"):
        group = [(i, size, name) for i, size, name in selected
                 if re.search(r"dto_\d{3}" + str(len(ty)) + ty, name)]
        print(ty, len(group), sum(size for _, size, _ in group))
PY
```

The complete normalized-symbol attribution is retained at
`artifacts-outlining-work/primitive-element/compact-attribution.json`.

## Single element deserializer

`artifacts-outlining-work/primitive-element/single-element-deserializer.patch`
replaces eleven outer visitor instantiations with one PrimitiveVecAccess and one
PrimitiveElementDeserializer. Matching scalar methods perform direct reads;
other requested scalar methods retain the original wire-type visitor dispatch,
preserving Serde's numeric conversions. Bool validation happens before invoking
the seed, including a seed that ignores its supplied deserializer. Cursor and
remaining counts advance in their original order, full-vector quota and span
checks remain upfront, and newtypes retain recursive forwarding and binary mode.

The six-test isolated native probe passes against both the prior source and this
candidate, with matching quota totals. It covers all eleven widths, float payload
bits, truncation, empty vectors, nested newtypes, quota failure, prefix/error
visitors, an ignoring bool seed, and a nat8 CandidType whose Deserialize requests
u64. Its source SHA is
`036c8cc62046ef45ab66f14e1b3b8b0132ffbe10fd0a7a513443a7d0f40fefb1`.

The subsequent `artifacts-element/distinct-128/size.json` measurement records
6,279,644 prepared bytes and 4,999,656 replica code-body bytes: 2,666,362 and
1,411,714 fewer bytes than compact respectively. The three record entrypoint
families remain 1,899,520 bytes; the Vec<Record/Permission/Criterion> entrypoints
total 1,409,792 bytes. Those surviving groups motivate the next sharing boundary.

## Preserve the fast branch and share field decoding

Two independent patches in `artifacts-outlining-work/seed-sharing` add only
inlining annotations:

- `primitive-fallback.patch` keeps PrimitiveElementDeserializer::deserialize_any
  out of line. Without that boundary, native LLVM merges the scalar fast branch
  and its fallback back into a multiway dispatch inside the element loop.
- `seed-entrypoints.patch` keeps Compound::next_value_seed and
  Compound::next_element_seed out of line. The Serde seeds for common field types
  such as String, u64 and Principal are shared across the 128 parent types, so
  this boundary can share preparation and actual value decoding together.
  PrimitiveVecAccess remains inline; long primitive vectors do not gain a seed
  function call per element.

Together the source SHA is
`33aa88259910f835531ed7b072b7f7cfa5c89dde324408246e9f279850796cec`.
The same six native tests pass with identical quota totals. Optimized native IR
moves Bool/matching-u8/fallback selection ahead of the vector loop; the matching
u8 loop has direct loads/stores without a per-element type switch or fallback
call. Bounds and Vec capacity checks remain. The excerpt is retained as
`artifacts-outlining-work/primitive/probe/seed-u8-optimized-loop.ll`.

This compiler evidence does not predict an exact IC saving: the fixture's release
flags, Wasm inlining, instruction metering and memory tracking still determine the
measured outcome. The seed boundary adds an outer call for ordinary composite
fields, so any code-size saving must be compared with warm instruction counters.

## Combined cached stage: most of the gain was code relocation

`artifacts-cached/distinct-128/size.json` measures seed sharing and the primitive
fallback boundary together with encoded- and parsed-header caches. It is not an
isolated measurement of any one change. It records 6,503,155 prepared bytes and
4,921,372 replica code-body bytes: code falls 78,284 bytes from element, while
the total grows 223,511 bytes. The name section grows 293,188 bytes, from 897,027
to 1,190,215, and the defined-function count grows from 5,512 to 6,695.

The record entrypoint families shrink from 1,899,520 to 1,724,544 bytes; the three
sequence entrypoint families shrink from 1,409,792 to 716,800 bytes. However,
newly visible named helpers account for much of that apparent reduction:

| Cached helper selector | Functions | Function-body bytes |
| --- | ---: | ---: |
| `next_element_seed` | 136 | 213,501 |
| `next_value_seed` | 528 | 54,095 |
| `PrimitiveElementDeserializer` | 390 | 520,797 |

These selectors have no separately named bodies in element because their work
was inlined there. In particular, the `candid_or_fixture` report bucket grows
270,712 bytes, but 267,596 bytes are the two decoder seed families above. That
bucket increase should not be described as header-cache overhead.

The largest remaining primitive fallback families are Record, Permission and
Criterion, each 1,335 bytes times 128 types, totaling 512,640 bytes. The generic
fallback currently repeats primitive bounds checks and byte reads even when its
visitor ultimately rejects every primitive type.

## Shared fallback reader proof

`artifacts-outlining-work/primitive-reader/de.patch` moves only fallback reads and
bounds checks into a nongeneric `read_value` returning a private PrimitiveValue
enum. The generic fallback dispatches the same wire-specific visitor methods.
All matching scalar fast methods remain unchanged, as do cursor advancement,
pre-seed bool validation and newtype handling. A separate `error.patch` makes
Candid's existing disregard of serde::de::Unexpected visible to generic callers,
while preserving Error::Subtype(expected) formatting in one nongeneric helper.

The patches were staged against actual formatted decoder source
`99c676ce1856c31e7572a45d769c2cb8a16e26939cb82c68367876438382a5f3`.
Resulting hashes are:

- de.rs: `3d2983eb3d37ac59cd452fc90d1561ae015b0ad78ff220c058b505370d673276`
- error.rs: `6d68622a07f0e0914dcb5c8b4289ce9240b69cb68422e69ce93142b0664a5bc0`

Seven isolated native tests pass on baseline and candidate with equal quota
totals. In addition to earlier cases, an explicit deserialize_any visitor covers
all eleven primitive wire types and preserves f64 NaN payload bits. Optimized
native IR for the representative ProbeRecord fallback shrinks from 351 lines to
16, containing one shared read call and one shared expected-type error call.
Its per-type switch and bounds-check copies disappear; their validation remains
in the shared reader. Exact before/after excerpts are retained as
`primitive-reader/record-fallback-{baseline,candidate}.ll`.

This is a high-value size candidate for the measured typed DTOs, whose matching
primitive paths do not call the changed fallback. Dynamic IDLValue and custom
deserialize_any visitors can use that fallback as their normal path and may pay
an extra call and enum transfer; their performance has not been measured. The
native IR reduction is evidence for the boundary, not a predicted Wasm-byte or
IC-instruction saving.
