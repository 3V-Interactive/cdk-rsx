# Round 3 generated Tripwire construction

This lane owns only the SDK Tripwire runtime and derive. The isolated factory
worktree is `/srv/shared/code/newstack/playground/tripwire-r3-20261030/codegen`,
based on factory `c58f99e2b32d8f8eb08455253633440dafe77adc`. Its nested SDK is a
local Git worktree based on `ca57c29142bb71a427f379d04dbde19eabb5be72`; only
compiler/dependency caches are linked. The factory uses the existing combined
worktree's sparse pattern. No historical research tree was checked out.

The selected control is the installed 3,648,656-byte artifact at
`/dev/shm/tripwire-opt-20261030/combined-artifacts/reactor_cell.wasm`, SHA-256
`89c6f4fe6a9b8a84e486aae7603e65edbf000fe72cac02009f3c57eb7c661b60`.
The supplied control ledger is 82,316,839,464 instructions and
344,419,837,928 cycles. Matched Heavy16 must preserve 19,200 workflows,
594,000 steps, 180,000 endpoints, 360,000 frames, 1,024 verified blocks, 29.4 s
simulated duration, and root p50/p95/max 4.8/12.6/19.8 s. A source edit alone
does not establish any measured improvement.

## Compiled scalar positions

SDK commit `28c0336f13bb2bbd4468bde7976f8074eee0b189` independently adds
`MessageName::SCALAR_OFFSETS: [Option<usize>; FIELD_COUNT]` from the same parsed
layout as getters. Payload entries are `None`; scalars are `Some(offset)`.
The receive lane can bind named offsets in constant evaluation without
hardcoded wire positions, runtime metadata or a schema registry. Only the new
associated name is reserved. Native tests contain const-evaluated positions,
comparison with native `FIELDS`, and reserved-name rejection. Before the target
lease, pinned rustfmt and SDK documentation checks passed; compilation was not
yet run.

## Candidate: complete generated fixed writes

The baseline WABT output is
`/dev/shm/tripwire-r3-codegen-baseline.wat`. In its
`CommandMessageArgs::encode_into` (line 8325), zero stores covering bytes 1..35 of
the 36-byte fixed area remain before its scalars and boundaries are rewritten;
the compiler already eliminates clearing the first scalar byte.
Some scalar writes following payload helper calls also retain dynamic slice
checks and their trap branches. This is installed-code evidence for redundant
construction work, not a count of its runtime contribution.

The candidate emits scalar writes together through a compiled
`[u8; FIXED_LEN]` slice after the existing complete-size/bound preflight and
output-capacity check. Scalar-only messages then return that exact fixed slice.
Messages with payloads append them through a generated-only initialized-storage
Builder constructor; this path preserves caller storage instead of clearing the
fixed area first. The derive owns every scalar and packed boundary position and
writes every fixed byte before successful finish. Handwritten `Builder::new`
keeps its zero-initialization behavior.

The encoding and field order are unchanged. Bounds still precede writes;
payload appends remain in declaration order. Typed children still check both
returned pointer and length, and changing/invalid custom lengths remain
rejected by the existing checks. No source lifetime, persistent layout, schema,
remote identity, ownership, replay or admission contract changes. There is no
unsafe code, new buffer, runtime cache, broad inline annotation or domain
narrowing.

Existing Tripwire tests cover canonical bytes, field/child caps, direct child
writes, malformed returns, changing lengths, bool validation and source-copy
boundaries. A focused mixed-field test additionally covers complete overwrite
of existing nonzero storage with empty/nonempty interleaved payloads and a final
payload preceding later scalar declarations.

## Ideas held or rejected before implementation

- Removing the duplicate `encoded_len` call from owned/typed encoders was held:
  typed custom-message tests deliberately reject changing sizes before an
  implicit tail is published. A broad bypass would weaken those checks.
- Request fixed-header initialization was held: safely avoiding its zeroing
  would need a different initialized-span constructor or a scoped backing
  representation. This candidate needs neither new unsafe code nor a larger
  request carrier.
- The previously rejected small-chunk and split-owner experiments were not
  repeated.

## Verification status

Pinned direct rustfmt and `git diff --check` pass. The SDK documentation checker
passes (383 local links in 64 Markdown files). The root granted the shared
target lease at `/dev/shm/newstack-rrt-parity-20261027/target` after its control
build; no Cargo/build command ran before receiving that lease.

