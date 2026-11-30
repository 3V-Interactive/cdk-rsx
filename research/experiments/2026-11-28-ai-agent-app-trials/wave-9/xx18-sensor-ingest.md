# xx18 Field sensor ingest

A weather station uploads an ordered batch of readings whenever its link is
available. The station can retry the same sequence, and a public operations
view shows what sequence is first missing. The controller admits stations.
The owning station and controller can retrieve the original readings.

## Scope

The prototype uses bounded IC Wire 0.34.0 and a 64 KiB business limit. It
validates plain four-byte samples and tries LZ4 before an immutable Hylix
`Blob` is stored. The Hylix map owns the archival payloads. A separate Nyxus
map and set manage registered principals, cumulative byte counts and received
sequences beyond a gap. One Store root holds both private owners and
reopens a single stable provider. V2 changes only the public status projection.

The first files read were the packaged creation and evolution skills, the
consumer guide and `examples/hylix-quickstart/src/root/mod.rs`. The Collections
guide's blob recipe and included source supplied the map and blob API. The
published wrapper's lock resolves checked upstream `lz4_flex` 0.14.0, so the
measured byte sizes describe that package and these fixtures.
[Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md) ·
[Collections guide](../../../../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md#resume-a-bounded-blob-upload) ·
[LZ4 README](../../../../cdk-rsx/crates/compression/lz4/README.md)

## Installed checks

- The first canonical build took 70.7 seconds on a cold private target.
  The generated client seeded 32 batches across two stations in changing
  arrival order and matched each complete archived batch against an exact
  independently generated host fixture. Both stations had their earliest
  gap at sequence 5 when V1 was frozen.
- An exact retry returned the original codec and stored size. A conflicting
  retry, a cross-station writer, an outsider reader, an invalid sequence,
  unaligned or out-of-range samples, and an oversized batch were refused.
  The original generated client also rejected a frame over 400 KiB before
  submitting it. The largest accepted request and reply were respectively
  65,542 and 65,548 bytes.
- A smooth 65,536-byte batch occupied 593 payload bytes as LZ4. A noisy
  65,536-byte batch of valid samples used the raw fallback. The readback
  included both shapes. The byte counts exclude Hylix provider metadata
  and do not measure throughput.
- A live local V1 was populated and paused before any V2 changes. With both
  callback counts zero, a first candidate added the archive size without
  changing the saved contracts. The final candidate added decoded size too
  and passed its own rehearsal with the frozen original client. The stable
  image matched byte-for-byte across KEEP at 327,680 bytes. Both clients
  independently read all 32 retained rows and wrote new batches that
  closed the saved gaps. The final original-client read checked 35 batches.
- The original client read the unchanged status core from the final
  candidate's 16-byte reply. The new client read both optional byte totals
  from the same reply and decoded the old 6-byte reply with both absent.
  Final totals were 160,108 plain and 67,897 archived bytes for station 1,
  and 189,312 plain and 68,377 archived bytes for station 2.
- The native packing fixture checks the expected decoded length, checked
  decoder errors and raw fallback length. Installed tests gave the canister
  plain inputs. Native tests supplied invalid retained block data directly.

The rehearsal covers same-SDK KEEP with a retained Hylix archive and Nyxus
gap records, plus Wire reply evolution. Capacity at the app's 256-sequence
station bound, codec migration, physical callback retention and throughput
remain unmeasured.

## Developer experience

The first Rust/Wasm build passed without an SDK edit. Native-only unused
import warnings came from building the metadata image for endpoint macros.
The first host ran into two test assumptions about manifest fields. The
canonical `wire_source` is a descriptor provenance label and the application
source closure does not list individual upstream Wire files. The verified
Cargo.lock supplies dependency versions, and
`canonicalBuild.compatibility.sdk_packages` supplies the SDK archive
evidence. Record both independently. Running the native suggested
`cargo fix` based on endpoint-only imports would change code that Wasm uses.

The freeze loader, public PocketIC idle lifetime setting, and controller
switch worked from the bundle. Shell launchers should invoke the extracted
compiler setup via `bash` as the packaged guide shows. The bundle's setup
file is readable and did not have the executable bit. No SDK defect was
reproduced. One compact guide example could combine `ByteBuf`, a smaller
business bound and checked stored LZ4 lengths. The owning guides already
provide the pieces.

## Replay and identities

App source remains under ignored `playground/xx18-wave9/app`, with the
baseline in `frozen/v1`. Run `RSX_STAGE=/tmp/rsx-wave9.9NcozV ./rehearse.sh`
from that app's parent. It uses private targets, verifies V1 before switching
source at the same build path, and writes a new replay result and test log.

Tools source was `54d3ff9285922b84f299f76e7eb477c5110c7598`. The matching
packages were staged at `fada422b6aa81a64c22602a999b6f83daf6fafa0`.
The selected 24 archives were verified on each build. The shared Cargo.lock
SHA-256 was `60ce0141ddf8b90f1b24e479759621bf45633b86c65701c88efcbd48ffd56817`.
The PocketIC pin was
`b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
Both manifests had 1,943 input rows and 1,963 files verified by the loader.

| Image | Prepared Wasm SHA-256 | Manifest SHA-256 |
| --- | --- | --- |
| Frozen V1 | `83bc4723d556923e425653f505298695a1e2734031c323fd17c3d42e44b0033c` | `bd89ddedbbaa3367c7a6eea984a77503e25dffe71cfc568d3bd1c83fd720baca` |
| Final V2 | `822d74e82923b70ab94753f952383b814ac6f24c7e21559b308faa732c44d5a9` | `2fe3733489ada876836c9ba9b811bbe60e8c6ebbfc65dcba0ee73ea8ec8ea2f3` |

The 15 app-file identities, hashed as sorted relative path and file SHA-256
rows, were `d05dfbe2474e239712a9ecc1fb0cf4c96d6ca6e31df37705c2ac3a9fb8f5fa29`
for V1 and `7359e2c423ee85e253144e72b321979adcb4d1ebb07a9074c34f5eb4679b4ca6`
for final V2. The final installed report is
`playground/xx18-wave9/run/installed-3/final.json`, SHA-256
`fb42c087ea66847241999bfeadce5084d435372ba8772491469cbdfc15f04cf1`.

The clean README replay, `replay.duiuAU/installed/result.json` under the
ignored lane directory, reproduced both builds, all installed checks, and
the native packing test. Its report SHA-256 was
`6cb6bb358b350338aca3733c2beb5afbd96609b17591c7a7bb2dc030d730d9a1`.
Both generated clients matched the first run byte-for-byte. The different
absolute build paths changed the compiler policy and prepared Wasm identities
between runs. Preflight matched V1 and V2 within each run.
