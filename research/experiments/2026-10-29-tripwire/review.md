# Independent Tripwire runtime and evidence review

2026-10-29. Reviewer `/root/trusted_encode_review`.

**Verdict:** no unresolved request-lifetime, memory-safety, cap-order or evidence
join blocker was found in the reviewed Tripwire implementation. The measured
fixture supports substantial reductions for selective reads and bounded chunked
access. Eight-byte scalar access to the complete body is substantially slower
than the ordinary Wire path and must remain an explicit tradeoff.

The product commit is
`2b4884840bb97e8851d8d8a4b4a3203848e83606`. I reviewed the core, derive and SDK
entry implementation independently of their authors. I authored the benchmark
fixture and runner, then audited the root-owned build/test/IC evidence, including
independent Python reconstruction of its byte and result oracles. Thus the
fixture code itself is not an independently authored second implementation.
I did not run Cargo, compile Wasm, start/stop PocketIC or execute the canister
calls. This review is the only file written in this final review task.

## Source and lifetime boundary

The reviewed implementation has one compiled fixed layout and no runtime schema
registry, field-name lookup, Serde decoder or whole-payload staging buffer on the
Tripwire read path. The prefix is `TPW1`, a little-endian u32 header length and a
16-byte compiled schema identity. Generated field offsets, widths and bounds
are fixed by the declaration. The fixture's header is 57 bytes; the library
checks `24 <= N <= 2048` at compilation.

Relevant SDK owners are `ver1/crates/cdk-rsx-tripwire/src/{source,request,view,scalar,builder}/mod.rs`,
`ver1/crates/cdk-rsx-tripwire-derive/src/lib.rs` and
`ver1/crates/cdk-rsx-macros/src/export.rs`.

- Total source size and the format's u32 address limit reject before any source
  copy. A truncated fixed header also rejects without a copy. Opening reads the
  24-byte prefix first; wrong magic, schema or compiled header length rejects
  before fetching the fixed-header suffix. No variable payload is copied there.
- Integer and inline-byte-array getters use sealed all-bit-valid scalar types
  and compiled offset/width assertions. Boolean reads retain representation
  validation. Pointer-sized integers do not enter this fixed-width format.
- Selecting a variable field checks its declared maximum, checked u32 offset
  plus length, start at or after the fixed header, and end within the admitted
  source. Only that descriptor is validated. Range reads additionally check the
  field-relative interval and caller storage before copying. Chunk increments
  cannot overflow because their count is bounded by the remaining field length.
- The private IC source caches the current argument length and reaches callers
  only through a higher-ranked synchronous callback. Generated request/field
  handles cannot leave that scope or escape inside a future. Tripwire endpoint
  macros reject async handlers and preserve the normal executor/guard boundary.
  No epoch registry or runtime lifetime census is introduced. Merely marking a
  handle non-Send would not have established this boundary; the scoped API does.
- Successful byte/text results borrow caller storage rather than the IC source.
  Copied owned values or caller buffers may therefore survive after the request
  scope ends. UTF-8 is checked on fetched text; partial reads splitting a code
  point fail. A failed custom source copy may modify its destination but returns
  no successful field view. Source implementations own their immutable-content
  contract while borrowed.
- Client builders check field/output bounds before publishing a successful
  slice. Owned encoding reserves fallibly before resize/copy. Request opening
  and lazy reads allocate no payload output. A consumer explicitly requesting a
  complete body may allocate its own destination; that does not introduce an
  additional owned raw-message copy.

The format deliberately does not globally validate unused fields, require
disjoint variable-field spans, or canonicalize trailing/overlapping data.
Authentication, business validation and any required normalization remain
consumer obligations. Successful header-only handling of an unused invalid
descriptor is intentional. Empty chunk scratch follows ordinary zero-length
read behavior; callers needing progress supply nonempty scratch.

## IC argument-copy source support

