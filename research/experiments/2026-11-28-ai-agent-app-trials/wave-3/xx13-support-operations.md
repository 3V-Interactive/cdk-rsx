# Support operations dashboard

The finished local prototype lets a support lead ingest one synthetic
submission per UTC date, inspect daily activity, and compare a custom date
range. The dashboard has a demo loader, a JSON file importer, p95 latency and
distinct-requester estimates, a chart selector, a daily table, and explicit
empty and refusal states. Browser routes run through a loopback Node bridge
that calls the installed canister's generated IC Wire client.

The operator is the canister controller for ingestion and range aggregation.
Daily results are public reads, verified with a separate non-controller
principal. Ingest commits an immutable date and refuses overlapping input
for the same day. The sketch owner retains Minima DDSketch and MinimaHll
descriptors under a single stable-memory provider. The range update merges
compatible daily sketches into reusable descriptors and releases their
payload blocks before return. A requester present on several days is
deduplicated in the HLL union. Request counts are exact.

The app is a disposable local prototype. Same-artifact KEEP was exercised
on populated state to qualify the provider rebind. The browser workspace
lasts for the local demo process.
[Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)

## Installed and browser acceptance

- Four disjoint UTC dates supplied 3,530 observations. The fixture includes
  a missing date and overlapping requester sets. The full-window exact
  p95 was 430 ms and the DDSketch estimate was 432.7466 ms. The exact union
  had 1,035 unique requesters and HLL estimated 1,050.9975. Daily, early
  two-day, missing-date, full, and 31-day boundary ranges passed.
- The oracle sorts raw fixture latencies and takes the lower order statistic
  at `floor((n−1) × 95/100)`. It constructs an ordinary JavaScript set from
  the fixture IDs. DDSketch estimates stayed within the configured 1%
  relative error and floating-point tolerance. HLL estimates stayed within
  the fixture tolerance of 6% or one requester. HLL's 1.625% nominal
  standard error follows 4,096 registers.
- A non-controller could read days. It was refused ingestion and aggregation.
  Inverted and 32-day ranges, an invalid UTC date, empty input, a mixed batch
  with one out-of-range latency, a malformed Wire frame, and duplicate
  submission were refused. The prior summaries matched before and after
  the refusal paths. A cross-origin bridge mutation was refused too.
- The largest legal 2,048-sample batch encoded to 26,631 bytes. It used
  the largest date and 64-bit requester IDs. A 2,049-sample batch received the
  typed input-count refusal. After populated KEEP, all stored dates matched,
  the same range estimate passed, and a fresh JSON import accepted zero
  latency and the maximum 64-bit requester ID.
- Headless Google Chrome exercised the real page, including the empty view,
  idempotent demo data, chart selection, a custom range, an invalid-range
  message, and a JSON file upload. The 390 px viewport fit without page
  overflow. No page errors were raised.

## Authoring findings

Quickstart and the Minima provider example established the root and stable
capability boundaries. The first native check reported E0599 when mutation
methods used a view generic over `Access`. Moving those methods to
`View<'_, Scope<'_>>` kept the query view read-only and made the intended
scope explicit. A short cross-link from the creation skill to the concrete
write-view example would help authors find this distinction sooner.

The Minima APIs made it straightforward to use one fixed DDSketch
configuration and one HLL seed across all daily inputs. The merge methods
need mutable stable storage, so the browser range call is an explicit update
that clears its temporary aggregated payload. The HLL merge also requires
two borrowed node buffers. The paired canister and browser tests validate
the actual estimates. The browser presentation labels the metrics as
estimates and counts covered dates separately from missing ones.

The generated bindings project wide numbers as BigInt and options as
`{some: value}` or null. The loopback bridge turns BigInt into decimal strings
for JSON. The upload form preserves 64-bit requester IDs using strings.
The versioned memory recipe owns the configured latency range, precision,
and seed. The browser client can change independently while using the same
Wire contract.
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Minima guide](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/docs/guide.md) ·
[Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md)

## Reproduction and provenance

The application, demo data, and test sources live in ignored
`playground/xx13/`. From the harness root with the wave's pinned source and
qualified executable available:

```sh
./playground/xx13/run.sh prepare
./playground/xx13/run.sh
./playground/xx13/run.sh test
```

The default command prints the loopback URL. The test command creates a fresh
artifact and PocketIC instance and writes its result next to the build
receipt. The optional browser smoke source is `host/browser-test.mjs`, which
accepts the canonical artifact stem and qualified binary path. It uses an
installed Playwright entrypoint selected through `SUPPORT_PLAYWRIGHT_ENTRY`;
`SUPPORT_CHROME` can select a Chromium executable.

| Input | Identity |
| --- | --- |
| Unified source commit | `e8ded839b67ce285dc837eb28a861ed06224258a` |
| Frozen SDK tree | `4e57e20a9d4fb39c1e093f8a89cae4acbc97a184` |
| SDK source closure, 1,589 files | `181e23cdc9bd4be0abb1aff532e57f29864485cf81ec5ab8491bf8a1fe97d303` |
| App package source closure, 10 files | `16df1f18d04c666a07bf09f964ac5a791d4d1658d18b0075f9ccdae938bfd8de` |
| Prepared wasm64 SHA-256 | `1dfb7d014d7b09e942ef7e6b988560b85d3724f29937bad7228ca95e4810ecc9` |
| Wire descriptor SHA-256 | `bb5c07ed42c7df2123236d8483e2c8ba25f3f4d718ecd465627cacb8657b5137` |
| Generated client SHA-256 | `881f6ddfb472eafcb7dd44d38ac3657412c2c3ed3c1a2e5b91b075c395361087` |
| PocketIC 16.1.0 SHA-256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Closures are SHA-256 of sorted `<sha256> <bytes> <relative path>\n` records.
The host verified all 1,619 build input and output hashes before the installed
replay. Separate local Chromium execution used version 158.0.8127.88
with Playwright 1.64.1.
