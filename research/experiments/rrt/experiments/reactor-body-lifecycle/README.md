# Reactor body policy lifecycle checks

These host-only checks use the existing typed Reactor probe and ordinary canonical artifacts. They add no canister endpoint, policy setting or compatibility reader.

The output directory must contain `v1/rrt-reactor-probe.{wasm,did,build.json,memory.json,inspect.json,SHA256SUMS}` and a matching-interface changed-binary `v2` directory. Build the existing `rrt/examples/reactor-probe` crate with no features and with `revision-two`, using the current pinned canonical builder. Give each canonical stage its own output directory; use the usual locked, offline, content-fingerprint source guards. The tool repository argument selects the qualified PIC/session dependencies at runtime.

```sh
node rrt/research/experiments/reactor-body-lifecycle/inline.mjs OUTPUT_DIR TOOL_REPOSITORY_ROOT
node rrt/research/experiments/reactor-body-lifecycle/reject-old-layout.mjs OUTPUT_DIR TOOL_REPOSITORY_ROOT OLD_CANONICAL_DIR
```

`inline.mjs` checks a 198-byte body, which crosses the former 32-byte inline threshold: a post-scope trap rolls back partial publication, the first outbox plus remaining publication survive publisher KEEP, both exact bodies survive recipient KEEP, and both mailboxes consume once. The 257-byte operation identity remains external and exercises its ordinary ownership path. Its transient held wake is deliberate lifecycle setup, not a performance path.

`reject-old-layout.mjs` reuses an archived ordinary 32-byte-policy Reactor probe. A held 198-byte body is present when KEEP into the current incompatible root is attempted. Schema rejection preserves the original module hash, logical memory size and public snapshot; a subsequent 304-byte queue operation succeeds under the old binary. The Reactor-only root contains no `ValueSlot`, so this body/map rejection is separate from the compact-value ABI rejection. These assertions do not compare every raw memory byte.

The final 623 qualification ran the frozen, path-specific originals recorded in `qualification/final-compact-body-2026-10-19`. These reusable copies change only path arguments and their own recorded filename/hash; their call sequences and assertions are identical. Both pass `node --check`. The historical controls stay archived test evidence; no legacy implementation is installed in the current runtime.
