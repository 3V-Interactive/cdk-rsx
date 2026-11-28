# Wave 3 SDK and authoring follow-up

The six prototype apps passed their installed acceptance runs. This follow-up
takes the repeated authoring problems out of the ignored app folders and
adds a maintained check for the Reader restart case.
[Wave 3 results](overview.md)

## What changed

- The dashboard and sensor agents found the Store view split and owner
  constructor path by reading existing examples after native compile errors.
  The creation skill now links to the generic `Access` and concrete `Scope`
  conventions, and points active constructors to `memory::current` while the
  root pins exact retained owner versions.
  [Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md)
- The archive agent's partial copy of a low-level Rechain root compiled but
  left out the admission export required by the Wasm preparer. The
  missing-export diagnostic now points to the typed root. The authoring route
  pairs Quickstart's lifecycle with Basic Rechain's scheduler wiring.
  [Orchestration guide](../../../../docs/orchestration.md)
- The sensor prototype found a valid full reply that exhausted the Wire node
  allowance within its byte budget. Its accepted full-page check stays in the
  app lane. The creation skill gives agents a route to check real maximum
  shapes and the endpoint guard signature. The host guide records when to await
  shared-instance calls serially and when to use `tick()`.
  [Sensor results](xx18-field-sensor-ingest.md) ·
  [Endpoint guards](../../../../cdk-rsx/crates/cdk-rsx/README.md#endpoint-guards) ·
  [PocketIC host guide](../../../../tests/pocketic/README.md)
- The courier app exposed three independently observable delivery stages. The
  maintained Reactor recipe traces a typed request through a logical ACK, a
  later business receipt and mailbox drain. It links the installed probe for
  physical completion and exact retry.
  [Standalone Reactor request](../../../../cdk-rsx/crates/cdk-rsx-reactor/README.md#send-a-standalone-request)
- The outage app rebuilt and registered its transient HTTP tree from durable
  public state after KEEP. The recipe traces both proofs to the common signed
  root and links the native composition checks and the installed HTTP v2 run.
  [Composed HTTP certification](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)

## Maintained archive replay

The fixture derives from the purchasing archive app. One typed image installs
three canisters with separate identities and owner declarations. The source
moves records through its Coordinator to a source-bound archive. The indexer
uses bounded peer calls and commits its rows and acknowledged Reader prefix in
one Store frame. Its runner checks the peer queried for each replay range.
[Purchasing archive results](xx16-purchasing-archive.md) ·
[Maintained fixture and command](../../../../tests/canisters/rechain-archive-reader-probe/README.md)

The registered `integration:rechain-archive-reader` task passed from frozen
source. A second session replayed the prepared image with the checkout's
runner. Both checked the actual `[0,3)` redirect, then accepted one record
and restarted the populated indexer with drained KEEP. Changing the next
archive payload returned `InvalidRecord` at block 1. The next index, prefix
hash, projected rows, and zero active permits matched the pre-restart values.
After clearing the fault, an archive-only poll reached block 3, a source-only
poll reached block 5, and a repeat accepted zero. The projection was exactly
`[11, 47, 139, 1009, 909]`.

The installed task used unified source `ba77c5165d25e587620805087d0677f9162ef055`
with the fixture overlay and the SDK tree
`4e57e20a9d4fb39c1e093f8a89cae4acbc97a184`. The pinned compiler was
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`.
Both sessions used the qualified PocketIC 16.1.0 executable.

| Input | SHA-256 |
| --- | --- |
| SDK source closure, 1,589 files | `8adb337622f3a1d16d8cd59d19c0590bcf5e1190dbb748d6723f5135815d00f8` |
| Test source closure, 259 files | `e81256a1ea48c7501c8bf3f049515c9e29935a4b94c60c5b812ac789e983fbee` |
| Prepared wasm64, 857,744 bytes | `692c7dbbc9e330b52b2f4d32df29dda9f202ba75a62705ac7666714e132f92b3` |
| IC Wire 0.34.0 descriptor | `6657f8f9265aa9546a4eebf9b724b85a429e278f695d990c5544919584390ea9` |
| Generated TypeScript client | `57c2bc34f546cb411c3a82efe54afc418e2f4434f5c7872f2b69d3ab31862a0f` |
| Installed runner | `5d07490a9003938c1297e0b72bc65ba2cde08ec908a90099e6afddf0ac841521` |
| PocketIC executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

The source closure digests use `sha256 bytes path` records separated by
newlines, sorted by repository-relative path. Each installed replay checked
all 1,868 source and artifact file hashes in the original build receipt.

## Other verification

- The pinned Wasm builder suite passed 42 tests. Its profile test covers the
  new admission hint and the existing missing-hook and mistyped-hook cases.
- Reactor passed 56 unit tests and five doctests. The installed callback
  probe passed all 15 checks, including permit return, retrying the exact
  bytes after a malformed ACK without duplicate dispatch, refusal of KEEP
  with work outstanding, and drained restore. The canonical wasm64 artifact
  SHA-256 was `3c5914d4ab33e9ce43d0fd5e4da5460c9079d9c67ee8c1b2d5a31c98055690f1`.
  Its receipt checked 1,886 file hashes against the build rooted at
  `ba77c5165d25e587620805087d0677f9162ef055` with the working changes.
  The recorded 1,866-file source snapshot SHA-256 was
  `b4169085a0a307ab825bae260ec7e3bf947216e43f291c0e9414f829ec42e49b`.
  [Callback fixture](../../../../tests/canisters/rrt-callback-probe/README.md)
- Rechain passed all 60 library tests, including five native composition
  tests and its V3 commitment test. Both HTTP fragments compiled in a
  standalone Rust package with the same
  vendored `ic-certification` 3.2.0 resolved by both libraries. The full HTTP
  v2 verification and populated KEEP evidence comes from the original xx17
  run. [Installed outage experiment](xx17-outage-status.md)
- The shared host session and strict tick tests passed all eight cases.
