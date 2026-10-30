# Stage A source review

Reviewed SDK `4847007fcd6bd95c41b98a179f3affe77cf065d4`, application
adaptation `a3339f1d7512730176592ced5bafb95dfae00940`, fixture adaptation
`eab8c87a` and final integration `98534b45` against SDK `09e68c7` and
factory `a5417109`. This lane ran no Cargo, server or canister. Source review
accepts the core compact codec and Stage A boundary; one obsolete ACK fixture
expectation was reported and its source correction reviewed. Actual artifact
metadata and IC qualification remain separate pending evidence.

## Core format and bounds

The runtime removes magic/header-length/schema parsing and its associated
errors/helpers. `Request<N>::open` checks total cap, u32 representability and
minimum fixed length before reading exactly N bytes. N=0 performs no copy.
Fixed getters retain a const-evaluated offset/width proof; the sealed
FixedScalar domain excludes bool. Bool retains checked 0/1 interpretation.

The derive's variable count makes exactly the final variable boundary absent,
even when later scalar fields follow it in declaration order. Other variable
fields reserve four bytes each. Each getter receives its previous/current
boundary offsets as compiled constants, and `Request::bytes` reads at most two
u32 words. It verifies `start <= end <= source_len - N`, then its own MAX before
making a BytesView. Those inequalities prove `N + start <= source_len`, including
wasm32, so its non-checked addition is valid. A zero or final-empty interval is
legal. No earlier payload is scanned or reconstructed.

The generated builder validates all field bounds, total u32 size and output
capacity before modifying generated output. The low-level builder validates the
selected optional boundary position and destination before copying that field;
end-minus-N is safe because its cursor begins at N and only advances. Scalars
retain their declared widths and little-endian encodings. No narrowing of
integer/Nat values, registry, fallback format or local journal was added.

Source, view, uninitialized-copy and retained span algorithms are unchanged
apart from terminology. Their existing lifetime and exact-initialized-span
proofs remain in force. Unselected data stays in IC argument storage; slice
nesting borrows checked original ranges, and explicit owned reads fill the final
destination. New docs state exact source framing for final-tail records and
preserve minimum-length/trailing-unselected behavior for scalar-only records.

## Native metadata and tests

Metadata uses `format: tripwire-compact-1`, `fixed_len`, scalar `offset`, variable
`boundary_offset` (null for final) and bounds. Native `FIELDS` exposes separate
optional scalar/boundary positions. `SCHEMA`, descriptor and field metadata are
all absent from Wasm. The host metadata verifier checks its frozen build-time
fingerprint and complete compiled slots; it transmits no fingerprint. The
independently recomputed Submit metadata fingerprint is
`d5812f46dda42baf035fcfd6a84b33e3`, matching the source fixture.

Reviewed preserved SDK native logs in
`research/experiments/2026-10-29-tripwire-compact/sdk-native/`; log hashes match
SHA256SUMS, and source-before/source-after manifests are identical:

| Gate | Passing checks | Log SHA-256 |
| --- | ---: | --- |
| Tripwire/runtime derive | 49 tests + 8 doctests | `ea3c27f2dc340c5c3c05ed2653c657b6977d8ffc002611d4d15dd89a6dee5294` |
| SDK facade | 2 tests | `c5d605124e13e99d466e084dbe121361405e4b1372ccce0d965de6ec0e049f83` |
| SDK facade documentation | 11 doctests | `0ee68f28bddc76ca00dc465192ef172829184ed411b9ce1b58c93ce7fb6894e9` |
| Retained SharedBytes spans | 10 tests | `35413c49a0137768efb04ec74b928511ecc116d03e483ec31c0faa16d294e9f7` |

Coverage includes zero-width arrays, a full 2048-byte fixed area, all declared
integer widths at extremes, const-layout compile failure, zero-copy admission,
descending/outside/overflow boundaries, bounds, UTF-8, bool, exact final ranges,
source-copy failure, allocation failure, direct final allocation, borrowed nested
sources and scoped-lifetime compile failures. These are native evidence, not
proof of actual IC instructions or recovery.

## Stage A keeps the original envelope and retained state