The frozen candidate is factory
`f60ed8b8a8cee4d1dc0fe9bfcfabd9722d942add`, SDK
`08d687941f23e18a9ecdf1961cf7f6af170d5e50`, with SDK tree
`cb7e5bf958386c5da107ab2e3c64e762e057ce71`. The content manifest over all 429
tracked SDK files hashes to
`b66772488c0f3d35406455f1693e2cfd96767befbb9f0b818c45c6fb274958cb`;
the algorithm and every file hash are in [source-before.json](source-before.json).
The identical [source-after.json](source-after.json) and clean SDK status guard
the complete native window. This experimental factory commit freezes its actual
gitlink; the root handles current SDK documentation-link refresh on integration.

Full locked/offline metadata passed with 31 SDK workspace members and 140
resolved packages. The focused Tripwire and derive command passed all 108 unit,
integration and documentation tests, including compile-fail lifetime checks.
The [native receipt](native-receipt.json) records commands, log/metadata hashes
and scope; [tests.log](tests.log) preserves the complete output. The target lease
was returned immediately after the source guard. Native results do not establish
install, KEEP, performance or application qualification.

The independent IC source reviewer passed the frozen source: the packed fixed
partition has no gaps, scalar writes cover scalar intervals, and successful
existing payload appends cover every nonfinal boundary. Scalar-only/empty
messages and zero-byte arrays remain valid, and bool, integer little-endian and
inline-array representations match the sealed scalar codec. The reviewer found
no unsafe, lifetime or schema change. The [baseline WABT excerpt](baseline-command.wat)
and [static receipt](baseline-static.json) preserve the installed-code target;
the [native compiler version](native-toolchain.txt) records the pinned compiler.

## Prepared artifact inspection

The fresh Round 3 control is 3,649,180 bytes with SHA-256
`6160b8fb71ebe323f89cd7cd32b1ae5a95fdf4408312ed4fd404159e5db9f695`.
The frozen codegen candidate is 3,649,854 bytes with SHA-256
`6d0df8b1120ad37b48c8c157aa54bdac124118d20459979c1d0887fd327f1066`.
Both are prepared canonical artifacts. Their 674-byte delta is +0.01847%, below
the 2% size budget. The root's fresh control reproduces the accepted Heavy16
instruction/page/cycle/work result; source relocation alone did not qualify it.

WABT confirms the intended local changes in `CommandMessageArgs::encode_into`:

- Its body shrinks from 743 to 508 bytes.
- The preliminary fixed-area zero stores disappear.
- All five scalar `slice_index_fail` calls and their `unreachable` trap branches
  disappear. Complete-size and external field-limit checks remain.
- The compiler outlines one additional payload byte helper. There are two
  payload helper calls instead of one, while total static calls fall from six
  to two. Local body shrink does not establish whole-program code shrink or a
  dynamic instruction saving.

The complete Code section grows 591 bytes with three more defined functions;
Data falls eight bytes, the name section grows 88 bytes and function declarations
grow three bytes. These sum to the installed 674-byte growth. `encode_batch`
stays 4,651 body bytes and `BatchPacket::open_window` stays 351 body bytes; equal
body size is not a claim of instruction identity. The candidate is an encoder
optimization and leaves request opening machinery unchanged.

The [canonical WABT receipt](canonical-wabt-receipt.json) pins both artifacts,
their build receipt hashes, sections and selected functions. Raw WABT evidence is
in [the control excerpt](control-command.wat), [candidate excerpt](candidate-command.wat),
[normalized diff](canonical-command.diff), [static opcode counts](canonical-opcode-counts.json),
[control sections](control-wasm-sections.txt) and [candidate sections](candidate-wasm-sections.txt).
Every tracked SDK source hash remained unchanged after the canonical build.
No Cargo command ran during this read-only comparison.

## Selection: rejected

The root and independent IC reviewer's complete Heavy16 audit report
82,318,369,464 instructions and 344,422,897,928 cycles for this candidate:
+1,530,000 instructions and +3,060,000 cycles versus the exact control. The
increase is entirely timer-executor computation outside the page bucket. Pages,
exact work, traffic, configuration, latency and memory remain equal. The proven
local encoder shrink does not earn a whole-workload win, so the runtime builder
candidate is rejected. Static inspection alone does not establish that the extra
outlined helper caused this increase. The independent `SCALAR_OFFSETS` commit
remains separately useful to the receive experiment.
