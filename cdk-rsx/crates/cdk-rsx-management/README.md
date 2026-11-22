# Management canister calls

Typed async wrappers for fixed IC management protocols: canister lifecycle,
HTTP outcalls, randomness, threshold signatures and snapshots. The wrappers
encode the management canister's required Candid protocol, calculate attached
cycles where needed, and return `CallResult<T>`.

Request and response schemas come from
[`cdk-rsx-management-types`](../cdk-rsx-management-types/README.md). Ordinary
application and peer endpoints use [Wire](../cdk-rsx-wire/README.md).
See [the API source](src/lib.rs) for each call's wait policy, arguments and
cost rules, and [source provenance](../cdk-rsx/UPSTREAM.md) for the fork's origin.

For an HTTP outcall transform, pass a declared ordinary query to
`with_transform` using `transform_context_from_query`. Use a bounded raw
endpoint to decode Candid `TransformArgs` and encode `HttpRequestResult`.
Include Candid overhead in the configured response limit. Use the supplied
context for request-specific data, and derive the result deterministically
from the response and context. The IC runs the transform after the outcall
and can select a newer certified state than the initiating call saw.
