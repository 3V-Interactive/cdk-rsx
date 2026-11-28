# Wave 3 complete local apps

This wave starts six new prototypes from portfolio apps 13–18. Each agent
uses the project skills, owns one ignored `playground/xxN/` project, and
keeps working notes while developing it. The projects are meant to be run by
another person from their documented local demo and test commands.
[Portfolio](../app-trials.md#application-portfolio) ·
[App creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[App maintenance and evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)

## Project handoff

A handoff includes a usable CLI or page, a complete user journey against
installed prepared Wasm, an example dataset or demo, and a repeatable acceptance
run. Check the expected refusal and readback as well as the normal path. Keep
app source, demo scripts, the app README, and `notes.md` under the app folder.
Keep raw run output and artifacts in private scratch. The authored reports
record SDK skills used, observed friction, exact identities, and scope limits.

| Project | User journey |
| --- | --- |
| Support operations dashboard | The web dashboard imports JSON, selects a date range and charts estimated p95 and distinct requesters. Installed tests checked compatible merges against exact fixtures and verified populated KEEP and fresh writes. [Report](xx13-support-operations.md) |
| Multi-branch library inventory | The interactive console publishes catalogs for two authenticated branches and resumes a bounded Rateless IBLT comparison. It recovered a pending comparison through KEEP and returned exactly 26 branch-only titles. [Report](xx14-library-inventory.md) |
| Courier dispatch network | The operator shell uses a dispatcher and two installed depots. An unusable ACK triggered an exact retry with one stored pickup, while the quiet depot progressed through a busy depot's backlog. [Report](xx15-courier-dispatch.md) |
| Public purchasing archive | An office, archive, and indexer run as separate canisters. The Reader followed an archive redirect, resumed a saved prefix after KEEP, and produced seven exact searchable awards. [Report](xx16-purchasing-archive.md) |
| Utility outage status page | The status page and operator console publish incident timelines with certified HTTP and a separate Rechain proof under one root. Populated KEEP restored the public snapshot, and independent verifiers refused altered proofs. [Report](xx17-outage-status.md) |
| Field sensor batch upload | The station console enrolls principals, uploads bounded batches and exposes gaps and reading pages. The matched IC Wire and opt-in Tripwire runs returned identical receipts and exact stored results. [Report](xx18-field-sensor-ingest.md) |

## Pinned inputs

Unified revision `e8ded839b67ce285dc837eb28a861ed06224258a` and SDK
Git tree `4e57e20a9d4fb39c1e093f8a89cae4acbc97a184`. The shared ignored
source snapshot was taken from that commit. Use the pinned compiler
`nightly-2026-10-15`, separate Cargo targets and caches, fresh canonical
wasm64 artifacts, and each project's own short PocketIC state directory.
The measured binary is PocketIC 16.1.0 with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
[Build guidance](../../../../docs/building.md) ·
[PocketIC host guide](../../../../tests/pocketic/README.md)

The first five lanes started together. The field sensor lane started after
the dashboard handoff. The lane reports distinguish setup, build iteration,
and installed checks. Seeded caches and different workflows make the authoring
comparison qualitative. Any within-app control records its own matched input
and work.

## Independent replay

The final installed acceptance runner for each app passed in a separate
owned PocketIC session. Replay used the selected prepared artifacts and their
generated clients. The individual reports record additional demo and console
smoke checks. The local bridge in the outage app verifies raw HTTP
certification, including after restoration.

## What took the projects past the first build

- The dashboard needed a concrete Store write scope for mutations and a
  generic view for reads. Its browser checks exercised an empty date range,
  chart changes, a refused import, and successful readback. [Dashboard notes](xx13-support-operations.md)
- Library Ledger kept a resumable catalog comparison visible in the operator
  terminal. It verified exact retained offer bytes, separated partial progress
  from final results, and let an operator browse the published catalog by
  version. [Inventory notes](xx14-library-inventory.md)
- Courier Dispatch needed a small app-level explanation of the three delivery
  states. A physical callback can retire its permit while a logical ACK is
  still outstanding, and a depot may already have issued a business receipt.
  The CLI shows transport and receipt status separately. [Courier notes](xx15-courier-dispatch.md)
- The archive needed the generated typed root around Rechain components and
  a check for the Reader's saved archive route. Its next poll drained that
  route before reading the next range from the source. The operator shell
  supports both ordinary use and a piped command stream. [Archive notes](xx16-purchasing-archive.md)
- The outage page used a separate verifier for certified HTTP and checked
  Rechain's witnessed chain tip under the same root. The restored canister
  rebuilt its transient application subtree from durable public state. The
  browser demo uses a local bridge over that raw verified response.
  [Outage notes](xx17-outage-status.md)
- The sensor console exercised full pages and maximum batches in both
  transports. A full 32-row page fit the Wire byte cap and exhausted the
  node allowance. Raising the allowance admitted the same page. Tripwire
  remained opt-in and used a separate Rust packet builder.
  [Sensor notes](xx18-field-sensor-ingest.md)

[SDK and authoring follow-up](follow-up.md) records the maintained fixes,
recipes, and archive Reader regression check.
