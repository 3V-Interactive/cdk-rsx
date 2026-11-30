# Wave 4 release consumption and evolution app trials

Six fresh agents built the two previously unbuilt portfolio apps and four
fresh implementations of earlier briefs. Each lane delivered a usable local
product slice from the current SDK skills and guides. The target is to see
which steps a new agent can complete with those instructions and where it
still needs a fixture, a diagnostic, or maintainer knowledge.
[Portfolio](../app-trials.md#application-portfolio) ·
[Changes under trial](../release-replay/readiness.md)

## Installed app results

| Project | Installed outcome |
| --- | --- |
| 19 · Product recall registry | A failed Recode preserved the whole stable image. A valid upgrade recoded the serial index from Nyxus to Minima beside unchanged Hylix bulletins. The old client wrote a fresh record. [Report](xx19-product-recall.md) |
| 20 · Event permit portal | A partially joined V1 review kept its original deadline. Fresh permits used V2's stricter evidence rule and both definitions survived a second KEEP. [Report](xx20-event-permits.md) |
| 1 · Neighborhood forum | The external registry consumer installed both skills. Frozen V1 and V2 clients read the same full page with present reply counts, and V1 could post again after KEEP. [Report](xx1-packaged-forum.md) |
| 2 · Cooperative grants DAO | The old client verified the mixed certified chain, skipped an auxiliary note, and stopped at a required budget reserve. V2's projection matched the six-credit live budget. [Report](xx2-grants-dao.md) |
| 15 · Courier dispatch | A malformed ACK retired the physical permit while the receipt became ready and the prefix remained pending. The exact retry produced one depot ticket and the quiet depot made progress. [Report](xx15-courier-dispatch.md) |
| 17 · Utility outage status | The certified HTTP page and signed Rechain history shared a root after KEEP. The operator published a fresh update and verified the complete 24-record history over six bounded pages. [Report](xx17-outage-status.md) |

## Protocol and evidence

The wave pins unified commit `8b85e4805fd95f3c2dc3541056ad33a5cd27ae6b` and
SDK tree `d405961cde695504e25d8d1e0618ddd37f13d886`. The compiler is
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`. The
installed target is wasm64 on PocketIC 16.1.0, executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Five lanes started together. The outage lane used the slot freed by courier.
Each lane owns its Cargo cache and targets, build output and PocketIC state.

The apps start as local prototypes. Each designated evolution exercise
populates and freezes a V1 baseline, then rehearses a supported V2 change
with the original generated client or frozen Reader as appropriate. The
release lane uses local staged Cargo archives to simulate crates.io use.
The lane reports distinguish build setup, authoring iteration, installed
checks, and the boundary they actually prove. Timing and friction across
different app scopes are qualitative.

## Independent replay

All six final acceptance commands passed in new owned PocketIC sessions
using the lane's prepared images and generated clients. The original clients,
wrong-path rejection controls, failed Recode, and proof refusals were replayed
where assigned. Each ignored app folder has a launcher, demo or interactive
interface, README, and working notes. Its authored report records the build
inputs and how to rerun it.

## Links in extracted guides

The [packaged consumer follow-up](consumer-follow-up.md) records the release
layout changes and the standalone replays of permits, recall, and outage.

The packaged forum found both the Store and Wire guides through the resolved
Cargo manifests. A separate audit checked each relative link occurrence in
the actual packaged Markdown. Each guide matched its frozen checkout source.

| Guide | Resolves from the Cargo archive | Resolves in the tools bundle only | Shared harness docs required | Harness fixture required |
| --- | ---: | ---: | ---: | ---: |
| Facade consumer guide | 1 | 0 | 0 | 0 |
| Store authoring | 8 | 7 | 7 | 3 |
| Store upgrades | 6 | 4 | 12 | 1 |
| Wire evolution | 2 | 1 | 1 | 0 |

The package locator works. Cross-package links work in the tools bundle when
the target crate is present under `crates/`. A no-checkout release still needs
a route to shared guidance and linked fixtures. Check link resolution in a
staged release as well as in the checkout when deciding what to ship.

## Guidance changes from the wave

- Forum, permits, and recall all encountered `root catalog rejected` when
  staging the successor in a different app directory. Rebuilding from the
  original real source path with separate artifact outputs admitted the
  supported changes. The recall run then reached its independent failed
  conversion test. The packaged guide now owns the build-path advice and
  points to the compiler entries in the artifact receipts. It also points to
  the exact repository revision for links outside the bundle.
  [Release consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)
- The permit portal preserved generated definitions by opting into
  `LOCAL_UPGRADE_SOURCE` through a scoped definition factory. Its workflow
  reads durable review facts during local waits. The guide now identifies
  where the generated definition gets the frozen source contract.
  [Workflow evolution](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md#choose-the-supported-keep-boundary)
- The DAO missed the documented direct engine dependency when deriving
  `NyxusData` through Collections. The creation skill now names the relevant
  Store section. The forum, recall registry, DAO, and outage app each
  reproduced visitor budget refusals on legal replies that fit their byte
  caps. Outage narrowed the page and verified the entire history across
  pages. The evolution skill now puts the full-shape Wire check before
  freezing the baseline.
  [Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
  [Evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)
- The outage app returned its HTTP certification entry from a helper. The
  recipe now shows when the entry must own its components and points to a
  maintained Reactor host for apps with no peer delivery routes.
  [Composed HTTP certification](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)
