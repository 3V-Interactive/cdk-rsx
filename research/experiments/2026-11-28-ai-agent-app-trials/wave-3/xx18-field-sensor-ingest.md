# Field sensor station console

The local prototype gives an operator a station enrollment command and a
station console for uploading JSON batches, inspecting paged readings, and
finding missing sequences. The seeded demo enrolls a station, uploads two
separated batches, retries one, then backfills the gap. The shell takes
explicit station IDs, first sequences, and local JSON paths.

One private Nyxus owner retains station principals, exact batch extents, and
readings. The console uses synthetic principals in a disposable PocketIC
session. The operator enrolls stations and can inspect them. Upload authority
belongs to the enrolled station principal. An exact batch replay is accepted
as a duplicate. Changed or overlapping batches are refused. Pagination uses
an exclusive sequence cursor over current retained data. Missing ranges end
at the highest sequence seen.

Generated IC Wire covers the default upload, enrollment and queries. The
opt-in Tripwire transport uses a shared Rust declaration in the native
builder and Wasm endpoint. Both load the same packed records into the same
owner method. Each record combines an unsigned 64-bit timestamp in
milliseconds with signed 32-bit milli-Celsius. In the Tripwire path, the
owner checks the authenticated principal and sequence before the deferred
closure opens the reading field. The closure copies the field once. The
experimental endpoint encodes the same Wire receipt contract used by the
default method, and the client decodes it with the generated response codec.
[Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md) ·
[Tripwire guide](../../../../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md)

## Installed acceptance

The comparison installed two fresh copies of one opt-in Wasm in the same local
replica. Each upload arm used its own canister state and the same controller,
station principal, logical inputs and oracle. All six groups passed.

- Operator enrollment, denied enrollment, unauthorized queries, empty initial
  state, and station-bound upload checks agreed. The fixture backfilled
  sequences 3–4 and left 6–99 as the exact remaining gap.
- The first station retained 261 exact readings and returned them over nine
  pages. The oracle used an independent JavaScript map keyed by sequence.
  It checked every timestamp, signed value, cursor, and the missing count
  of 94. Duplicate upload left the data unchanged. Changed, overlapping,
  invalid sample and over-limit sequence requests were refused.
- Each leg rejected truncated frames and frames above the total request
  allowance. A valid Tripwire header with a final field one byte above its
  3,072-byte field cap produced `InvalidBatch` for the owner and
  `Unauthorized` for an outsider. This compares the same exact packet under
  two principals. A malformed Wire envelope can trap during eager decode,
  while Tripwire can reject on authority once its fixed header admits.
- A separate station used the maximum station ID, 256 readings ending at
  sequence 1,000,000, and maximum-width timestamps. The requests were
  3,083 bytes for Wire and 3,080 bytes for Tripwire. Both accepted and
  returned byte-identical receipts. The full 32-row reply with maximum-width
  timestamps also passed.

This comparison reports encoded frame sizes and behavior. Whole-call
instructions, latency and memory were outside the measured scope.

## Authoring findings

Quickstart provided the one-root lifecycle and the separate write and read
views. The first native check caught E0425 after the copied root called
`stations::memory::new`. The station owner keeps the constructor with
`memory/v1.rs`, so root installation now calls `memory::current::new` while
the root declaration pins the exact V1 child. The evolution skill established
fresh local installs for this prototype.

The first installed comparison used concurrent updates against one PocketIC
replica. The strict ticker refused competing ticks with HTTP 409. Serializing
the matched updates preserved one submission per mutation. The installed
diagnostic also identified a 512-node reading-page allowance as too small,
even when the 1,024-byte reply cap fit. An explicit raw Tripwire reply hit
a 64-node allowance. The final app keeps the encoded caps and gives receipts
and pages separate traversal budgets. The maximum-width fixture exercises both.
[Quickstart](../../../../tests/canisters/quickstart/README.md) ·
[Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values) ·
[PocketIC host guide](../../../../tests/pocketic/README.md)

## Reproduction and provenance

The source, sample readings, operator shell and separate acceptance runner
live under ignored `playground/xx18/`. Start from the harness root with the
wave's frozen SDK, pinned toolchain and qualified executable.

```sh
./playground/xx18/run.sh prepare
./playground/xx18/run.sh demo
./playground/xx18/run.sh shell
./playground/xx18/run.sh demo tripwire
./playground/xx18/run.sh test
```

The default path builds without the optional transport. The separate test
build enables it, compiles the native Rust packet builder, and records the
installed comparison in fresh private output.

| Input | Identity |
| --- | --- |
| Unified source commit | `e8ded839b67ce285dc837eb28a861ed06224258a` |
| Frozen SDK tree | `4e57e20a9d4fb39c1e093f8a89cae4acbc97a184` |
| SDK source closure, 1,589 files | `181e23cdc9bd4be0abb1aff532e57f29864485cf81ec5ab8491bf8a1fe97d303` |
| App source closure, 19 files | `cd93373b32250d175d321f7058037b670c532845c54555c165b124bfdce932eb` |
| Prepared default wasm64 SHA-256 | `bc26d490fc2fc098036c5044000fa2a67490366f2a435a32c26e898215bda327` |
| Prepared opt-in wasm64 SHA-256 | `9b2de47f99e2409f2cc56c9ec41c7e9637d3b4e2af14c165830c3fe76c4003f3` |
| Rust Tripwire builder SHA-256 | `4abbd9b621bb71b90594ddf5db709aab6c77c8757776b0daff16c1d57ca5dec9` |
| Wire descriptor SHA-256 | `d3509d5e0c4bd6607fbf8cc7f1b5f0aceece9b452b29bbc23df4c42b76d108ff` |
| Generated client SHA-256 | `cce746a07a2e7557e6870d320ee140d18b23569dd5cd64bc2a11b458dbd00329` |
| Pinned PocketIC 16.1.0 SHA-256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Closure hashes use sorted `<sha256> <bytes> <relative path>\n` records.
The host verified 1,628 input and output hashes for the comparison.
The generated Wire descriptor and client were byte-identical between the
default and opt-in artifacts. The compiler was rustc 1.101.0-nightly at
`7df81381d027710708209f36b98d11b1c88f8d2e`.
