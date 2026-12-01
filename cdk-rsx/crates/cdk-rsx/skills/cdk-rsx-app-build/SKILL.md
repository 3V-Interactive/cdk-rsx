---
name: cdk-rsx-app-build
description: Build a CDK RSX canister with the pinned compiler and canonical builder. Use to prepare installable Wasm, regenerate Wire clients, or diagnose an artifact build.
---

# Build a CDK RSX application

Read **Build Quickstart** in `docs/consumer.md` from the resolved `cdk-rsx`
package. Find that package's `manifest_path` through
`cargo metadata --locked --format-version 1`. Its guide is also under
`crates/cdk-rsx/` in the matching SDK tools bundle. In the SDK checkout,
follow the root `docs/building.md` for checkout builds.

1. Select the app manifest, package, features, and target. Match the tools
   bundle to the resolved SDK version. Set up its pinned compiler and fetch
   both the application and SDK locks into the builder's Cargo home. Keep
   wasm64 as the default. Select wasm32 only for an app that uses that target.
2. Run `tools/build-app.py` with `--offline --locked` in the pinned
   environment. Use a fresh output directory for each artifact you need to
   retain. Keep growing logs and build caches outside the app source
   snapshot. For a snapshot error, inspect the first changed input named by
   the builder. Use `--generated-dir` for generated trees inside the app.
3. Check that the build succeeded. Use the prepared `<app>.wasm` with its
   manifest and checksums for installation. Keep the generated Wire bindings,
   runtime and codec from that build together.

For a supported KEEP candidate, follow **Build a supported KEEP candidate**
in the consumer guide. Check the prepared baseline and candidate before
rehearsing. Match the target and preserve the original baseline receipts.
