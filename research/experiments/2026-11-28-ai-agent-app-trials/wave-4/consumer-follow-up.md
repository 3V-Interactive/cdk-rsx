# Wave 4 packaged consumer follow-up

The initial Wave 4 runs used matching skills in all six apps. The forum
exercised an extracted tools bundle and local registry replacement, while
the other five apps built from a frozen checkout. This follow-up took three
of those apps through the standalone release path to cover Takt generator
builds, cross-engine Ashroot upgrades, and composed certification.
[Wave 4 results](overview.md)

## Method and inputs

The existing application source stayed in ignored `playground/` directories.
The rehearsal copied each app into a directory outside Git, resolved it from
one locally staged set of 33 Cargo archives, and built with the extracted SDK
tools. Each lane owned its Cargo home, target, artifacts and PocketIC state.
The lane installed the matching skills from the bundle and located the
versioned guides through each package's `cargo metadata` manifest path.
The simulated production switch froze a populated V1, its generated client,
and its prepared artifacts before staging a supported change locally.

The archive staging started at unified commit
`3dbc6a836db5eb1bdd04e835a0b33228c822dbea`, SDK tree
`471b4ccf93bcaad1b8ec60a4d23d449eda702692`. The installed app replays used tools
archive SHA-256
`ecb706b2e79347471d4bf0c9823d7d2517cadf8badc0b231bc8dc341b99710bb`.
Its `SDK-SOURCE.json` SHA-256 was
`84be9b9815152a45e76fcb8cfec78a4b9fece1b4d5586bdccb58a1476521cedf`.
The tracked SDK inputs match that tree except for an existing edit to the
Store architecture Markdown. The tools bundle contains the generated
standalone Quickstart and its PocketIC host tooling. The compiler was
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`. The
installed tests used wasm64 and PocketIC 16.1.0, executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

## Installed standalone replays

### Event permit portal

The build resolved 27 SDK archives, including the Takt generator as a build
dependency, and installed the creation, app evolution, and Takt evolution
skills. Its lock SHA-256 was
`fac54bcec44290ade150e1ae03a95f20d643d986f185b835981e06ea25868917`.
V1 and V2 prepared Wasm hashes were
`bc8d31be7943dff1c909d6eb18507646d065927416d5cd5da77ce9d66f4bed0c` and
`bb321ea054e256e035a0864cec24e847d9187a8a52f3857b24ffa8868ca4bbdb`.
The original generated client retained SHA-256
`6d90bb59844f60984b480e08f6f8731ffc6839bcf31b91fdab5e6cf5d4c274a8`.

A running V1 review entered KEEP with a partially satisfied join. It resumed
under definition 41 with the original deadline and decision rules. A fresh
permit used definition 42 and the stricter evidence rule through the same
client. A second KEEP retained both definitions, the downgrade was rejected,
and a later V2 write succeeded. The maximum legal 96- and 192-byte fields
round-tripped. Preflight agreed on the effective wasm64 compiler policy for
the original build receipts.
[Original permit trial](xx20-event-permits.md)

### Product recall registry

The build resolved 27 SDK archives and installed the creation and evolution
skills. Its lock SHA-256 was
`00172e2e61acb1a828faab00e81ff5a538932fb8995f1a54e85445fa4bdd495b`.
The prepared Wasm hashes were
`4cc3a49042ad4fe5d6489e18e7c50590ee21f1ed7b5cdeb852cfb0e2d5d218b1` for
V1, `fbd80cb0bb785fc3ae9db09ecafacf7206dc8a11abeeae17505c1e8080e825dd`
for the failure control, and
`67442ec963c5ee8108a0a7c5a7e608a8727e408de2adc5a0397352d6d6f179e5`
for V2. The frozen generated client SHA-256 was
`665a17dcda8a25f2d56e91279c3cd00ed1b805c954bb84922efdda94b91e1323`.

The deliberately invalid key trapped during Ashroot migration. All 131,072
stable bytes, the installed module, the 14 bulletins, and the 32 serials
survived the rejection. The valid V2 recoded the Nyxus serial index into
Minima beside the unchanged Hylix bulletins. The old client read and wrote
after Recode, the current client used two additional query methods, and a
second KEEP preserved the fresh write. Preflight returned a compiler-policy
match for both candidates, including the candidate that later failed
conversion. The 12-bulletin reply encoded to 5,463 bytes.
[Original recall trial](xx19-product-recall.md)

### Utility outage status

The standalone build resolved 25 SDK crates and one stock
`ic-certification` 3.2.0 used by both the HTTP adapter and Rechain. The stock
crate checksum was
`754e3037360152de7e5f2bd0ccf51db8864b6a03c5a2b4ffc6a65286c0e2ffa7`.
The application Rust source carried over unchanged. The app installed the
creation, app evolution, and Rechain evolution skills. Its lock SHA-256 was
`140b2a22acd0050b492343d8d4ec5f69c54a5e8979b48f74b7a9e2bb642f253b` and
prepared Wasm SHA-256 was
`0be1aa0b1c1ed9bbcc891cfe4350c045ab3373501f95a8ffbf2b91f665e83446`.

The independent HTTP v2 verifier and the Rechain verifier authenticated the
same witnessed root and rejected an altered body and witness. A populated
same-image KEEP restored the page, three certified records, and the private
operator note. A fresh update changed both authenticated proofs. The 12-row
board reply was 1,447 bytes and the 24-record history verified in six
four-record pages, at most 1,563 bytes per page. An oversized page was refused.
An independently installed loopback demo served the verified HTML. The replay
carried its app-specific proof runner and native verifier from the original app.
[Original outage trial](xx17-outage-status.md)

## Release layout validation

A separate archive stage with the projected docs checked 432 local links
across 140 bundled Markdown files and verified the extracted docs of all
33 selected `.crate` archives. The package gate also compared each included
guide against its projected source bytes. The bundle README reached the
Quickstart source, its shared docs index reached the evolution guide, and the
Wire guide reached the executable budget example. Hosted links were checked
against paths in the recorded Git tree.

The final combined stage's bundle SHA-256 was
`0084acdaf60d31601a1eee3a830d5d7e67e34cd1d20d9e08744de1f24109f5ed`, with
SDK source receipt SHA-256
`41d62c5981d95be132cd585fffab995f020e36707773841cb55ad518dc4b8a7e`.
The three selected dependency graphs and 266 non-Markdown `src/` files in
the SDK archives matched the installed replay stage. Archive checksums and
the locks that record them reflect the new package contents. The early
archives remain the source for the installed app results above. The Wire
example also passed when run directly from a newly extracted tools bundle.

Quickstart built from 23 staged archives. Its initial installed run hit
PocketIC's Unix socket path limit while creating an instance. A retry with
a short private state path passed. The bundled runner now defaults to a
short parent directory and lets the session helper own and clean up its
unique child. The updated runner passed from a deeply nested extraction
with no state-directory override, using the original verified Wasm
`69d8c32688023f61684e01683eca12cae6ff373d7b4e3450563d3d454c16a3ac`.
It checked controller access and malformed Wire refusal, preserved all
33 scores across KEEP, and performed fresh writes.

## Repeat the rehearsal

Stage the ignored Wave 4 canister fixtures together with the pinned
toolchain. The stage receipt records the selected archive checksums and
locks before build or installation.

```sh
run=$(mktemp -d /tmp/rsx-app-consumers.XXXXXX)
python3 tests/tools/rehearse-packaged-sdk.py --output "$run/release" \
  --stage-consumers playground/xx20 \
  --stage-consumers playground/xx19 \
  --stage-consumers playground/xx17-wave4/canister
