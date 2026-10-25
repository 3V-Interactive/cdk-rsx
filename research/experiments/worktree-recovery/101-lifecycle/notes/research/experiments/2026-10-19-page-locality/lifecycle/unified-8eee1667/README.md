# Compact first extents: partial improvement, remaining pooled-refill cost

This checkpoint tests runtime allocator `8eee1667` against the unchanged
`296f6309` control on the same immutable PocketIC server (`1fc9e6f5`). It is not
selected. The ordinary retained/stable screen has 24 intervals and 214 actual
updates per arm, after 210,000 records were populated in prior calls. Outcomes,
affected state, observer counts, and source/artifact guards passed.

| Whole generated-wrapper instructions, all 107 measured calls per backend | Control | Candidate | Change |
|---|---:|---:|---:|
| Retained | 227,980,733 | 234,166,404 | +2.713% |
| Stable | 204,473,617 | 206,376,404 | +0.931% |

The three native-traced calls show the narrower result:

| Call | Total instruction increase | Additional page instructions | Other increase |
|---|---:|---:|---:|
| Retained preview | 180,441 | 160,000 | 20,441 |
| Stable transfer | 25,189 | 0 | 25,189 |
| Stable preview | 22,638 | 0 | 22,638 |

The retained call still accesses and dirties region 33; the stable calls have
exactly the control's page sets. Each native trace includes the ordinary typed
wrapper, not only the business body. No timing prewarm or probe was added to
these ordinary Wasms. The [full comparison](cheap-comparison.json),
[ordinary raw samples](cheap-candidate.json.gz), and
[native comparison](native-comparison.json) preserve all measured values.
The unchanged control samples are [reused by hash](../sdk-screen/baseline.json.gz);
the initial unified rejection has its own [packet](../unified-67ea4204/README.md).

## Separate allocation diagnostic

A separate diagnostic artifact uses the same ordinary typed retained preview,
with a memory-free recorder in the allocator and raw start/stop endpoints.
The recorder writes a fixed scratch buffer outside allocation domains. The
host runs recording off/on from the same populated snapshot, with the ordinary
untimed no-op before each. Native tracing brackets only preview; logs are
retrieved after recording stops. No query is inserted into the measured call.

The recorder saved 116 events with no overflow. It exported all four events
whose user/row/extent intersects region 33, plus three preceding context events.
Completeness applies to that filtered set, not to exporting all 116 events.

| Event | Operation | Request | User address | Extent start | Extent bytes |
|---|---|---:|---:|---:|---:|
| 35 | Allocate, general | 1,600 bytes, align 8 | `0x20dc68` | `0x20d5e0` | 16,384 |
| 37 | Allocate, general | 64 bytes, align 8 | `0x2115e8` | `0x2115e0` | 4,096 |
| 38 | Free first pointer | — | `0x20dc68` | `0x20d5e0` | 16,384 |
| 85 | Free second pointer | — | `0x2115e8` | `0x2115e0` | 4,096 |

Both extents have flags `0x0a`: ordinary pooled slabs in the lower general domain,
not first extents or descriptor banks. The 1,600-byte request's slab has three
live/bumped slots at that event. The 64-byte allocation itself lies in region 33
(`[0x210000, 0x220000)`), immediately after the 16 KiB extent. These events identify
allocation size and placement; they do not establish the Rust source callsite or
which semantic object owns either allocation. An extent's overlap alone also
does not prove every byte of it was touched.

Recording off has the exact ordinary 8eee accessed/dirty sets, outcomes,
affected state, and main/stable capacities. Recording on adds only scratch
region 257 to both accessed and dirty sets and preserves those business and
memory oracles. Its instruction count is diagnostic overhead, not a replacement
benchmark result:

| Retained preview variant | Generated-wrapper instructions |
|---|---:|
| Ordinary 8eee | 1,994,569 |
| Diagnostic, recording off | 1,995,215 |
| Diagnostic, recording on | 2,169,458 |

The diagnostic's static heap boundary is 64 bytes higher. Its protected upper
runtime gap is 2,293,760 bytes rather than 64 bytes; low codec/general boundaries
are unchanged. The populated main capacity remains 1,085,603,840 bytes and stable
capacity remains 65,536 bytes. The successful ordinary prepare/check-candid path
contains no page-profiler markers, exports, or injected page probes. See
[profiles](profiles.json), [raw diagnostic result](allocation-diagnostic.json.gz),
[raw HTTP](allocation-http.json.gz), and [qualification](qualification.json).

An earlier attempt used `prepare --page-profile`, which injects full page
instrumentation; that profiler overwrote the allocation recorder's scratch.
It is **invalid**, and no allocation conclusion uses it. The malformed operation
zero and exact build identities are retained in the
[failed preflight](invalid-preflight.json.gz). The corrected diagnostic uses a
separate allocation-trace feature and ordinary preparation. The host now also
rejects invalid operation codes. Production/tool validation was not weakened.

The [guest-only diagnostic patch](guest-diagnostic.patch) is for an isolated
8eee experiment checkout, not production adoption. The
[build driver](build-allocation.sh) and [run driver](run-allocation.py) preserve
canonical preparation and exact source/binary identity. The host helper is
[`sdk-allocation-trace`](../trace-runner/src/bin/sdk-allocation-trace.rs).
[Provenance](provenance.json.gz) includes the closed source and execution guards;
the owned server was terminated. Independent IC review confirmed all 55 execution
inputs, 429 source inputs, event arithmetic, native page sets, and business
oracles. No full SDK or new lifecycle qualification was run for this mixed
performance checkpoint.
