# Library Ledger

North and South branch clerks publish versioned title catalogs. An operator
can browse the current version, start a comparison, pause at a bounded turn,
resume by ID and read a completed page of branch-only titles. Completed
comparisons stay readable after later publications. The working app includes
two sample catalogs, an interactive terminal, a scripted demo, installed
acceptance checks and an operator README. It lives under ignored
`playground/xx14/`.

## Ownership and protocol

One local canister binds a Store root, one private catalog owner and one
Minima stable-memory provider. Nyxus retains the two branch principals,
operator, title metadata, versioned catalog IDs and reconciliation
descriptors. The owner captures its interpretation source and both Rateless
IBLT contracts. Active comparisons seal the input versions and block a
publication until completion or explicit discard.

The two SDK encoders take sorted IDs from those sealed snapshots. The host
uses two distinct authenticated branch callers to request and deliver
bounded generated Wire symbols. The canister binds each packet to the caller,
session, version, seed, sequence, cardinality and exact issued coded value.
It can replay the saved offer and acknowledge a duplicate delivery
idempotently. The operator drives the SDK decoder by ID. The decoder receives
symbol pairs and publishes titles only after `Complete`. The exact set
difference exists in the host test oracle. This exercise uses a single hub
and local branch principals. Minima's checksum model is probabilistic, and
the app's authenticity comes from caller checks and matching the saved offer.
[Minima guide](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/docs/guide.md) ·
[Rateless IBLT implementation and tests](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/rateless_iblt.rs)

## Verified user workflow

- Authenticated publication accepted valid sorted catalogs and rejected an
  unauthorized branch, stale version, duplicate IDs, invalid text,
  conflicting bibliographic metadata and a 193-item request. A versioned
  catalog page matched the submitted titles.
- A one-work-unit encoder turn left actual work pending. The emitted first
  offer replayed byte for byte. Unauthorized, unknown-session, wrong-version,
  wrong-index and modified-packet inputs were rejected. A duplicate delivery
  returned false. The request for partial results was refused.
- A local same-artifact KEEP occurred after North's first symbol had been
  delivered and before South delivered its symbol. Progress and exact saved
  offer bytes survived. The installed decoder resumed over 135 bounded
  turns and used 46 paired symbols. Its 26 exclusive titles across nine
  test pages matched the independent oracle for North's 24 and South's 30.
- A later branch publication invalidated a cursor for its former version
  and preserved the original comparison's readback. A fresh comparison
  accepted two empty catalogs and returned zero differences. Authorized
  discard removed the old comparison and released its retained owners.
- Malformed and cap-plus-one Wire input left the current catalog untouched.
  A maximum 192-title publication with full UTF-8 field widths used
  33,029 encoded bytes. The full 16-title final catalog page used 2,757
  response bytes.

The scripted demo and a separate terminal session both printed the exact
26 titles after resume. The terminal session also caught a request for
results before completion and continued. The workspace uses a disposable
local PocketIC instance. The installed KEEP check preserves the same
artifact and carries no cross-version support commitment.

## Skills and evidence

The first canonical build and first complete installed run succeeded. After
that pass, version-pinned catalog browse and full legal input/output shape
became part of the final app. The creation skill supplied root/service
ownership, the typed constructor and generated-client route. The evolution
skill supplied same-artifact local KEEP and the phase distinction. The SDK
source and native tests showed the actual `next` / `feed` / `advance`
cycle and ownership on drop. A short Rateless branch-demo recipe in the
Minima guide would make the application protocol easier to find.
[Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md) ·
[Root authoring probe](../../../../tests/canisters/root-authoring-probe/README.md)

The final run verified 1,628 input and output hashes on wasm64. Unified
source was `e8ded839b67ce285dc837eb28a861ed06224258a` with SDK tree
`4e57e20a9d4fb39c1e093f8a89cae4acbc97a184`. The compiler was
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`.
The PocketIC executable was 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Input or output | SHA-256 |
| --- | --- |
| SDK closure, 1,589 paths | `181e23cdc9bd4be0abb1aff532e57f29864485cf81ec5ab8491bf8a1fe97d303` |
| App closure, 19 paths | `33c60dee51baac47d07df4523e6c5f94460e29609446b2c177d9f52647eef82e` |
| Prepared artifact, 409,079 bytes | `6bb82a481b8706f787eb01235cbad5320341169518cc01762a72eab9bcc2bf33` |
| Wire schema | `e3947e891acdc7b48e2bfaa7a103a3cb042be732aa964a76243522a31a25b88b` |
| Generated TypeScript client | `56c89026792a3d97bd4d4717bd3b514db31cc86ebacb70de219f497c701c62cb` |
| Acceptance program | `4562ebae6c95187e7fd085d5acb6de8d6e12b88c845352d12000e362b28be370` |

The source closure digests cover `<sha256> <bytes> <relative path>\n`
records sorted by relative path within each input root. The runner uses
the pinned SDK snapshot and the lane's private compiler caches. To rebuild
and repeat from the repository root:

```sh
playground/xx14/run.sh test
playground/xx14/run.sh demo
playground/xx14/run.sh start
```
