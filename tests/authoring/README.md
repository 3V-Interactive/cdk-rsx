# Test source navigation

[fixtures/wire-app](fixtures/wire-app/) remains an independent Cargo workspace
consuming typed bounded Wire endpoints. Its [native test](fixtures/wire-app/src/lib.rs)
checks roundtrip decoding and rejection of trailing bytes. It is separate from
the SDK workspace and does not exercise root upgrades.

Maintained native tests live with their owners, including
[Store](https://github.com/Neutrinomic/cdk-rsx/tree/ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209/ver1/crates/cdk-rsx-store/tests),
[Collections](https://github.com/Neutrinomic/cdk-rsx/tree/ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209/ver1/crates/cdk-rsx-collections/tests) and
[memory ABI](https://github.com/Neutrinomic/cdk-rsx/tree/ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209/ver1/crates/cdk-rsx-memory-abi/tests). Current public-application
fixtures live under [canisters](../canisters/); composed runtime and upgrade
fixtures live under [rrt/tests](../../rrt/tests/) in this factory.

Earlier application, IC, standalone and recursive-folder runner sources are
retired. Their application reports,
IC memory reports and
[original guides](../../research/archive/docs/ver1/tests/) are archived evidence
for the artifacts they record.

Use [factory testing](../../docs/testing.md) for maintained commands, environment
requirements and actual IC fixture selection.

The former standalone-app and recursive-folders directories contained only stale
READMEs. Their [original guides and source identities](../../research/archive/docs/2026-10-25-obsolete-authoring-fixtures/README.md)
are archived; they are not current fixtures.
