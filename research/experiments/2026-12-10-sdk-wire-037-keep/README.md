# Populated KEEP across the SDK hardening and Wire migration

The `0.1.2` Quickstart counter simulated a production app with a non-unit
constructor and retained Nyxus state. The baseline was the original release-day
build from the published package closure associated with
[`v0.1.2`](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.2)
(`aca898b801c8a748472906a6287e2e3f7e28da7b`). The original artifacts and
receipts were opened at their recorded paths. No baseline artifact or receipt
was regenerated or relabeled. Its manifest SHA-256 was
`5b885329e5164e918afdc17050f1fce783f0bae93773a65a455f6972bb7072de`,
prepared Wasm SHA-256 was
`7c0e3e2d6e1cb3e077d568dbaeb9e1ad60de580a204be6d48fe9ab3ef85c3336`,
and generated runtime SHA-256 was
`60703747b21bc98bae3fc975f084e697852b10171083fc04f57822fb00a21be3`.
The frozen lock matters because the published package pins the now-yanked
`serde = 1.0.229`.

## Method

- Copied only the app source and selected its target SDK dependency versions.
  The release harness `tests/tools/rehearse-packaged-sdk.py --stage-consumers`
  produced private checksum-verified crate archives from each exact clean SDK
  revision. The CLI built each app with `--offline --locked
  --compatibility-package-archives`, with separate sources, compiler and output
  directories and the pinned `nightly-2026-10-15` compiler.
- Used Node `24.22.3` and PocketIC `16.1.0`, executable SHA-256
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
  Each run started its own local instance. The old client initialized the
  counter to 7, made 16 completed increments and verified 143 before KEEP.
- Tested the raw candidate on a fresh install and with a populated rejected
  KEEP. The rollback check compared running module and entire stable memory
  and made a fresh write via the original client after confirming the old
  retained counter was still 143.
- Used `qualify-compat.py plan` and the CLI's `--compatibility-candidate`
  quarantine build to test exact proposed aliases. Verified the rebuilt image
  with `candidate_matches_plan` and the generated-artifact loader before invoking
  local KEEP and checking both clients. No alias registry was changed.

## Observed results

**Hardening.** Source `7424dae2dd82bf09d70579250b90e91164cb8dac`, IC Wire `0.34.0`.
The staged source-closure receipt SHA-256 was `bb207041c12b73a50909a5b6d3e7dfe193554032d44c74d875f9971dedd5abb2`
and contained 21 SDK crate checksums. The plan tested 4 proposed aliases.

| Image | Manifest SHA-256 | Prepared Wasm SHA-256 |
| --- | --- | --- |
| Raw | `a10dd48d2d30a01570169f561fe6ed5283d62820fb79423ad3e21cc2275fd6e9` | `a83c4ab5ed701308b58dffc7a41aa6e49e994e480e1e621988808116e761b4ea` |
| Provisional | `c63a4f117297f9778759512aeb0ae4b310e45df6e0f942928a2bce88aa38a3b3` | `a0f123d4340e2fefa056b43806162c065323239ba4ca45b289daa14ccfb50007` |

**Migration.** Source `8229b8c6cc218913c4c3638d6735a8082c5d429c`, IC Wire `0.37.1`.
The staged source-closure receipt SHA-256 was `c2072544ca086efc0fdd03e8fefcc9307d9b1e4af701ac2180a98ba3fc3174c3`
and contained 21 SDK crate checksums. The plan tested 12 proposed aliases.

| Image | Manifest SHA-256 | Prepared Wasm SHA-256 |
| --- | --- | --- |
| Raw | `075d0abba894964bececfc59fbce0b15bee73a766580b44eefad2b3461bbc9aa` | `26bbde4e5c4e1e18e50cae644aaf28df5ad0eb66e63e4c9d3e7f5b356d77b358` |
| Provisional | `7a4723f52747a660680cb2c66efabef0eb0f0f6e161084d097562db336bd66bf` | `0fabcc08f60c8e153e5200abf07177904d14b840fede35f3ac8a1375eaebcb79` |

Both raw images fresh-installed and rejected populated KEEP with
`root catalog rejected`. In both rejections the old module and stable bytes
were unchanged, and the original client read 143 and advanced it to 145.
Both provisional images admitted forward KEEP with 143 retained. The original
and new generated clients each wrote and read the resulting 148. Reverse KEEP
restored the original module with 148 retained, and its client wrote 149.
The old and new artifacts each encoded constructor input 7 as `0700`.

These are single-app, provisional lifecycle observations for the recorded
sources and artifacts. They are not approval of any compatibility alias, a
full qualification suite, or evidence for other apps, retained Wire data,
pending Takt/Reactor work, Rechain history, or any live deployment.
[Compatibility procedure](../../../docs/compatibility.md)
