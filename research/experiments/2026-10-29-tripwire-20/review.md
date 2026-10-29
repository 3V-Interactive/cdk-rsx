# Independent review of the twenty-case protocol comparison

Status: qualified for this exact twenty-case suite. Independent checks covered
all 540 recorded physical updates, three excluded startup receipts, four complete
artifact/source archives, the actual host source pins, all summaries and all
eight official size inspections. No blocking finding remains. Tripwire beats
Wire in 12 of 20 steady cases and SDK Candid in all 20; the eight Wire regressions
are part of the result. This does not qualify an application or protocol change.

The SDK remains clean and read-only at
`2b4884840bb97e8851d8d8a4b4a3203848e83606`. The reviewer ran no Cargo builds,
servers, or guest benchmarks and changed only this note. Read-only verification
used the retained results and independently reproduced payload digests.

The accepted result is `/dev/shm/tripwire-20-20261029/results/run3/result.json`,
SHA256 `51ea900d874fcc4fb8be553eb3bb475b445d6e4dadc42697945ad0087e40effa`.

## Reviewed comparison contract

The authority is `bench/protocols/tripwire-20/CONTRACT.md`. The intended comparison
is one SDK/compiler/preparation configuration with three separate images, each
containing the same twenty update method names, and an otherwise identical empty
image. Request caps are 2 MiB. Published `ic-wire 0.7.21` stays on the ordinary
typed SDK route. Candid is the SDK's optimized private `cdk-rsx-candid 0.10.38`,
not an unmodified upstream Candid baseline. Tripwire requests and replies use
generated framing, including the scalar and other fixed replies.

The selected-work cases deliberately distinguish full reads, partial reads, and
early business rejection. Successful results must retain the same selected-byte
checksums, text validity, record calculations, and full returned content. An
early rejection for user zero, flags 128, or excessive row count may avoid
payload reads in Tripwire; this does not establish equivalent malformed-input
admission across these different protocols. Packed rows are explicit byte
records in every codec, not a comparison of general record-vector encoders.

The source review of `src/model.rs`, `src/wire.rs`, `src/candid.rs`,
`src/tripwire.rs`, `src/tripwire_types.rs`, `codecs.mjs`, and `oracles.mjs` found
matching shared business functions and producer formulas, real header rejection
conditions, efficient Serde byte adapters for all bulk DTO fields, and actual
generated fixed/variable reply
frames; host responses are fully compared with separately constructed logical
oracles. Descriptor bytes and schema digests come from native generated metadata
and are cross-checked by the host. Full byte scans use a reusable 4096-byte
buffer, partial cases fetch their specified ranges, and fetched text is UTF-8
validated. The roots are identical and empty; mutually exclusive features select
the codec routes, with no codec route in the empty control. No blocking static
source issue was found in these files, and the completed calls preserve these
logical results. Native CountingSource tests establish selected read ranges;
the real IC run measures complete execution/page fees. This suite does not add
a separate instrumented IC copy-count route or measure host ingress storage.

Frozen fixture source identities checked independently:

| File under `bench/protocols/tripwire-20/` | SHA256 |
| --- | --- |
| `src/model.rs` | `d0117ed5f358015be75ed857a996e73533c47f9e3f93b54511a0cc7f9a97df8a` |
| `src/wire.rs` | `53dc4e486e4bfaf1f199f953bc30aaa026f79333e7add40974f966228a1bedfd` |
| `src/candid.rs` | `bcf0bda924c0debf89601038ad29c839c5c39260050b6a27f29944e9f6d2f5d5` |
| `src/tripwire.rs` | `dac53656244c66c02782fbd30e3dba959e3e0993ae42df68973fcd0e10efc95b` |
| `src/tripwire_types.rs` | `1bd126b0512097dfbcb987e0f1abf06a478a5354a9cfbb37f06ad6ef110331b7` |
| `run.mjs` | `03bda9e5eaf70dad117c0ec448c25afef5941883e6fe4c12b77d2671d1ee7a74` |
| `codecs.mjs` | `22f66949119001b5a523668f52f0593b01d8d9cae748504fe80b8e84ba663119` |
| `oracles.mjs` | `87b0d608e992ed12cc8ead53c045291c60cd9ed5ca3e981b2ff2cf07a9cd0626` |

The host entries in this table describe the artifact archive snapshot, which
precedes two host corrections. They are not the measured host identities.
The accepted run's separate `sources.json` pins the actual scripts:

