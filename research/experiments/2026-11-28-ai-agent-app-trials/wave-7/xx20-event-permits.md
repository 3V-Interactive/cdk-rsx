# Event permit portal

Astra 6.2 Max used the packaged app-create, app-evolution, and Takt evolution
skills with Quickstart and Chat. The portal accepts applicant evidence,
parallel safety and accessibility reviews, and an absolute public-notice
deadline. It handles repeated evidence and out-of-order approvals. The lock
selected 142 registry packages, including 28 verified SDK archives. Source,
frozen V1, and the runnable demo stay in `playground/xx20-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

Each definition's generated `Bindings::LOCAL_UPGRADE_SOURCE` matches its
owner catalog entry. The V1 production simulation froze permit 2 during
its timed public-notice wait. After KEEP, it retained execution 2, the V1
signature, the exact 48-hour deadline, and its sealed file. It ultimately
issued under the original one-file rule. V2 installed a second definition
and owner for new work, with a two-file minimum and a 24-hour deadline. The
original generated client read both decisions. Unresolved event waits
refused KEEP, and a refused downgrade preserved the pause until manual
resume. Both compiler preflight and the installed rehearsal passed.

Fresh V1 and V2 installs each processed ten permits, with eight issued,
one denied, and one expired. The demo checked eight 512 KiB attachments,
page continuation, repeated filings, access controls, late evidence and
votes, and fresh submissions through the original client. A separate
clean rebuild outside the checkout passed all three installed runs with
its own compiler class. The qualified pending checkpoint was a local
timed wait. Peer callbacks and cross-SDK upgrades were outside the trial.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `d153ccd4e01b7a9f448ca991c8f46c0477f2ea3376bb4fcae26da94f2ea55d25` |
| Prepared V1 wasm64 | `e7f85700479f2c62969cc2fa0b26b0b34898d0ca4d13935049633a6b6fd7db0e` |
| Prepared V2 wasm64 | `d487411101dedb850d9a4b0eefa6393ccd74789685e486c4bce0cb618bbd8fd2` |
| Generated client shared by both versions | `1c98e6b3ad758214fe51bc24ca9defdce23172eaad5d621dce56e3e097ef2def` |

## Authoring findings

- The first native build identified missing explicit byte tags, a retained
  option, and mismatched generated `Local` bindings. The app used tagged
  retained representations and switched the graph's inline methods to
  `Handler`. A side-by-side `Handler` and `Operation` example would clarify
  which Rust trait each generates. [Takt authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)
- The first paused instance expired while V2 built. The passing runner
  queried the exact frozen workflow every ten seconds. The V1 archive and
  output hashes also let the runner replay the older client after the V2
  source became active at the original path. [Purchasing archive tooling findings](xx16-purchasing-archive.md#authoring-findings)
