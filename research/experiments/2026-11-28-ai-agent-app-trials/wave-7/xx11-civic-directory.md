# Civic services directory

Sol 6.2 Max used the packaged creation skill, typed-root examples, and Minima
engine and collection guides. The prototype lets an editor replace a draft,
build an immutable `FrozenSortedMap` snapshot, and publish it. Residents can
look up services and page through an inclusive code range within a district.
The standalone lock resolved 72 registry packages, including 26 SDK crates
whose archive checksums matched the stage. Source, custom JSON browse, and
generated-client demo stay in `playground/xx11-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

The installed demo and an independent fresh-instance replay matched all 99
listings to an exact ordered host oracle. Northbank returned 32, 32, and 4
rows. The 128-record, maximum-width draft used 88,068 request bytes, and a
full page used 22,072 reply bytes. Draft and build kept the active version
readable. A replacement invalidated old cursors even when the content
digest matched. The lane also exercised authorization, invalid ranges,
malformed input, empty publication, and a separate custom JSON browse.
The app remained a fresh-install prototype. KEEP and performance were
outside the scope.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `fe5f3e9e8e4087919f7f8c47bc030c36c8abdc5381d18f314c701399628da267` |
| Prepared and installed wasm64 | `53ef3288ff28e93b51ff833678baa8bf9c38be95ea5d3326870718093e5f2d46` |
| Generated TypeScript client | `c88356651b2ccaa9083e1673625623a504a410f5dcff2c80421d31f9fb4c21cd` |

## Authoring findings

- Retained `Option<Snapshot>` fields failed the tagged-native-enum check.
  Explicit byte-tagged slots fixed the app. Showing the same rule for
  an optional collection descriptor would complement the scalar example.
  [Marketplace reproduction](xx3-equipment-marketplace.md#authoring-findings)
- The constructor host smoke passed `[]` and hit `WireError: wire value`
  before installing. The Hylix Quickstart uses `constructor.encode([null])`
  for the one-slot unit constructor. The consumer guide can show this
  next to the non-unit constructor call.
- The first receipt recorded the containing harness commit for the ignored
  app. Running with a Git discovery ceiling produced a null app commit
  and the same prepared Wasm. The bundle still identified its own SDK
  commit and the builder retained each exact app source hash. The receipt
  could make the distinction between containing checkout and app commit
  explicit.