| Actual measured host file | SHA256 |
| --- | --- |
| `run.mjs` | `558f21fc8f0cb024e9ac99ecd3886c5bf136bf60ae1668fae0953f7d4346960b` |
| `oracles.mjs` | `0ec129c46bd7ebc35c959188a9553066d7607eda6a866f0d0b72192a136c064a` |
| `codecs.mjs` | `22f66949119001b5a523668f52f0593b01d8d9cae748504fe80b8e84ba663119` |

The entire archived/current diff is confined to accepting Cargo's empty
`default` feature marker and normalizing decoded record prototypes for logical
comparison. Blob normalization preserves extra fields. Independent negative
checks confirmed that changed values and extra fields still fail. These edits
change neither producer recipes nor guest work. Run1 stopped before server
creation on the feature assertion. Run2 retained three completed rows and four
raw traces: its fourth call returned the expected `false/0/18` Ack but failed
comparison because Wire's record had a null prototype. Both failures are
preserved and excluded from run3. No artifact receipt or archived source was
rewritten to pretend those snapshots contained the later host fixes.

All four manifests independently verified 394 source records and 18 outputs
each, including exact archive contents, original absolute paths, source-before
records and canonical build receipts. The 72 output files all match their
hashes. The four source archives are byte-identical, SHA256
`145619f8a275f94f56c1fd7e4a4bc438fecab2bd00d18e1d4ecb837978bf0952`.
All 392 other live source records still match; only the two disclosed host files
differ. The factory source receipt commit is
`afaeae14531f95a5ede823a6dd7dad0f1e13e7b5`, separate from the SDK product pin.
All images use wasm64, nightly-2026-10-15, optimization level 3, thin LTO, one
codegen unit, aborting panic, identical Rust flags and the same canonical Wasm
tool SHA256 `cd68ddb86c270684f7212a09e6d484529d5f6cc956cd7c27f2ec7eb1a77c6c48`.

Manifest SHA256 values, in Tripwire/Wire/Candid/empty order, are
`6ea235895713f15db803070de15e12e903ad1bc370dbc1825e9824d7c51a96d7`,
`b9a04ef7e0772689bab2ac1ba9b8b138ab20d13b969c72b573ed107a9ee1015b`,
`b41d2ad29c1179cdb200a67ff81fec020b6cc5043f085e1b0e70f472982f941f`,
and `059f726db696d7f924a90c4216f9123d7ad8b09b0786b62eea605fd61f3a7bfc`.

## Candid ownership, limits, and caches

The SDK manifest identifies version `0.10.38`. The input cache in `src/de.rs`
retains only the last fully validated header, bounded to 4096 encoded bytes and
256 type entries, with exact prefix matching and stricter-limit fallback to the
ordinary parser. It retains no input values. The output cache in `src/ser.rs`
keys statically compiled tuple types and stores finished type-table headers;
each call still serializes its values and output bytes. Cached headers do not
make value decoding or replies free.

`DecoderConfig::new()` leaves quotas unset. Its default full error flag is true
on wasm64 because the condition tests `target_arch = "wasm32"`. The fixture
explicitly chooses 67,108,864 decoding-work units, 1,048,576 skipping-work units,
a 64 KiB header limit and 4096 type-table-entry limit, and sets
`full_error_message(false)`.
These finite quotas comfortably cover the small fixed schemas and selected
valid payload sizes. Its `decode_owned` helper requires `DeserializeOwned`,
finishes `decode_one_with_config` (including `done` and local deserializer
release), then explicitly drops the raw argument Vec before returning to
business logic. Its consuming business closure also drops the decoded request
before ordinary reply encoding; echo paths move only the logical returned
payload into the reply. This matches the typed handler lifetime. This removes
simultaneous raw/decoded
retention during business logic; owned decoding still copies incoming data and
can temporarily hold both buffers while decoding. The fixture selects the
SDK's `serde_bytes` feature and disables unused printer/bignum defaults for these
fixed-width DTOs; it is not a default-feature upstream-crate size measurement.
The SDK's ordinary Wire route separately uses its existing 128-byte request
scratch optimization and default finite limits (2 MiB bytes, 64 MiB conservative
allocation, 9 Mi nodes, depth 64). Candid uses the existing raw-Vec route as
specified. These are the selected SDK APIs, rather than a claim of identical
codec entry implementations. All bulk test inputs fit their finite allowances.