```

For each app, copy the prepared standalone source and lock to its own real
path. Give it a private Cargo home and target and use the release's source
replacement. Install the relevant skills and use the release `build-app.py`
for the variants in the original lane reports. Keep the same physical build
paths across V1 and V2 with separate artifact directories. Run the app's
original acceptance sequence against the generated artifacts using the bundled
host libraries. The no-checkout runners used the same locked npm inputs and
replaced their original checkout-relative imports with that host directory.

## Authoring and release changes

- The extracted bundle has a local index for shared guidance and a runnable
  Quickstart with its README and source. Links within a Cargo package remain
  relative, and cross-package or harness links in crate guides resolve to the
  repository at the release commit. The release assembler reads the canonical
  Markdown once and checks the local links in the extracted tools and Cargo
  archives. A consumer working offline can find the other shipped guides via
  the bundle index or the resolved crate's manifest directory.
- `--stage-consumers` packages a common SDK archive set for app fixtures and
  verifies each external lock and resolved dependency graph against its
  staged archive checksums. The app's installed test remains the authority for
  its behavior. Source replacement is local staging for an unreleased SDK.
  [Release rehearsal](../../../../docs/building.md#rehearse-the-quickstart-release)
- `qualify-compat.py preflight` reads the original completed artifact receipts
  and checks the target and effective compiler policies before KEEP. Against
  the original forum receipts, same-path V1/V2 matched and the relocated V2
  reported the changed `/workspace` remap and a different effective identity.
  A tampered inventory fails validation. A matching policy leaves predecessor
  and populated upgrade checks to the app rehearsal.
  [KEEP preflight](../../../../docs/compatibility.md#check-compiler-policy-before-keep)
- The maximum-size Wire reply example encodes and decodes an eight-row page
  with full-width values and present tagged fields under the published limits.
  With the byte cap held fixed, tighter node and allocation budgets each
  refuse the same page before the encoder publishes any bytes. The evolution
  skill points users to the example and the KEEP preflight before freezing a
  baseline.
  [Wire example](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#rehearse-a-maximum-size-reply)
- The composed certification guide identifies the stock registry dependency
  check and scopes the patch to checkout builds.
  [Composed HTTP and Rechain certification](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)
