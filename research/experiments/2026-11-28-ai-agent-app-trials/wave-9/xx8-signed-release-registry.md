# Signed release registry and RSA-PSS

A controller activates a signing key owned by a maintainer principal.
Maintainers submit signed release manifests. Readers browse the immutable
ledger, look up historical public keys, and independently verify the
manifest and artifact digest. The registry uses Nyxus maps for approvals and
key history, retained shared strings, and the packaged public-only
RSA-3072/PSS verifier. Node 24.22.3 with OpenSSL 3.6.5 signed and verified the
local fixtures independently. The canister and logs received no private key.

## Installed rehearsal

Pinned PocketIC 16.1.0 ran the canonical wasm64 builds and original generated
IC Wire 0.34.0 clients. All 36 V1 approvals matched byte for byte and passed
independent verification against the public keys returned by the canister.
The first 20 used signer 1. The subsequent 16 used signer 2 after rotation.
The bounded page sequence was 16, 16, and 4. The biggest legal publication
request was 4,571 encoded bytes. The first V1 page was 73,125 bytes and its
V2 variant was 73,128 bytes, comfortably within the 400 KiB Wire cap.

An outsider could neither rotate keys nor submit a legitimate signed
manifest. Invalid modulus, reactivating a retained modulus, an empty
signature, wrong key, wrong audience, non-profile salt length, changed
manifest, oversized notes, and a validly signed conflicting release ID all
refused. A repeat returned the same approval, including when independently
re-signed with a new salt. The first accepted signature remained readable.
After rotation, the revoked key could still verify old approvals and could
no longer publish. The generated client also refused a request whose notes
alone exceeded the Wire cap.

V1 was populated and paused before copying its verified source and editing
V2. V2 added only a tagged optional `active_signer` to the page reply.
The compiler preflight matched and the same canister admitted KEEP. The
V2 client decoded the saved V1 page with that field absent. On the exact
V2 bytes, V1 retained its old projection and V2 saw signer 2. Both clients
read all 36 existing approvals exactly and published one new release each
using the retained current key. V1 independently verified all 38 afterward.
The V1 artifact completed at 18:21:57 UTC, the populated checkpoint was
written at 18:22:12, and the installed KEEP report at 18:23:11.

The scope is local app-only KEEP and correctness of this RSA backend under
the tested profile. Full 256-row ledger and eight-key exhaustion, package
version upgrades, and performance were outside this rehearsal.

## Developer experience

- Started from the packaged consumer guide, creation and evolution skills,
  the typed Nyxus Quickstart, and the resolved RSA README. Those sources
  sufficed to wire memory, `evolve_reply`, the public-only modulus, and the
  signed fixture without cloning the harness. The app's manually copied
  skills matched the bundled files byte for byte.
- In a separate directory where `git rev-parse` did not resolve a repository,
  the consumer guide's `gh skill install --from-local --agent codex --scope
  project` worked with gh 2.106.0. It added a local-path metadata field and
  preserved the skill body. Codex CLI 0.169.0 listed that exact project
  skill path in a fresh local `debug prompt-input`. This checks discovery
  separately from automatic model selection.
- **Packaged prerequisite.** The general consumer guide asks for a native
  build toolchain and the RSA README describes wasm64 support. The C build
  fails at `ToolNotFound: failed to find tool "clang"` with native GCC
  available and no Clang on PATH. Reproduced the failure with the exact
  candidate and recovered by supplying bare Clang 21.1.8 through
  `RSA_CLANG`. The verifier build script already recognizes that variable
  and tries to unwrap a Nix host-only wrapper automatically. A short
  wasm64 prerequisite line in the RSA README and a clean consumer replay
  with the command would make this path discoverable.
  [RSA README](../../../../cdk-rsx/crates/crypto/rsa/README.md) ·
  [Build script](../../../../cdk-rsx/crates/crypto/rsa/build.rs)
- The first app build incorrectly resolved `Fixed` under `wire::upstream`.
  The Wire evolution guide already identifies `wire::evolve::Fixed`, and
  rustc suggested that import. The corrected app built and retained the
  fixed nested record under an evolving page. The baseline and candidate
  native metadata builds still emitted an unused endpoint-only import
  warning. No SDK runtime defect reproduced.
  [Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

## Replay and provenance

Use `playground/xx8-wave9/rehearse.sh` with the staged SDK and Wasm64-capable
Clang. The app code, rolling notes, frozen V1, and result files remain
ignored. The first successful build used the bundle's `tools/env.sh`,
then fetched the standalone app and SDK locks and ran `tools/build-app.py`
with `--offline --locked --compatibility-package-archives`. The runner
validates completion markers, uses original generated bindings, and checks
the public PocketIC binary pin. Each verified artifact had 1,997 source
records, 2,017 checked files, and 24 selected archive-backed SDK packages.

- Tools commit `54d3ff9285922b84f299f76e7eb477c5110c7598`, archive
  stage commit `fada422b6aa81a64c22602a999b6f83daf6fafa0`, pinned Rust
  compiler `7df81381d027710708209f36b98d11b1c88f8d2e`.
- V1 prepared Wasm `f7958441964bfffd040304026ea86fbc9ea52e2b7184f954ab8da6ad859f4706`,
  manifest `de22a42bf4f64cfaeaed087802c6e3fef1bcca3691a396aeaf04fe52112b9044`,
  client `ee581082ec5d42fd48b066e097e3b9f06fad5f1892c983710791f6b8d404da7f`.
- V2 prepared Wasm `db885dab718997407079f738e48b9b795b5e8ba101689590c2d6a83ca0e11804`,
  manifest `02cb800752236283dbc228e6bf8294f8cfaa6e26d6201386e5e8239428f5530b`,
  client `0cbbc5e32523ff432b6af478d7b7482ca666482c355c28e3abeda46823d7861f`.
- Shared lock `6da6a0fa6f1b355aa106ac510ab38cac276e3b66e21a535b6d7f45e54d561458`,
  RSA archive `da7446a5f35bdadaf6cea62f91c1a35903a005ea86a03d4fad2542fa22ac038e`,
  installed report `dc43f3199f46781a7d0c8c16f9986bd626416a33488a4d5ab7428fc95fa81e7d`.

The README replay rebuilt both versions in a new directory outside Git and
passed all installed checks. Both descriptors, clients, runtimes, and
codecs matched the original builds byte for byte. The relocated prepared
Wasm identities were `ea50ac0e73ac942493b90a25069f67142c452549edc6029a0354ba64bafca1fe`
and `f47ad22da77e6a5d5c16e9c151e613bc8c4e6ce896cd59c17310a44acc321fd5`.
The clean installed report SHA-256 was
`e5d60983b84cd5ca2340a8f86547ecb5ea87b4caaff1340a320f909195aeaf06`.
