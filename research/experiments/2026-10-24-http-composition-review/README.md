# HTTP certification and standalone Wire payload review

Reviewed `14b3e1d8` and `1dd9c4f8` against main `186e2856`. Independent
source reviews covered certificate composition, the actual isolated Showtime
consumer and native schema export. The supplied check-log hashes matched;
the original worktree remained unchanged. No Showtime deployment or upgrade
was performed.

## Findings

The IC has one certified-data commitment. The RRT publisher now commits to a
fork of the application's complete labeled subtree and Rechain's subtree.
Each witness reveals its own branch and prunes the other; both reconstruct the
same root. The upstream HTTP certification library already supplies the
`http_expr` label, which sorts before `rechain`. Application publication retains
deferred chain tips; it does not promise that an HTTP snapshot and a published
tip represent the same application revision. Registration is transient and must
follow Rechain startup during initialization and restore.

No certificate-composition defect was found. Lightweight independent verifier
probes reconstructed both roots and looked up HTTP and chain paths. RRT alone
has this composition API; RRts and HRRT remain chain-only. See the
[composition contract](../../../docs/rrt.md#composed-certification).

Standalone payload exports correctly avoid synthetic methods and remain
host-only. Review found one defect: alias `as` passed the shared identifier
validator, producing `export type as = number;`, which TypeScript 6.0.3 rejects.
A sweep of TypeScript keyword tokens found no other accepted token requiring
rejection. The fix rejects `as` during descriptor generation and adds an actual
`PayloadType` registration regression test. Valid contextual identifiers remain
allowed. This changes the build-time source-policy fingerprint, not the Wire
encoding. RRT's memory contract includes that fingerprint: unchanged record
bytes alone do not establish admission of an upgrade from an installed build.
No source-policy exception or compatibility adapter was added. See
[payload authoring](../../../docs/wire.md#payloads-outside-typed-methods).

## Evidence and limits

Independent validation of the supplied tip passed focused certificate and
payload tests, SDK/Rechain doctests and an external derive/roundtrip consumer.
The supplied wasm32 result is compile-only. JavaScript codec checks and the
TypeScript keyword probe also passed, apart from the reproduced invalid alias.
Post-fix validation and local receipts are recorded under
`playground/http-composition-review-20261024/`; its targets and raw logs are
deliberately gitignored.

The fixed source passes all 15 SDK library tests, five certificate-composition
tests, 13 SDK/Rechain doctests and two valid external-consumer tests. The same
external `as` registration that exported successfully before the fix now fails
descriptor generation with `Wire interface:`. Documentation, formatting and
index checks pass.

These checks do not establish installed-artifact HTTP gateway/BLS verification,
KEEP upgrade behavior, instruction cost, throughput or snapshot freshness.
Those remain consuming-application qualification, not guarantees of root
composition or native schema generation.