## Lifetime and copy boundary

The frozen Tripwire core holds the compiled fixed header and borrows an
immutable source. The private local IC source is lent through a higher-ranked
synchronous callback; generated request/field loans cannot escape its return
type or cross an await. The source cap is checked before header copies. The
request validates magic, exact compiled header length and schema, and validates
only a selected variable descriptor before a read. Its offset/length addition,
header floor, message extent and field bound are checked. Returned read slices
borrow caller storage. These are the previously reviewed product boundaries;
this benchmark makes no SDK runtime change.

Local IC source research uses `/srv/shared/ic` at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`, distinct from the measured PocketIC
binary. In `rs/embedders/src/wasmtime_embedder/linker.rs`, `msg_arg_data_copy`
charges the 500-instruction system API overhead plus the requested byte count;
the corresponding `system_api.rs` implementation validates the destination and
incoming-payload subrange and copies that subrange. A 1 MiB incoming argument
therefore does not itself require a 1 MiB Wasm heap copy. This says nothing about
network ingress cost or the host's already-held message storage.

The same local source charges `msg_reply_data_append` overhead 500 plus fifty
times the appended byte count and copies the specified heap range into the
bounded accumulated reply. Large replies necessarily retain that transmission
cost even when request access is selective. These are source-model findings,
not a claim that the measured binary was rebuilt from this local commit.

## Complete-call receipt audit

The measured server is the frozen PocketIC 16.1.0 with verified SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
One physical update per codec preceded tracing. The recorded initial suite
is not a globally cold type or codec measurement: startup and earlier cases can
warm shared Candid types and header caches. Eight subsequent physical calls per
case and codec rotate codec order in case-major blocks. The first steady call
after a schema switch remains included. First-pass and steady samples must remain
separate; all 60 exact mean/min/max summaries were recomputed from their eight
steady calls. The audited schedule contains 60 initial and 480 steady executions,
excluding the three startup updates. Shared shape changes may affect the
single-entry Candid input cache, which is part of this suite order.
The eight steady inputs intentionally vary numeric boundaries and producer
seeds; their range is not eight repeats of one identical input. Each matched
case/repetition uses the same logical input for all codecs. These eight-call
blocks characterize this exact suite, not statistical confidence, sustained
throughput, concurrent load, or a whole application workload.

Complete replicated instructions from native traces are primary, including
reported 64 KiB access/dirty-page instruction charges. Those charges are already
in complete instructions and must not be added again. Page access/dirty counts
are metered geometry, not retained heap size. A body `performance_counter(0)`
interval would omit bracket-external work and can miss deferred charges; a
near-zero body result is not a nearly free complete call. This suite uses
complete traces and no body-counter substitution.

Every one of the 540 gzip raw captures and its receipt was checked, rather than
a sample: exact raw/compressed lengths and hashes, one distinct ingress
identity, the expected update method and installed uncompressed module hash,
one completed/committed physical attempt and slice, slice/round/row instruction
agreement, complete memory details, zero drops/aborts/truncation, and no query or
inspection executions. All heap range bounds/order and dirty-range containment
were checked. Stable memory access is zero. Each page fee equals exactly
`80000 * (accessed_64KiB_regions + dirty_64KiB_regions)` and is included in the
complete instruction count. Captured charge rules independently identify 4 KiB
OS pages, 64 KiB metered regions and page overhead 5000. All runtime-cost
truncation/incomplete flags are false. Recording is stopped before snapshot
retrieval, so `runtime_costs_recording=false` in retained snapshots is expected.

Across the 540 updates there are **3,695,827,140 complete instructions**, including
**869,040,000 page-fee instructions**, 5445 accessed regions and 5418 dirty
regions. The 540 exact raw JSON payloads total 287,412,901 bytes; their gzip files
total 32,689,543 bytes. They share one server generation and 540 distinct ingress
identities. `rows.ndjson` exactly equals the result's row array. All 180 order
records match the independently reconstructed case-major schedule and codec
rotations. All 18 host source pins, server binary/catalog, host Candid package
and entry, 40 generated schema hashes, and native layout receipt were checked.

The audit regenerated all 540 encoded requests and all 540 expected encoded
replies from the logical recipes and matched their retained lengths and SHA256
digests. The five Candid Blob reply cases use a different legal type-table order
from ordinary JS construction: Rust reserves the outer record before its vector
child. Official JS `IDL.Rec` reproduced that ordering for their 45 replies, which
also decode through the ordinary Blob record type. This verification changed no
measured Candid path and used no hand-built Candid framing. All other 495 reply
digests matched ordinary expected encoding directly.

Native logs were read without rerunning builds: Tripwire 10, Wire 5 and Candid 5
passes, with four shared model tests repeated across feature builds, for 12
distinct tests. Host checks report PASS for 20 cases with native layout checked.
Earlier failed native attempts remain preserved separately.

The frozen runner uses `createMethodCodec` from the selected artifact's exported
Wire runtime. An earlier draft loaded that runtime but ignored it; this was
corrected before freeze. Indirectly loaded generic host Wire imports and both
generated runtime modules are also covered by the host source pins. The runner
checks physical attempt count, installed module hash, update method identity,
complete instruction capture, full response equality and page-fee arithmetic
per sample, then rechecks its source/tool/layout identities at completion. It
records raw and prepared WABT output and exact summary numerators/denominators.

## Gains, regressions and limits

Tripwire wins 12/20 steady means against Wire and 20/20 against the selected SDK
Candid. Whole-call costs, including page fees, support the selective-read and
rejection gains. Representative eight-sample means are:

| Case | Tripwire | Wire | SDK Candid | Tripwire versus Wire |
| --- | ---: | ---: | ---: | ---: |
| 04 short text echo | 410778.75 | 328024.5 | 498233.25 | +25.23% |
| 07 full 1 MiB scan | 10817566 | 17152753.875 | 17490261 | -36.93% |
| 08 reject 1 MiB by user | 166185 | 7705780.625 | 8043552 | -97.84% |
| 10 selected 4096-byte range | 221533 | 5950840.875 | 6302370.5 | -96.28% |
| 11 profile, skip avatar | 516794 | 2563820.75 | 2751875.125 | -79.84% |
| 13 packed rows | 343360 | 836798.5 | 1021502.25 | -58.97% |
| 18 generate 1 MiB reply | 73176139 | 72126557 | 76224507 | +1.46% |
| 20 owned 256 KiB echo | 15974904 | 15663007 | 16420548 | +1.99% |

The other Wire regressions are scalar case01 (+0.56%) and cases15/16/17/19
(+0.85%/+0.76%/+1.34%/+1.75%). Case02's win is only 0.032%; it should not be
presented as a substantial gain. The exact eight-call steady cohort totals are
895,547,374 Tripwire, 1,153,637,521 Wire and 1,235,504,990 Candid instructions.
Those sums weight the specified payloads and methods equally by call count;
they are not a universal codec score. This run gives no concurrency, upgrade,
RRT, migration, allocation-peak or end-to-end network qualification. The earlier
optional IC Wire encoder experiments remain stopped and unmerged.

## Official size audit

WABT `wasm-objdump 1.0.36` is installed at
`/home/devbox/.nix-profile/bin/wasm-objdump`; binary SHA256 is
`b3b369698d79ee6f732748b7ad94ca5893c50fb1f39af61ffc136ab02ee0f9b4`.
The retained `-h` output for all eight raw/prepared images was independently
reproduced byte for byte with that pinned tool. Uncompressed file and Code
payload bytes are:

| Image | Raw file | Prepared file | Raw Code | Prepared Code |
| --- | ---: | ---: | ---: | ---: |
| Empty | 194598 | 196561 | 127311 | 127815 |
| Tripwire, 20 methods | 266781 | 269105 | 192785 | 193290 |
| Wire, 20 methods | 271943 | 289373 | 197213 | 197717 |
| SDK Candid, 20 methods | 732346 | 734671 | 527069 | 527578 |

Relative to the identical empty control, prepared file deltas are 72544, 92812
and 538110 bytes respectively. Tripwire's prepared file is 20268 bytes smaller
than Wire's, but its raw file is only 5162 bytes smaller. The prepared Code
payload gap is only 4427 bytes (raw gap 4428). The official prepared section
table reports `icp:public cdk-rsx:wire` custom-section payload 15765 bytes for
Wire versus 298 for Tripwire, so typed interface metadata must be distinguished
from executable Code when explaining the larger prepared-file gap. Section
payload figures include their own encoded metadata. These are separate codec
images, not a mixed image with one codec credited for shared dead-code removal.

Code payload includes its count, body-size and local metadata. It is not an
opcode-only count or resident native machine-code size. Parsing the formatted
official-tool output introduces no handwritten Wasm binary parser.
