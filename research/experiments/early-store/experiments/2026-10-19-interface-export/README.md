# Native interface export: bounded feasibility probe

No production change was selected from this probe. The native interface exporter
needs Candid endpoint and constructor types, while the ordinary native library
build also compiles persistence implementations. We tested whether a small,
explicit descriptor mode could cheaply avoid that duplicated work.

The standalone SDK build fixture was extended with 32 distinct generic leaf
schemas, four groups and four unused concrete memory boundaries. Its generated
`root::candid()` remained authoritative; every trial linked a temporary driver
against the actual rmeta/rlib pair and exported the same byte-identical DID.
The probe uses the pinned compiler, four jobs, native **dev** profile and one
exclusive warm target. It does not measure Fourcans release builds or IC cost.

| Variant | Application interval | Observation |
| --- | ---: | --- |
| Ordinary warm rebuild | 32.55s | Full contract checks |
| Skip eager object-hash forcing during native export | 30.71s / 33.27s | No convincing improvement |
| Native-only inline hints, full checks | 25.95s | Fewer unused codec functions emitted |
| Same hints plus export eager skip | 25.58s | Eager skip adds little |
| Rlib-only plus those hints, full checks | 24.13s | Small additional difference |
| Rlib-only plus hints and eager skip | 24.54s | Again no benefit from the mode |

The initial cold build took 44.95s, including 12.17s through the last dependency
artifact and a 32.78s application interval. Later intervals begin after the last
dependency artifact; linking/running the temporary driver is outside them.
These are small exploratory samples, with no release-application speed claim.
In particular, the rlib-only trials were not isolated from the inline hints.

The eager-skip experiment preserved every contract definition and codec/revision
check, but omitted forcing unused object hashes during native descriptor export.
Wasm would still force them. Generated non-generic codec functions continued to
instantiate schemas, and descriptor statics remained. Source-level symbols
confirmed that native library work extends beyond that one eager constant.

The 19 inline hints applied only to native generated codec/conversion methods;
Wasm bodies and attributes were unchanged. They are not promoted from a dev
fixture result. The candidate patches were archived and removed from production
source. No dummy digest, runtime flag or unchecked persistence implementation
was added.

A separate, explicit provisional performance builder could remove the native
stage by reusing a qualified control's frozen DID. It must guard the reviewed
endpoint/DTO/serializer inputs, lockfile and resolved features, and record the
control artifact hash. Wasm export validation checks method names and modes;
it cannot establish Candid type equality by itself. Therefore such an artifact
is suitable only for a research screen. A selected candidate still needs the
full canonical native/Wasm build, byte-identical generated DID and behavioral
qualification. The subsequent [provisional-screen experiment](../provisional-interface/README.md)
implements that research entry without a product compiler mode.

`probe.tar.gz` contains the source fixture, scripts, candidate patch, Cargo logs,
all trial results and DID outputs; `receipt.json` hashes every member. The SDK
source revision includes the already adopted contract-prefix/schema reuse fix.
Its old cache ancestor is irrelevant to this compile-only comparison and is not
a proposed runtime dependency.
