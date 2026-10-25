# Multiple typed Rechain chains

Port of `rechain/examples/multi-chain` with one shared Rechain runtime and Reactor
scheduler. Source license is MIT. Object creation uses chain 0 and the unrelated
Audit record action uses chain 1. Each chain binds its own reducer and readonly
selectors once; block numbering, DCID allocation and canonical parent hashes are
independent.

`root/` contains only persistent attachments, constructors and startup wiring.
`objects/` and `audit/` own complete private memory contracts. Endpoints call
`commands().create(...)` or `commands().note(...)` and read selectors. The audit
reducer receives the timestamp in its action; it does not read clocks or other
owners' memory during validation. Empty audit messages are valid, matching the
source.

The source retention policies are preserved: objects archive above one million
records toward 500,000 with a 30-second delay; audit archives above 1,000 toward
100, with a five-second delay, and quiet audit history ages out after an hour.
The latter deadline is restored after KEEP. Archive canisters are provisioned and
maintained by the shared runtime. Public settings report the policies this port
enforces; RSX byte/record caps replace Motoko-specific heap/page-cache limits.

The archive executable is immutable deployment configuration, not persistent
business memory. Build the canonical archive first; the app's build script embeds
a deterministic gzip of that complete artifact. The IC accepts this install
format directly. Management `module_hash` identifies the supplied gzip bytes.

```sh
source ver1/tools/env.sh
cargo test --manifest-path rrt/Cargo.toml -p rrt-rechain-multichain-canister --lib
python3 ver1/tools/build-app.py \
  --manifest-path rrt/examples/rechain-archive/Cargo.toml \
  --out-dir rrt/artifacts/rechain-archive
RSX_RECHAIN_ARCHIVE_WASM="$PWD/rrt/artifacts/rechain-archive/rrt-rechain-archive-canister.wasm" \
  python3 ver1/tools/build-app.py \
  --manifest-path rrt/examples/rechain-multichain/Cargo.toml \
  --out-dir rrt/artifacts/rechain-multichain
```

Public object IDs use the complete DCID format and remain arbitrary Wire `Nat`; private
keys reserve 17 bytes for the full 131-bit maximum with this library's u64 block
addresses. Object and audit strings use owned native Bytess, with no arbitrary short-text
limit. Public DTOs are independent of frozen persisted records.

The native test covers separate typed chains, numbering, source settings tags,
empty audit messages, canonical payload decoding and reopen. The separate
[IC runner](../../tests/rechain-ic/README.md) checks real KEEP, quiet age archiving,
archive callback reads and preservation of both chains' canonical history.
