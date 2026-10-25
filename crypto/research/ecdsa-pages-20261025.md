# Native ECDSA verifier constant placement experiment

This private experiment targets actual IC heap-region fees while preserving the
existing checked inverse-hint verifier. No SDK or arithmetic formula changes are
included. IC measurements of the candidate are pending.

## Frozen baseline evidence

The original artifact is `crypto/bench/artifacts/wasm64-clang21-20261025`, installed
SHA256 `d350e5ce67d653ef45bcc704264ef269fb4e2065755b2524d9562f28687eee22`.
Its raw optimized Wasm SHA256 is
`a3a00ff9533b521cf278d34770abf98cdd475fc89c755a528133d4409703d52e`.
The preserved result is
`crypto/bench/results/initial-all-20261025-r2/traces/r000088-s0/trace.json.gz`.
It measures `secp256k1.ecdsa.verify-native-hint`, 256 logical message bytes,
one distinct key/signature, one verification, fresh update, seed 1:

| Observation | Instructions |
| --- | ---: |
| Whole generated call | 2,320,852 |
| Narrow verifier body | 1,907,654 |
| Actual heap-region fees | 480,000 |
| Loop-control whole call | 413,204 |
| Loop-control region fees | 400,000 |

The selected PocketIC binary SHA256 is
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its archived `session/computation-catalog.json` and trace rules
`ic.memory.heap.access.v1` / `ic.memory.heap.dirty.v1` explain separate 80,000
instruction first-access and first-write charges for each aligned 64 KiB region
in one physical execution. Earlier calls do not warm a later update's epoch.

| Region | Byte range, exclusive end | Observed role |
| --- | --- | --- |
| 16 | 1,048,576–1,114,112 | Upper stack, SDK hot controls and first linked statics share this region; accessed and dirty in verifier and loop control |
| 25 | 1,638,400–1,703,936 | Linked static data; read in verifier and loop control |
| 26 | 1,703,936–1,769,472 | Linked verifier constants; read only by verifier |
| 34 | 2,228,224–2,293,760 | Sole runtime allocation region, including fixture payloads and result/allocator writes; accessed and dirty in both |

The verifier therefore pays four access events plus two dirty events. Its
additional region relative to loop control is one read-only static region,
80,000 instructions. The control is diagnostic, not a subtracted performance
result. Setup additionally accesses and dirties stack region 15. Verification
does not open that deeper stack region. Store/control capacity counts are not
per-call charges: the footprint reports one runtime page, one Store page and
34 control/static pages, while the trace supplies the actual charged set.

The canonical source archive confirms that `prepared.rs` and `field.rs` in this
baseline match the snapshot. DWARF reports 84-byte Wasm affine points and a
1,344-byte native Q table. Matching the exact 10x26 native constant bytes in
the raw active data segment locates the 16-point G table at `0x1a0f50`.
Disassembly of the native joint multiplication and its reachable arithmetic
shows these successful-path static reads:

| Object | Address | Bytes |
| --- | --- | ---: |
| Projective identity initialization | `0x1a0ea8` | 120 |
| Native G table, including beta images | `0x1a0f50` | 1,344 |
| G1, minus B1, G2, minus B2, minus lambda | `0x1a6c18` through `0x1a6c98` | 160 |

The separate `0x1a6cb8` digits constant and adjacent table descriptors belong
only to bounds-panic paths. Merely copying G would leave identity and GLV reads
on region 26. The observed native multiplication frame is 848 bytes, digits
368 bytes and decomposition 128 bytes; moving that scratch to the heap does not
remove a region in this baseline and could add one.

These are static mappings plus complete region traces. The initial screen used
zero instruction profiles, so it cannot establish the first-fault source or
all byte-level users of a region. Matched profiles and read/write masks remain
necessary before assigning finer entry, allocator, table and scratch ownership.

## Candidate and matched control

`NativeEcdsaVerificationConstants` retains the same immutable G table, identity
and five GLV scalars in one caller-owned pool shared by all prepared keys.
Its Wasm payload is 1,624 bytes before any target alignment. Existing fields,
scalar multiplication/reduction, width-five wNAF, doubling, mixed addition and
homogeneous X comparison are retained. The original baseline functions remain
present as independent controls. No signature-specific calculation moves into
setup; every call still validates the digest, compact r/s, hint range, `s*w=1`
and low-S policy in the same order.

The paired cases are:

- `secp256k1.ecdsa.verify-native-hint-pool-baseline`
- `secp256k1.ecdsa.verify-native-hint-pool-borrowed`

Both setup paths allocate the same pool, native key vector, rows, hints, result
vector and operation object in the same order. Only the candidate reads the
pool during verification. One pool serves 100 or more independent keys; it is
not copied into each key. The candidate does no heap allocation in verification.
Both case identifiers are exactly 48 bytes, preserving setup request length and
the allocator class of the decoded case string as well as the retained layout.
The existing control and candidate both return complete verdicts to the same
driver and check every retained output outside the body interval.

The primary comparison is 100 verifications in **one** actual update. Existing
fixture parameters support these matched populations:

| Parameters | Population |
| --- | --- |
| `message_len=0`, `distinct=false` | One repeated key/digest/signature/hint tuple |
| `message_len=256`, `distinct=false` | One key, 100 distinct digests/signatures/hints |
| `message_len=256`, `distinct=true` | 100 keys with distinct digests/signatures/hints |

Also retain N=1, 8, 32, 128 and 500 controls, valid/invalid/mixed equations,
fresh updates and same-message warmup. An 80,000-instruction whole-call reduction
would amortize to only 800 instructions per verification at N=100; extra pointer
work or opening a separate pool page can outweigh that. Select by actual
whole-call instructions, full work, memory, outcomes and region traces, never by
moving costs before the body counter.

## Qualification state

The native differential test covers all 267 independent oracle rows whose
public keys construct a prepared handle, both low-S policies, and correct,
zero, noncanonical, wrong, short and long inverse hints. Invalid public keys
retain the unchanged prepared-key constructor. The cohort test executes exactly
100 calls in each arm for all three populations and valid/invalid/mixed inputs.
Native checks are distinct from Wasm10x26 and actual IC qualification.

The private source snapshot initially omitted six ignored RSA fixture binaries.
Exact support copies from the main checkout are needed to compile the common
benchmark registry, and are recorded in the experiment receipt. Its private
lock resolution adds only the previously missing canister-to-secp dependency
edge; no package version or algorithm dependency changes.

IC profile requirements: preserve paired unprofiled/profiled calls with the same
artifact and inputs; complete page-charge origins, reconciled instruction
ledgers, accessed/dirty sets and module hashes; before/after snapshots with
read/write masks for regions 16, 25, 26 and the actual runtime allocation pages.
Report coverage/truncation and observer deltas. Confirm that candidate success
no longer reads linked G, identity or GLV constants before expecting a page win.

If SDK placement changes later become necessary, isolate them in this private
SDK copy and qualify full RRT/RRts before any product merge. This candidate
currently makes no SDK changes.
