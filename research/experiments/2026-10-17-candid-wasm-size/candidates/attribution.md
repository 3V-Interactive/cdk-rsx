# Baseline encode and type-construction attribution

Read-only inspection of the original 128-endpoint artifacts on 2026-10-17. No
source or artifact was rebuilt for this analysis. The authoritative size reports
are [`artifacts/distinct-128/size.json`](../artifacts/distinct-128/size.json) and
[`artifacts/shared-128/size.json`](../artifacts/shared-128/size.json).

The distinct artifact has 9,328,357 bytes in the replica's code-body accounting;
the shared-schema control has 1,082,837. Existing name-based attribution in those
reports assigns 6,804,428 versus 258,031 function-body bytes to deserializer or
visitor names. That category explains 6,546,397 bytes, or 79.39%, of the 8,245,520
byte difference. This is a useful locator, not a causal decomposition: an inlined
library body inherits its enclosing function's name.

## Surviving encoding wrappers are small

`wasm-objdump 1.0.36` was used to read the existing prepared Wasm's code entries.
The following are sums of function-body sizes reported by that tool, excluding
each body's length prefix. The selectors overlap; do not add the rows together.

| Symbol selector | Distinct functions | Distinct bytes | Shared functions | Shared bytes |
| --- | ---: | ---: | ---: | ---: |
| Contains `idl_serialize` | 0 | 0 | 0 | 0 |
| Contains `serialize_element` | 6 | 4,272 | 3 | 3,654 |
| Contains `serialize_option` | 2 | 2,421 | 2 | 2,421 |
| Contains mangled `6candid3ser` | 22 | 17,428 | 17 | 15,054 |
| Fixture `CandidType::_ty` | 389 | 1,093,593 | 8 | 17,828 |
| Contains `CandidType2ty` | 142 | 67,770 | 8 | 4,260 |
| Contains `TypeId2of` | 1,553 | 64,185 | 29 | 1,193 |

There are not 128 surviving copies of every tiny serialization helper. The
compiler has inlined or merged most value-serialization wrappers. The six
remaining `serialize_element` bodies total about 4 KiB, so removing those bodies
alone cannot explain or fix the multi-megabyte growth. Absence of an
`idl_serialize` symbol does **not** mean encoding occupies no space: some of it
resides inside callers, including exported endpoint bodies.

The much larger non-decoder group is Candid type construction. The fixture's
surviving `_ty` bodies grow by 1,075,765 bytes, including repeated 4,253-byte
`Envelope::_ty` bodies. This constructs the expected/wire type graph used by
**both encoding and decoding**; it must not be labeled encode-only overhead.
`TypeId::of` bodies and the memoized `CandidType::ty` wrappers are additional
shared setup. Their names identify investigation targets, not an exact split of
encode versus decode instruction cost.

## Reproduce the inspection

Run from this experiment directory. These commands only read artifacts and print
results; `wasm-objdump` supplies the Wasm parsing.

```sh
wasm-objdump --version
python3 - <<'PY'
from pathlib import Path
import json
import re
import subprocess

selectors = {
    "idl_serialize": lambda n: "idl_serialize" in n,
    "serialize_element": lambda n: "serialize_element" in n,
    "serialize_option": lambda n: "serialize_option" in n,
    "candid::ser": lambda n: "6candid3ser" in n,
    "fixture CandidType::_ty": lambda n:
        "dto_" in n and n.endswith("CandidType3__ty"),
    "CandidType::ty": lambda n: "CandidType2ty" in n,
    "TypeId::of": lambda n: "TypeId2of" in n,
}
for case in ("distinct-128", "shared-128"):
    directory = Path("artifacts") / case
    report = json.loads((directory / "size.json").read_text())["prepared"]
    output = subprocess.check_output(
        ["wasm-objdump", "-x", "-j", "Code",
         str(directory / "prepared.wasm")], text=True,
    )
    rows = [
        (int(index), int(size), name or "")
        for index, size, name in re.findall(
            r" - func\[(\d+)\] size=(\d+)(?: <(.*)>)?", output
        )
    ]
    assert len(rows) == report["defined_functions"]
    assert sum(size for _, size, _ in rows) == sum(
        report["named_function_body_bytes"].values()
    )
    print(case, "replica code bytes", report["replica_code_body_bytes"])
    print("report categories", report["named_function_body_bytes"])
    for label, matches in selectors.items():
        selected = [(size, name) for _, size, name in rows if matches(name)]
        print(label, "functions", len(selected),
              "body bytes", sum(size for size, _ in selected))
PY
```

The distinct prepared artifact SHA-256 in its recorded report is
`85be35903b6f727c807d9673882c0ba1c0516defd8b808278784f08079b3bf27`.
The report's overall code-section payload is 9,328,359 bytes; its replica code
accounting is 9,328,357, and the sum of individual function bodies is 9,320,600.
These are different accounting boundaries, not inconsistent results.

## Source checks and implications for the patches

Published `candid_derive 0.10.38`, `src/derive.rs:43`, emits the generic
`idl_serialize` implementation. Its `serialize_struct` generator at line 241
emits a `serialize_struct` call followed by one `serialize_element` call per
field (line 252); variants do the analogous work at line 223. It does not generate
a separate large parser for each encoding field.

In the experiment's copied Candid source:

- [`src/ser.rs:32`](../vendor/candid/src/ser.rs) calls `T::ty()` and then
  `value.idl_serialize`, demonstrating the distinction between type preparation
  and value serialization.
- `src/ser.rs:203` implements `serialize_struct` by constructing the small
  serializer view; line 222 implements `serialize_element` by directly invoking
  `value.idl_serialize`.
- [`src/types/mod.rs:37`](../vendor/candid/src/types/mod.rs) supplies the generic
  memoized `CandidType::ty` work, which can also be specialized per Rust type.
- [`src/types/internal.rs:12`](../vendor/candid/src/types/internal.rs) defines
  `TypeId`; its `id` is the `TypeId::of::<T>` function address at line 20, with
  derived ordering. Linker layout can therefore affect ordered-map comparisons,
  in addition to compiler inlining and function merging choices.

For an exact local copy of the derive source used in this reproduction, inspect
`/srv/shared/code/icrustmem/ver1/.cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/candid_derive-0.10.38/src/derive.rs`.
Registry sources were read only. At inspection time, the copied `src/ser.rs` and
`src/types/impls.rs` byte-matched their published `candid 0.10.38` registry files
(`cmp` returned success for each).

The map/sequence/enum outlining patches alter only decoder `src/de.rs`. They do
not deliberately change encoding behavior, allocations, quotas or type
construction. Equivalent encode output and broadly similar encode cost are
therefore expected. Identical instruction counts are **not** guaranteed: the
final compiler/linker can choose different inlining, merging and layout after a
decoder-only change. The matched PocketIC encode measurements, rather than the
source-level expectation alone, determine the actual effect.