The only product batch-encoding change replaces the old 57-byte Tripwire outer
header with compiled 17 bytes: F=9, V=3, boundaries at byte 9 and 13. They contain
segments length and segments-plus-row length; the data end is implicit. Total
size is bounded by 2,000,000 before u32 casts. ACK fixed bytes become 1, Turn 0,
and TurnReply 1, with caller response capacity changed accordingly.

Independently checked unchanged source regions against factory `a5417109`:

| Source/region | SHA-256 |
| --- | --- |
| Entire transport implementation | `4908bf5689acb67e37cb801de92891bb8b93d16888bffd53f19135d8bb8e16ba` |
| Entire retained transport V1 memory | `8e692d5ce40e841fcc947da98c126975063b9f4f4352b99499885497a07cf5a2` |
| Entire Wire DTO | `479256b83d41648936d2e078804feb739c478894374f3dcbc0960f7d8c0e2bd3` |
| Entire Takt Tripwire coordination declarations | `821b30ebcc3c375fd42d9ea5742cd2e0509c5fc854b8ccc0779d4beeaaeb87be` |
| Entire Rechain Tripwire block declarations | `8191cff386262d4853d09efa627f01a7c4eead129d6ce4d8e633ec86b4a0fbd9` |
| Row helpers/validator/parser/payload projection | `1cb475473bca808189e824bee5007d4ebde6f50369d092bd4178a37aec9078a0` |
| RetainedPacket allocation/admission copying | `e9488a6844afb1d3aa452ead7c1b32951633b67b250a6258b93d22a00edf6c99` |

ROW remains 114. Padded principal slots, origin operation descriptors and payload,
unused Response/Event origins, expiry slots, required reader, accepted-prefix
ordering, conservative admission accounting and source-to-retained copies are
the original implementation. Host tests explicitly retain padded principals
and arbitrary-width natural values and decode nested bytes with an exact child
source span. Stage B savings must not be credited to this stage.

## ACK fixture correction required

`ic.rs::malformed_and_wrong_method_replies_retire_delivery_without_an_ack`
still classified `[0]` and `encode_turn_reply(false)` as malformed at application
commit a3339f1d. A compact accepted ACK with zero prefixes is exactly `[0]`.
Without a transmitted schema identity, another record may have those same bytes.
Use truly malformed compact-ACK bytes in the Tripwire cases, keep the Wire
wrong-method check, and explicitly test accepted-empty ACK classification.
This is a test correction; restoring a framing prefix or rejecting a legitimate
empty ACK would violate the selected format. The app lane was notified.

The app lane has now applied the correction: accepted-empty classification
explicitly checks the `[0]` encoding, malformed Tripwire cases use empty bytes,
unknown kind 255 and invalid prefix widths, and the Wire wrong-method case
remains. No product behavior changed. The integrated native run separately
preserves an initial compile failure from an ambiguous empty-array assertion;
the assertion was corrected to `encode_turn().is_empty()` before rerunning.

Final integration `98534b45` contains those corrections and the exact SDK pin.
Independently summed the preserved app-native stdout and checked matching
source-before/source-after manifests for each command:

| App native gate | Passing checks | Stdout SHA-256 |
| --- | ---: | --- |
| Default Wire | 199 | `5a9884e5365e6c3a65d2e8882b44953bd2157fd6036fb5f4685d7ee7a1cee7b0` |
| Tripwire retry | 224 | `10e8536a42c7a700d607d9ff09eee4ccd3e49261eebc45ab9d124352a4e48f9d` |

The native verifier was separately built successfully. Its generated
`tripwire-header.json` SHA-256 is
`d9c0fee7fcac61b201aaeeffc77c11c3eceaffb7d11b0ae46bb26ec9facb5896`;
`tripwire-ingress.json` is
`4505bb8f8dfee09ae01bd21022af06d955aec896d93ef7c6432d6cd2dc0bc94a`.
This reviewer passed those actual native records through the maintained host
metadata verifier: compact fingerprints and complete field placements match.
RecordHeader's fixed area is 219 bytes, StartPacket's is 103 (including the
unchanged three padded principals), and AdmissionPacket's is 2, with its receipt
tail correctly following a scalar declared later. Maintained protocol fixture
code also uses the same compact metadata domain and exact child source slices.
No source or native-host metadata blocker remains. Actual installed artifact,
IC instruction/cycle/work/memory and recovery qualification remain pending.
