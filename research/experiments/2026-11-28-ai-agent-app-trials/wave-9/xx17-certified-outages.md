# Utility outage status with a composed certified root

The operator publishes revisioned incidents for three utility zones. Residents
read the current status and replay a bounded public history. A private operator
note stays in the Nyxus outage owner and is available only through a guarded
Wire query. The Rechain record hook commits just the public DTO. A separate
HTTP v2 branch certifies the status page under the same published root.

## Installed rehearsal

The V1 prototype passed its generated client and HTTP checks before the local
production boundary was frozen. The V2 change adds an optional `active_count`
to the public Wire overview and displays it in the certified HTML. The
outage owner and Rechain record contracts remained at their V1 versions.
Both generated clients decoded the same populated overview reply before and
after KEEP. The V2 client saw no count on V1 and a present count on V2.

| Phase | Installed result |
| --- | --- |
| Populated V1 | 24 incidents and 32 public records. Verified all bodies, opening commitments, parent links, signed tip, and the certified page. Duplicate revision, outsider, resolved-state, text bounds, incident cap, and page bounds refused. |
| KEEP | Paused running dispatch with zero call and timer callbacks. V2 immediately rebuilt the application branch with 20 active incidents. All 32 records, their fingerprints, the Rechain tip and a maximum-width private note remained readable. The composed root changed with the HTML. |
| Fresh writes | V2 moved the original open outage to repair, then the V1 client resolved it. Both clients showed the same public rows. V2 reported 19 active incidents. Reactor republished the signed tip, which covered 34 records. |
| Capacity | The original client verified all 96 records. Record 97 returned `HistoryFull`. The private note and both certified projections stayed at the last accepted revision. |

The independent HTTP verifier checked the exact response and rejected a
changed body, changed method and stale certificate. The bundled JavaScript
Rechain verifier rejected a changed record body, changed tip and stale
certificate. The reconstructed roots agreed after each successful check.
The private marker was absent from the raw history replies and HTML. The
operator retrieved its exact note and the resident received a rejection.
The largest observed Wire request with both texts at their business caps was
2,377 bytes. The largest installed 16-record reply was 9,335 bytes. The
restored 24-incident HTML was 6,705 bytes. Both public Wire directions used
the ordinary 400 KiB profile.

## Package path and developer experience

Started from the packaged app creation, app evolution and Rechain evolution
skills, the `rechain-archive-reader` example, and the crate's composition guide.
Borrowed the example's owner binding and no-peer Reactor host pattern. The
composed root, record hook payload tuple, and generated client verifier worked
as documented. The V1 source snapshot and original manifest hash loaded from
the packaged frozen-app helper during V2 verification.
[Composition guide](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)

Three compile iterations had application causes. `module_memory!` expects
child slots. The memory attribute with explicit `sources` was the correct
leaf declaration. `attach` consumes `Detached<'s, _>` from a `&Scope<'s>`.
Returning its `ModuleRef` loses attachment authority. A Wasm-only error arm
tried to format `DispatchError<Problem>`, which needs `Problem: Debug`.
Matching the application and library variants separately fixed it.
[Memory authoring guide](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)

The offline release stage supplied the 26 SDK archives selected by the app.
Its vendor set needed the public HTTP certification packages for this feature.
The trial supplemented a private physical copy using locked `cargo vendor
--versioned-dirs` inputs. The app used stock Candid 0.10.38 and
`ic-http-certification` 3.2.0 only for the fixed gateway query. The documented
`cargo tree -i ic-certification@3.2.0` check showed one shared instance for
Rechain and the HTTP tree. The host used `@dfinity/response-verification`
3.2.0 alongside the bundle's `rechain-verification.mjs`.

The main authoring gap was locating runnable code behind the composition
guide's GitHub-only links. In a private release rehearsal the physical
bundle already had the Rechain JavaScript verifier and the no-peer Reactor
host. The guide could name these bundle-relative paths and show the short
`#[cdk_rsx::query(raw, max_arg_bytes = ...)]` Candid boundary. A future skill
can link directly to that guide when the app needs certified HTTP. No SDK
runtime failure was observed in the exercised case.

## Replay and identities

The runnable app and notes are under ignored `playground/xx17-wave9/`.
From that directory, `bash rebuild.sh` creates an isolated run, builds the
frozen baseline and current app with staged packages, and verifies both
proof surfaces on pinned public PocketIC. `rehearse.mjs keep` replays the
exact qualified pair as documented in the local README. It produces JSON
and writes the authenticated live status HTML alongside it. No production
deployment, archive transfer, performance comparison, or cross-SDK KEEP was
part of this exercise.

- Package staging source `fada422b6aa81a64c22602a999b6f83daf6fafa0`, tools
  export `54d3ff9285922b84f299f76e7eb477c5110c7598`, reporting checkout
  `5fe555ca5a0c83dd6a3705c6b6759f5eab28737c`.
- Public PocketIC 16.1.0 executable SHA-256
  `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
- Shared app lock SHA-256
  `bb247ed360763b07d3b7ff2c5bf7db4bc97d3ae4bb94b42e3b2ac3920c664a44`.
  Preflight matched both wasm64 compiler policies under identity
  `7a3118cab424d565a60cc654a4e10ee557028c3eec62ba5ad885b4bf9b4d119d`.
- V1 prepared Wasm `444b4171a80c412a24b0e1819484ef6ed806972431910ac0e737590816c30531`,
  manifest `ec8dc9541f009574a2c52798ffeb1914e014498ff940d825ecc5f08ee481f3d0`,
  generated client `0292b80be87441cbc08dc98d71963429a6eb101a0104c3ece387e0e8d6056657`,
  and source-record digest `0cfca9656e338bebf3b23125042b3a16ecf13d7511e3c598b36453da0407dd41`.
- V2 prepared Wasm `9822649ac87e0a997ea0cbcdf68832e4fddbb92ee1dea3ee7f4eed17bd9f0c49`,
  manifest `b6551c4a08569f798a95e53eb71e24534a07800a73443cdb3ad069caae9a8b5d`,
  generated client `2a25ea498b754af405415b1b6cad5b376eedaf8ee824974844047b8387dade97`,
  and source-record digest `4ea43de85e6be8fed0e72198d61a6ce58cdb9f0e5669a2120a758aedb364803f`.
- The loader checked 2,116 files and 26 packaged closures per image. The
  installed capacity replay JSON SHA-256 is
  `725062b0e6e628d39f3ee56c31460c089cf05f675961dffd94aaeefb46532220`.

The documented clean rebuild ran from `/tmp` with a fresh vendor copy, app,
Cargo home, target, host install, and PocketIC session. It reproduced the
same published tip and composed root at every phase, the exact verified
HTML, and both generated clients byte for byte. The relocated Wasm hashes
were `9b9890e9102a3fdac59053e97d79362558c2c864a7ef5ac437ccbfdc3cf0e593`
and `d81459a749283375036ea0dc35d94cdf1f261723b34ecce5eefb9f4693467db7`.
The clean KEEP result SHA-256 is
`d5c38f1df6a64145c4c02453e84f87adc5c083b9c1ebd5a7481cb3f8eb972c0e`.
