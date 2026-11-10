# cdk-rsx-management-types

Fixed external-protocol types for calling [the IC management canister][1].
The Rust import name remains `ic_management_canister_types`.

The copied Rust schemas come from `ic-management-canister-types`. Their exact
source identity and the local Candid dependency choice are recorded in
[source provenance](UPSTREAM.md) and [UPSTREAM.json](UPSTREAM.json).
The package retains its [Apache-2.0 license](LICENSE).

[1]: https://docs.internetcomputer.org/references/management-canister/

Management calls use their required Candid protocol through
`cdk-rsx-management`; ordinary application interfaces use
[bounded Wire](../cdk-rsx-wire/docs/guide.md). The original upstream interface-equality
test and `ic.did` fixture are not included in this package.
