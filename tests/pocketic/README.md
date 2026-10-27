# PocketIC host tools

Install the committed dependency lock from the Newstack factory root:

```sh
npm ci --ignore-scripts --prefix tests/pocketic
npm --prefix tests/pocketic test
```

This package pins `@dfinity/pic` 0.16.1 and `@icp-sdk/core` 6.1.0 without
application dependencies. It owns PocketIC sessions, single-submission ticks,
artifact receipt verification, management resource queries, instruction profiles
and exact native memory-trace archives. Resource queries require the controller
principal explicitly. Sessions remove only their own instance and temporary
state; an explicitly selected server and its viewer remain owned by the caller.
`RRT_PIC_SERVER_URL` selects an existing server; `RRT_PIC_STATE_DIR` overrides
the temporary-state directory. Otherwise factory sessions use
`tests/tmp/pocketic-state` and callers may supply `stateDirectory` explicitly.

SDK fixture runners live beside these helpers:

- `sdk-lifecycle.mjs`
- `root-authoring-lifecycle.mjs`
- `memory-limit-lifecycle.mjs`
- `hylix-lifecycle.mjs`
- `hylix-ownership.mjs`
- `candid-lifecycle.mjs`
- `transient-recovery.mjs`

Their `--source-root` selects the Newstack factory root, and `--output` must name
a fresh directory under factory `tests/tmp`. Supply `--pocket-ic` with
the qualified executable and the runner's declared fixture artifacts. The
canonical example entry point is `bash tests/tools/run-examples.sh`; see the
[testing guide](../../docs/testing.md) for fixture selection and limits.

Factory orchestration and benchmark runners import these helpers and
[wire-client.mjs](wire-client.mjs), the PocketIC transport adapter for generated
Wire interfaces. The adapter uses the product's shared codec; codec and generated
client tooling remain SDK-owned. Orchestration runners use the factory source
root and keep their results and temporary state under `rrt/tmp`.

Benchmark launchers use [binary.mjs](binary.mjs) to reuse a verified read-only
executable from `playground/private-frozen-binaries/sha256/<hash>/pocket-ic`
through a hardlink. A missing cache or different filesystem uses a checked copy.
Session receipts record the storage choice and installer hash; executable bytes,
IC settings and instruction measurements are unchanged. Never chmod a linked
session executable. After its server closes, unlinking that session name leaves
the frozen cache intact. Run `node --test tests/pocketic/binary.test.mjs` for the
placement and pin checks.
