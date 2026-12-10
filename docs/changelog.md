# CDK RSX changelog

## 0.1.3 (unreleased)

This release keeps IC Wire at `0.34.0`. It includes runtime, tooling and codec
fixes. The separate IC Wire 0.37 upgrade is not part of this release.

### Changes you may notice

- **Rechain** rejects `get_blocks` requests with more than 1,000 ranges,
  including requests that fit within the Wire byte limit. This also applies
  to the archive and `wire_get_blocks` paths. If a reader sends more ranges,
  split its requests into batches of at most 1,000 and keep the usual reply
  size and pagination limits in place.
- **Takt** keeps the caller's trace budget when `Tracing` is omitted from a
  workflow. With `Tracing: true`, the budget is at least 128 events and larger
  caller budgets are kept. With `Tracing: false`, tracing stays off.
- **Service macros** support `#[cfg(...)]` on non-actor service fields.
  Use it directly on the field. The macro rejects conditional actor fields
  and `#[cfg_attr(..., cfg(...))]` on service fields.
- **Tripwire** correctly encodes nested lists and messages when using the
  staged builders.
- **CLI** fresh-install tests and upgrade rehearsals work with a long
  `TMPDIR` on Unix. PocketIC uses a short private path for its socket.
  For SDK-only KEEP, `build --upgrade-from` now checks the installed
  predecessor, and `--compatibility-registry` loads reviewed approvals for
  the exact build without changing the app's stored schema.
- **Runtime** tightens cleanup for failed async work and makes Reactor
  scheduling updates more robust when work is rejected or unwinds in native
  tests.

### Upgrading from 0.1.2

1. Keep the deployed Wasm, the original completed build directory and its
   manifest, the source and `Cargo.lock` used to build it, and the generated
   client your users run. Keep the build directory at its original path so
   the CLI can verify the receipt.
2. Update the CDK RSX dependencies you use together, including build
   dependencies, and use the matching `0.1.3` CLI and pinned compiler. Check
   Rechain range batching and regenerate workflow code and clients as part of
   the build. Keep the old client for testing.
3. Build the candidate in a separate artifact directory. Run
   `cdk-rsx upgrade preflight --baseline /path/to/old.manifest.json --candidate /path/to/new.manifest.json`.
   A passing preflight checks compiler policy. It does not show that the
   installed canister can reopen its state.
4. Rehearse a KEEP upgrade locally with representative populated state.
   Read the retained state with the old client, write and read new state, and
   verify that a rejected upgrade leaves the old code and data working. If
   KEEP rejects a changed retained contract or implementation, follow the
   [compatibility guide](compatibility.md) and [Store upgrade rules](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)
   before deploying. Do not reinstall over data you intend to keep.

See the [app evolution guide](evolution.md) for a complete rehearsal workflow.
A successful fresh install does not establish KEEP compatibility with an
existing deployment.

## 0.1.2

Initial public SDK release. See the [0.1.2 release notes](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.2).
