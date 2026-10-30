# Combined callback qualification — 30 October 2026

Factory `9c58a3e8` / SDK `5f59c5b6` passes the unchanged 15-check callback suite.
Canister logs confirm four intentional traps at counts 1/1/2. Exact retries,
rollback, uncertainty, permit cleanup and pending/drained KEEP checks pass.

Prepared callback fixture:
`8d9cb73b6859629a23f9461bf5fe48a4dcf6d8e21f14cf2e9797f3d06a37e1ae`.
Its KEEP checks apply to this fixture. Public `StackEncoded<10>` ingress is
exercised by the separate Fourcans Heavy image `89c6f4fe…`; Heavy costs and
codegen retain their own artifact audits.

[Qualification](qualification.json), [runtime checks](actual-ic.json),
[trap logs](callback-trap-logs.json) and [169-test native evidence](../combined/native-summary.json)
retain the boundaries. All 1,055 source hashes stayed unchanged. The owned
server/state was cleaned up and the target lease returned.

The [initpath source check](initpath-source-check.md) proposes a documentation
clarification without changing frozen source or asserting allocation page wins.
It was applied to main SDK as documentation-only `ca57c29142bb71a427f379d04dbde19eabb5be72`;
the measured runtime pin remains `5f59c5b6`.
