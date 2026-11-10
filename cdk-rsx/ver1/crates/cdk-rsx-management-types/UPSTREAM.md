# Source provenance

This package owns the unchanged Rust schemas of
`ic-management-canister-types` 0.11.0 under Apache-2.0.
[UPSTREAM.json](UPSTREAM.json) pins its publication and every Rust source hash.
Only package metadata and its direct Candid dependency change. Its original
Rust import name remains `ic_management_canister_types` inside the SDK.

The direct `cdk-rsx-candid` dependency gives SDK management methods and
standalone applications one Candid trait identity. There is no serialization
bridge, application patch, or fallback to a registry codec. Independent host
PocketIC tools may use upstream management types with their registry codec.
