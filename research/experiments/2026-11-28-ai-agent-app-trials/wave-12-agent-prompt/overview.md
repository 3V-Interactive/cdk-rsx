# Wave 12 · App trials from the public installation prompt

Six fresh local prototypes start from the published CDK RSX 0.1.1 Agent
quickstart and business descriptions from the app portfolio. Each agent has
an independent Cargo home, Rustup home, target, npm cache and app directory.
The host uses standard Rustup shims in place of its custom Cargo wrapper.
Agents discover the SDK through crates.io and test the main flow on local
PocketIC through generated IC Wire clients. Working apps, caches and raw
results stay in ignored `playground/` folders.

The [evolution trials](evolution.md) revisit these projects with the published
evolution skills, populated KEEP and frozen original clients.

## Release baseline

- Source `47251ceebf452cee8e707366e18d50d0ca4ee2ce`, tagged `v0.1.1` and
  present in merge commit `00a84f4f0`. The 39 new package versions and 23
  unchanged versions make up the rehearsed package graph. The staged upload
  receipt SHA-256 is
  `47c3fa3247b0acd69aaf2439d5f0a2a7bc9cfe0c9cd44ae717f2a184e71bfbab`.
  [Release source](https://github.com/3V-Interactive/cdk-rsx/tree/v0.1.1)
- The quickstart's pasteable block has SHA-256
  `89ae6d4a454855049ab80b816628889773f4552213ebb2a73808b2fe74d6cd18`.
  It uses `nightly-2026-10-15` for installing the CLI and building the
  canister. The installed guide resolves by package, alongside its source.
  [Exact agent prompt](https://github.com/3V-Interactive/cdk-rsx/blob/v0.1.1/cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart)
- The local release run passed 152 selected checks on the tagged commit,
  including 135 verification, eight authoring, five static, three native and
  one PR benchmark-tooling check. The staged Cargo-install rehearsal passed the
  Quickstart, Ashroot, Rechain and Takt scenarios on Linux x86-64. An
  independent clean pinned-nightly install used the same staged package bytes
  and passed populated KEEP through the generated client. These checks cover
  staged Linux x86-64 and same-SDK KEEP. Cross-SDK production KEEP and the
  exact-head four-host matrix require their own evidence.

- Crates.io indexed all 39 uploads with the staged checksums. The CLI archive
  SHA-256 is `95a09f354aff050118098b5f19b14ebc9074399369911bbc89e5912dc84264c9`.
  A clean public-registry install used the literal prompt commands, installed
  the skills, opened the guide and Store source, and verified the 21 SDK
  archives resolved by the counter app. On stock PocketIC 16.1.0, the public
  counter retained 143 through same-image KEEP and accepted the next write to
  145. The GitHub release links the tagged source and Cargo installation.
  [CLI crate](https://crates.io/crates/cdk-rsx-cli/0.1.1) ·
  [Release](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.1)

## Business inputs

### Neighborhood forum

Our neighborhood wants a discussion board. Anyone can read the board, but only
invited residents can start a thread or reply. A volunteer moderator should be
able to close a discussion so it stays readable and nobody can add replies.
Show the newest discussions first, with pages small enough to browse. Even if
several discussions were started together, turning the page should show each
of them once. Give me a way to try the board as a resident, a visitor, and the
moderator.

### Community grants

We run a community fund and want to review small grant requests. A member can
submit a request with an amount and a reason. Each reviewer can vote once and
cannot vote on their own request. Requests open for a fixed time, then become
approved or declined based on the vote. The treasurer needs a list of approved
requests and their total amount so they can plan what to pay. Use sample
members and amounts for the first version.

### Used-equipment marketplace

I need a marketplace for used equipment. A seller can list an item with a
price, and customers can browse listings and reserve items. Two people must
never buy the same item. Use pretend money. Sometimes a buyer loses their
connection just as a payment completes. When they come back and try again,
show whether their purchase went through without charging them twice. Give
buyers a purchase receipt and let sellers see which of their items have sold.

### Local history archive

Our history group needs a public archive for scanned documents. An editor can
add a title and upload a scan up to 2 MB. If the editor disconnects
mid-upload, they should be able to continue later. Visitors can browse
published titles and download the original file. When the editor replaces a
scan, the old one should stay available until the new upload is complete and
the editor publishes it. Visitors should never see an unfinished file.

### Community room bookings

The community center rents three rooms by the hour. A member can put a room on
hold while arranging a booking, then confirm or cancel it. A hold lasts 15
minutes. When it expires, the room should show as available even if nobody has
made another booking. If two people ask for the same slot, only one can hold
it. Anyone can check which times are available. Staff should be able to look
up a booking with its reference number.

### Support operations dashboard

I manage three support queues and need a dashboard for the last six hours.
Staff send batches of resolved tickets with a queue, a customer reference, and
the time it took to resolve each ticket. Retrying the same file should not
double our totals. For each queue, show how many tickets were resolved, how
many different customers we helped, and a resolution time that 95% of tickets
beat. Exact ticket totals matter. The last two figures can be estimates. Let
me try the report on a busy day of sample tickets.

## First business questions

| App | Question | Prototype answer |
| --- | --- | --- |
| Forum | Who invites residents? | The moderator manages invitations. Visitors can read without signing in. |
| Grants | How long is voting open, and what approves a request? | Seven days. More yes than no approves it. A tie or no votes declines it. Only the treasurer needs the payment planning figures. |
| Marketplace | Can reservations expire, and what is the starting balance? | Buyers can cancel. Holds need no expiry. Each sample buyer starts with 1,000 credits. Completed receipts remain available after reconnecting. |
| Archive | How many editors, and is publication explicit? | One configured editor, up to 2 MiB per scan. Publish both new uploads and replacements explicitly. |
| Room bookings | Which rooms, permissions and hours? | Oak, Maple and Cedar. Supply staff and member lists when the desk opens. Accept whole-hour future UTC slots. |
| Dashboard | Which timestamp, batch identity, and queue names define the report? | Use each ticket's UTC resolution timestamp and durations in seconds. Return the earlier result for a retry of the same stable batch ID. Use Billing, Fulfillment, and Technical. |

The dashboard agent first received the prompt on its own. It asked what app
to build and began setting up the toolchain. The dashboard brief came in the
next message. The other five agents received their briefs with the prompt.

## Installed main flows

All apps were new prototypes. They installed the prepared wasm64 on local
PocketIC 16.1.0 and used generated IC Wire 0.34.0 for app traffic.

| App | SDK pieces selected by the agent | Installed result | Local trial |
| --- | --- | --- | --- |
| Neighborhood Board | Ashroot tables and composite indexes, Store typed root | Fourteen discussions, including twelve sharing one timestamp, paged exactly once. Anonymous reads, invitation and closure rules, maximum-length UTF-8 fields, and a three-role terminal demo passed. | `playground/xx1-agent-prompt` |
| Community Grants | Store, Nyxus, tagged retained ballots | Two approved grants totaled $175.50. Voting rules, deadlines, treasurer-only reads, and full 64-request replies passed. Request 65 was refused. | `playground/xx2-agent-prompt` |
| Equipment Exchange | Store and Nyxus maps | Two buyers competing for one reservation produced one winner. Discarding the response after a completed local payment and retrying returned the original receipt with one debit. The seller saw the item sold. | `playground/xx3-agent-prompt` |
| Common History Archive | Store, Hylix shared bytes and collections | A fresh client resumed a 2 MiB scan. The original stayed readable through partial and completed replacement uploads, then explicit publication exposed the exact replacement bytes. Draft access, cancellation, stale reads and pagination passed. | `playground/xx6-agent-prompt` |
| Community Room Desk | Store, Nyxus collections, canister clock | Two members contested a slot and one won. Expiry reopened the room for a query before any app update. Staff retained lookup of expired, confirmed and canceled references. A 168-hour availability reply and both full role lists passed. | `playground/xx9-agent-prompt` |
| Queue Pulse | Store and Nyxus maps and vectors | Ingested 32,768 tickets. Six-hour counts, distinct customers and p95 matched the exact oracle. Retried batches, permissions, cutoff, expiry and bounds passed. A browser demo submitted and retried a file and rendered the sample report. | `playground/xx13-agent-prompt` |

Each app's `README.md` gives its replay command. `notes.md` in the trial root
records the actual compiler, prepared Wasm, source and PocketIC identities,
plus the full assertion set and recovery steps. Every SDK lock entry points
to the public registry and matches the prepublication checksums. The downloaded
SDK archives for the six app graphs were independently hashed here.

| App | SDK packages in Cargo.lock | Prepared Wasm SHA-256 |
| --- | ---: | --- |
| Neighborhood Board | 24 | `56f01d3779ce673fdf536f69df679dc4aaf48af94f865118b396e99aff8502f5` |
| Community Grants | 21 | `5813307beebc08cb2e04fe39417179e52d7a66d806658ff8743934871acbb766` |
| Equipment Exchange | 23 | `991aa8be20c255311de586c6e42821723bcc1b028943963245cf80ce4381a74f` |
| Common History Archive | 23 | `1d783976d771d6acd26d0c5e34b4bae379ff2741c9b5c0444c3c9a3f85629ff5` |
| Community Room Desk | 23 | `ae6a5d798aa0ef611fd35bc952b3135be036cc0154ad8e7b7e5670f2ea7032a4` |
| Queue Pulse | 23 | `fc1bc549d05ae6cf3f4fcd67102d685ad460cfd95cd9e06d578641bde48009aa` |

## What worked

- The prompt led the agents from the pinned nightly to the public CLI and
  the skills, guides and source for each app's resolved packages. Agents
  that added collection dependencies used `cdk-rsx lock` and synced skills
  afterward. The CLI's recovery message for a temporary registry connection
  failure let Grants keep the scaffold and retry skill sync. All apps used
  the public Cargo distribution.
- The packaged Hylix upload recipe directly covered the archive's chunking,
  resume and publication model. The Store guide explained the grant app's
  compile-time rejection of native retained option layouts, and an explicitly
  tagged ballot representation passed. The Ashroot starter exposed composite
  indexes for the forum's tied creation times.
- The artifact verifier caught an edited booking scenario with its exact
  source path. Rebuilding after finalizing the scenario restored verification.
  The apps kept build logs and separate outputs outside the source snapshot.

## Follow-up from the trials

- **Make a fresh install the first packaged test.** Prototype guides prescribe
  fresh installs. The runnable starter exercises KEEP, so agents read
  `cdk-rsx-cli`'s shipped `assets/rehearse.mjs` and reproduced its server,
  constructor and generated-client wiring. Reuse that runner's install and
  app assertions for a fresh-install entry point. Keep the existing KEEP
  behavior for production upgrade rehearsals. Three trials hit PocketIC's
  `path must be shorter than SUN_LEN` under long scratch paths. They passed
  after using shorter paths. The shared runner already creates a short
  `/tmp/rsx-keep-*` directory. [Packaged testing guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally)
- **Show the common constructor signatures together.** The client guide
  explains constructor tuples. Show the corresponding Rust `init` signatures
  and root `arguments` declaration beside the unit and non-unit examples.
  The forum and marketplace each corrected a compile error after opening
  a packaged template or the root macro source.
- **Keep optional formatting separate from setup.** The minimal nightly
  built every app. Agents that ran `cargo fmt` added `rustfmt` when needed.
- **Track the test client's transitive dependencies.** The starter lockfile's
  `@dfinity/pic` emits deprecation notices for older DFINITY packages. The
  shipped `npm ci --ignore-scripts` commands keep binary selection with the
  caller and the installed flows passed with PocketIC 16.1.0.
- **Show a clock-driven query in a test.** Advancing PocketIC's execution
  clock alone left the dashboard's cutoff query at the previous certified
  time. The test passed when it advanced certified time as well.

The app checks exercise first installs, matching generated clients and sample
business workloads. They leave production deployment and cross-release upgrade
admission outside this wave's evidence.
