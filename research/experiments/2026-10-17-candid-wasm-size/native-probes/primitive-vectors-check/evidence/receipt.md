The same seven primitive contract tests pass in all three recorded runs:

| Source | Passed | Failed | Evidence |
| --- | ---: | ---: | --- |
| Untouched registry Candid 0.10.38 | 7 | 0 | [Receipt](registry-baseline/source-receipt.json), [log](registry-baseline/registry-tests.log) |
| Intermediate experiment candidate before the shared fallback reader | 7 | 0 | [Receipt](shared-fallback-reader/source-receipt.json), [log](shared-fallback-reader/pre-reader-candidate-tests.log) |
| Same isolated candidate with the shared reader and error helper | 7 | 0 | [Receipt](shared-fallback-reader/source-receipt.json), [log](shared-fallback-reader/reader-candidate-tests.log) |

All fifteen reported decoding-quota values agree exactly: bool/u8/i8 50;
u16/i16 53; u32/i32/f32 59; u64/i64/f64 71; empty u64 vector 38; nested newtype
vector 60; invalid bool 50; quota exhaustion 38. These are Candid decoder quota
units for these inputs, not IC instructions.

The two historical candidate checks used an isolated copy of the experiment
dependencies. Their decoder hashes are `99c676ce…` before and `3d2983eb…` after;
the receipts retain full hashes for the Candid and derive sources, original
manifest/lock, compiler version and logs. Neither is the untouched-registry
baseline. The promoted test source removes only the unused IR inspection entry
points, adds a test-only crate attribute and applies the pinned formatter. Its
exact equivalence to that transformation was checked during promotion.

The registry check ran the promoted source with its separate locked manifest and
the workspace-pinned compiler. Its private target directory was then removed
(119,522,211 bytes). The source, both runner/lock pairs and evidence remain. The
candidate runner is ready to check the final active vendor source; the historical
candidate result alone does not claim that final-source check has run.

This evidence concerns native behavior, including `deserialize_any` for all
eleven primitive types, malformed boolean bytes despite an ignoring seed, scalar
conversion compatibility and partial/error cursor consumption. It does not
measure dynamic-visitor speed, Wasm size or IC execution cost.
