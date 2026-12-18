# SDK documentation

Start here for the whole SDK. Architecture and development guides live here;
package APIs, authoring guides and invariants live with their crates. The
[crate map](crates.md) links every SDK package, including the grouped crypto and
compression libraries.

| Task | Guide |
| --- | --- |
| Port an existing app to 0.1.5 | [Reducer changes and migration checklist](../cdk-rsx/crates/cdk-rsx/docs/migrating-0.1.5.md) |
| Set up and build an application with the pinned compiler | [Agent quickstart](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart), [SDK checkout builds](building.md) |
| Test an application locally with PocketIC | [Test through a generated Wire client](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally) |
| Install or upgrade an application on ICP | [Deploy with ICP CLI](../cdk-rsx/crates/cdk-rsx/docs/deployment.md) |
| Use an SDK release and install its skills | [Cargo CLI and package guides](../cdk-rsx/crates/cdk-rsx/docs/consumer.md) |
| Choose an engine and compose private memories | [Engine selection](engines.md), [Store authoring](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) |
| Write a thunk and combine private reducers | [Actions and private reducers](orchestration.md#actions-and-private-reducers), [nested Store and Ashroot example](../tests/canisters/nested-owner/README.md) |
| Call the same application service from Takt and an endpoint | [Workflow steps and action history](orchestration.md#dispatch-an-action-from-takt), [Takt handler](../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step) |
| Design a protocol and check the implementation | [TLA+ kit](../cdk-rsx/crates/cdk-rsx-cli/README.md#design-an-app-before-building), [compare a Rust reducer](../cdk-rsx/crates/cdk-rsx-cli/README.md#compare-a-reducer-with-its-model), [installed observations](../cdk-rsx/crates/cdk-rsx-cli/README.md#compare-an-installed-execution) |
| Understand the persistent module tree | [Store architecture](../cdk-rsx/crates/cdk-rsx-store/docs/architecture.md) |
| Decide when to preserve compatibility and plan a production release | [Application evolution](evolution.md) |
| Change memory and qualify an upgrade | [Store upgrades](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md), [build compatibility](compatibility.md) |
| Qualify an SDK version before publishing | [Populated SDK release KEEP chain](release-keep.md) |
| Choose or implement collections | [Collections](../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md), [Minima](../cdk-rsx/crates/cdk-rsx-collections-minima/docs/guide.md) |
| Store exact relationships | [Graph guide](../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md) |
| Maintain tables, indexes and foreign keys | [Ashroot](../cdk-rsx/crates/cdk-rsx-ashroot/README.md) |
| Compose delivery, history and workflows | [Orchestration](orchestration.md), [Takt authoring](../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md) |
| Define bounded public and peer messages | [IC Wire, the recommended default](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) |
| Evolve a Wire interface across releases | [Wire evolution](../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md) |
| Choose cryptographic or compression primitives | [Crypto](../cdk-rsx/crates/crypto/README.md), [compression](../cdk-rsx/crates/compression/README.md) |
| Understand memory and method entry | [Runtime memory](runtime-memory.md), [call path](initpath.md) |
| Select and run checks locally or in PRs | [Test harness](testing.md), [SDK qualification scopes](sdk-testing.md) |
| Read PR performance changes and reproduce the CI screen | [PR benchmarks](ci-benchmarks.md) |
| Profile and optimize canister execution | [Profiler setup and local workflow](../cdk-rsx/crates/cdk-rsx/docs/profiling.md), [interpreting profiles](profiling.md), [matched benchmarks](benchmarks.md) |
| Understand support and remaining limits | [Status](status.md) |
| Inspect formal contracts and proof scopes | [Verification](../verification/README.md) |
| Find original experiments and measured findings | [Research catalog](../research/README.md) |

## Documentation ownership

Keep one canonical guide for each topic. Crate-specific documentation belongs in
that crate's README or `docs/`, beside its implementation and tests, so it is
included in the package and useful during development. Shared guides link to
those package guides instead of copying their rules.

Dated investigations, reviews and performance findings belong under
`research/`; they retain the original source and artifact identities. Current
source and the guides above define today's API. `benches/` owns SDK benchmark
fixtures, `tests/` owns integration tests spanning crates, and crate-local tests
stay with their package. `playground/` is disposable experimental output.

After moving documentation, run `python3 tools/check-docs.py` and
`python3 tools/research-index.py --check` from the repository root.