I inspected local IC source
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`, separately from the measured server.
`rs/embedders/src/wasmtime_embedder/linker.rs:522` passes the requested copy size
to system-API charging. Its charging helper combines fixed overhead with the
byte charge; at this source revision argument-copy overhead is 500 and byte
charging is one instruction per requested byte. The system implementation at
`system_api.rs:2660` validates the destination range and argument offset/size
subslice, then copies exactly that requested span.

This supports selective range copying from current IC arguments. It does not
establish a universal mainnet fee or remove the fixed cost of each copy call.
The measured binary is frozen PocketIC SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Page/instruction conclusions below use its actual traces, not an estimate from
the local source or allocation size. Both protocols still receive the complete
1 MiB body over ingress; the gain concerns Wasm request access and decoding,
not eliminating network payload delivery.

## Native and artifact verification

I read and independently summed the root-owned native logs: **70 passing tests**,
zero failed or ignored: 55 SDK/derive/entry/doctest tests, 13 additional adversarial
bounds tests and two fixture tests. Four of the 55 are Tripwire compile-fail
checks for escaping a request, escaping a field, and futures capturing either.
The same log also contains two pre-existing SDK compile-fail tests. The 13-test
macro unit group in that log is distinct from the separately run 13-test bounds
target; these totals do not double-count that target.

| Native evidence in `playground/tripwire-20261029/` | SHA256 |
| --- | --- |
| `sdk-tests.log` | `841fc2f0325ad6b38756a672c82b9bcb146f67452ec46dfb8491475a9e24bcc0` |
| `bounds-tests.log` | `2a2a5eb2b41fdd2ecc3556474513f963a5c50f9fd59ed2ac1f4075669ccb369f` |
| `probe-native-tests.log` | `151240b51b34e1e43023b04f5111e0f4803b0ddd6c21f154e31613b5b703fed8` |

The actual canonical artifact is under
`/dev/shm/tripwire-20261029/artifacts/probe/`, stem `tripwire_probe`.
I verified all **387 source records**, all **18 artifact outputs**, every decoded
source-archive length/hash, archive-to-source-before equality, manifest-to-before
equality and canonical-to-detached-build equality. Both source-unchanged flags
are true. I subsequently checked every source record against the current bytes:
all 387 still match after the product commit and documentation updates. Those
later documentation edits are outside this compiled source closure.

The manifest's umbrella commit is Newstack
`d3a7b29a6f3de405a97fdec1afadf469edd1ce08`; it is not the SDK product revision.
The exact source receipts and the verified current-source join bind the tested
implementation. The build is wasm64, nightly-2026-10-15, thin LTO, one codegen
unit, optimization 3, abort panics, and no application features.

Both archived Cargo metadata documents resolve `ic-wire 0.7.21` from the registry.
The ordinary baseline uses the existing SDK typed argument/owned Serde path and
the published codec. The stopped optional-encoder IC Wire experiments were not
merged or used as this control. Ordinary typed/raw paths retain their existing
behavior; this new protocol is explicit and separate.

## Work, copies and measurement boundaries

The fresh-image fixture uses the same prepared Wasm for three separate route
canisters: ordinary Wire, normal uninstrumented Tripwire, and fixture-counted
Tripwire. Every valid request has the same logical 1,048,576-byte deterministic
body, 32-byte small field, user ID, mode and nonce. Encoded sizes are 1,048,665
bytes for Tripwire and 1,048,623 for Wire. The different formats and lengths are
recorded rather than described as byte-identical.

The runner verifies **one physical full-size update per route before tracing**,
using user rejection. These three startup warmups are retained and excluded from
performance. Layout queries alone are not substituted for an update warmup.
It then captures three physical updates for each of seven cases and each route,
rotating route order: **63 measured updates**, with all samples retained.

The counted route wraps the real scoped IC source with fixture-only counters,
then opens the generated request once. There is no duplicate header read and no
production counter feature. Its cost is excluded from the normal-route comparison.
The observed copy contracts include the two fixed-header reads:

| Case | Source copy calls | Source bytes copied |
| --- | ---: | ---: |
| Reject by user ID | 2 | 57 |
| Accept header only | 2 | 57 |
| Read small field | 3 | 89 |
| Two 4 KiB partial-body reads, one reused buffer | 4 | 8,249 |
| Whole body into one caller buffer | 3 | 1,048,633 |
| Whole body through 4 KiB chunks | 258 | 1,048,633 |
| Whole body through 8-byte scalar chunks | 131,074 | 1,048,633 |

I independently reconstructed all **66 measurement/warmup request hashes and
report oracles**; the canonical descriptor/schema digest; payload SHA256; FNV
checksums; source-copy counts/bytes; and all 21 three-sample summaries. The schema
is `1e348d79ba23fff1f55ab90c083e257c`. Small/body payload SHA256 values are
`50531fb9b62ac46fac46d42d9a1bfec720e9933759d566cb863b38146e78e02b` and
`4f5b30ff4700701e593845f9c135d082f76d84bf89e4c018a8e2083cb05fb6ff`.

Whole-call replicated traces include generated argument handling, copies,
decoding, business work, reply, cleanup and included page charges. Counter0 starts
inside each handler, so it excludes generated request admission/copy/decode and
response handling; scratch initialization, selected reads and hashing occur
inside it. Body counters are attribution, not whole-call cost or a pure codec
measurement. Tripwire replies use a fixed 64-byte report; ordinary replies use
Wire encoding of the same report fields. Their response formats differ, and the
whole-call comparison includes that actual endpoint behavior.

## Measured complete-call results

The normal Tripwire and ordinary values below are complete replicated
instructions per call. In this frozen run all three samples in every route/case
are equal, so minimum, maximum and mean coincide. This is a small deterministic
sample, not statistical confidence, mainnet throughput or a general schema claim.

| Case | Normal Tripwire | Ordinary Wire | Tripwire change |
| --- | ---: | ---: | ---: |
| Reject by user ID | 167,905 | 7,870,134 | -97.8666% |
| Accept header only | 167,908 | 7,870,133 | -97.8665% |
| Read 32-byte field | 168,908 | 7,870,486 | -97.8539% |
| Read two 4 KiB body ranges | 255,316 | 7,944,248 | -96.7862% |
| Whole body into one buffer | 14,424,025 | 17,307,740 | -16.6614% |
| Whole body through 4 KiB chunks | 10,824,585 | 17,325,877 | -37.5236% |
| Whole body through 8-byte scalar chunks | 95,981,604 | 26,613,813 | **+260.6458%** |

Included page instructions are 160,000 for normal Tripwire's selective/chunked
cases and 2,880,000 for its whole-body buffer case; ordinary Wire is 5,760,000
for these requests. These are measured components already included above; adding
them again would double-count. Do not infer allocator occupancy, resident RAM or
which individual object caused every charged region from these totals.

The tiny scalar case demonstrates the fixed cost of many IC copy calls.
Selective access is not a promise that every access granularity wins. The
counted scalar route is slower again because it instruments 131,074 calls;
those instrumented instructions are not used to headline Tripwire performance.

## Full raw-trace and boundary audit

I hashed, decompressed and audited **all 192 trace shards and all 63 execution
rows**, rather than a bounded sample. Every raw length/hash, installed module
identity, complete-detail/no-drop flag, ordered sequence, accessed/dirty range
bound and dirty containment check passes. Actual page charges equal the frozen
server's 80,000 instructions per accessed/dirty 64 KiB region, and remain within
each execution's complete instructions.

Every measurement joins its exact shard ledger. Cell/shard/global sums match
the completed trace and result: 21 normal Tripwire, 21 ordinary Wire and 21
counted Tripwire updates, no errors and no captured warmup/query/other executions.
The complete captured ledger is 1,028,473,413 replicated instructions, including
144,000,000 page instructions; discarded work is zero. This combined ledger
includes the deliberately separate counted route and is an integrity total,
not the normal-route performance comparison.

Eight actual rejection checks cover wrong magic, schema and header length,
truncated header, total-byte admission, a selected offset before the header,
selected field length above its bound and selected data beyond source end.
The ninth boundary record verifies that an unused invalid descriptor remains
unread and a subsequent valid selected read succeeds. Source ordering and native
CountingSource tests establish before-copy refusal; the ordinary memory trace
does not separately instrument every IC copy API byte. Exact copy observations
come from the separate counted route.

This qualifies fresh synchronous request handling for the pinned fixture. It
does not qualify RRT, financial replay, retained-byte upgrades, KEEP/migration,
callback recovery, or a later changed protocol/compiler/server/artifact.

## Evidence receipt

Paths below are relative to `/dev/shm/tripwire-20261029/` unless stated otherwise.
Their recorded source paths remain historical provenance after packaging.

| Evidence | SHA256 |
| --- | --- |
| `results/first/result.json` | `e10976c9587d55351935cf2005f87d0f7a605f39c1914b5f9c49f2f649e334c6` |
| `artifacts/probe/tripwire_probe.manifest.json` | `dcf1e52be51a016e23e36f1d3f500bdf352230c8dd67981d5910947f78fc330b` |
| Prepared Wasm | `ba8802d188c1fdce0aeaf38544ec77dac56f600b6ec3619a5a7b411853a3e5cf` |
| Source-before | `8a1f6f84a765f34c60b7fe948d4ac251801b2e6406b3afef562f49ee068ebe79` |
| Source archive | `3f767465449d682453dfbde98f2a14877a3aa53739956c3ce938749394eb2100` |
| Detached build receipt | `2b0307c39dc6af483d90a64a912c55e7ebbd87f1f84174af51155750414ba4e9` |
| Wire metadata | `ae05db02aac91c083aaa576c9031c5ca9701e4bd5fd94d0fe2f67cc828378d32` |
| Cargo metadata | `e5ab2a3ca054746e3bc3ca1b26b1eedf4a830c7c8bbaedabb998f22363fc194a` |
| Complete trace index | `e6886f5729232dda2e0a18d2555c47ca08e0f37e3e7b177fd6c533e77bc9a840` |
| Actual `probe/run.mjs` | `ca1e75820c3b11c781fda3dece135316cb3e553efae4a15fe7a87c51d01934fa` |

The result-to-manifest/Wasm, runner and actual server hashes all match. No
remaining source or receipt join blocker was found in this reviewed scope.
