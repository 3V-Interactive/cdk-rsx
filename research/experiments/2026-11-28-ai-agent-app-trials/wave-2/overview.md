# Wave 2 app trials and SDK skills

Six fresh agents took portfolio apps 7–12. Each built one local user journey
and received a day-two change. Five lanes started together, with the sixth
queued behind the repository's active-agent limit. Application source and
runners live in ignored `playground/xx7/` through `playground/xx12/`. The
individual notes record the commands, evidence, and authoring friction.
[Portfolio and trial method](../app-trials.md)

## Inputs and phase

The SDK snapshot was cut from unified commit
`3909f1346a7d993ce1e56310e4844d0ae5dfdb84` with SDK Git tree
`693b4c89854bbdd94b365b7a4d92c468763bab36`. Trials used the pinned
`nightly-2026-10-15` compiler, canonical wasm64 builder, private Cargo
homes and targets, and local PocketIC 16.1.0 with executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Each lane records its feature-selected inputs and built artifacts. The
seeded dependency caches and staggered starts make this a qualitative
authoring trial. The guides and skill drafts were available during work.
The ignored app manifests point to the frozen shared source. To replay,
prepare a fresh private dependency cache, target and temporary directory
before using the individual commands. [Prepare local builds](../../../../docs/testing.md#prepare-the-environment)

The apps started as prototypes. The hall bookings app explicitly simulated
a production release to test a populated KEEP with a frozen client.
Prototype edits used disposable local state where appropriate.
[Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Maintenance and evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md)

## Projects

| App | Installed checks |
| --- | --- |
| Sealed procurement inbox | The independent HPKE recipient opened the stored ciphertext and rejected bad keys, contexts and tampering. Day two added an uploader-only metadata receipt. [Report](xx7-sealed-procurement.md) |
| Signed release registry | Independent Ed25519 signatures and BLAKE3 digests matched the retained releases. Revocation blocked future submissions and preserved release history. [Report](xx8-signed-release-registry.md) |
| Community hall bookings | Populated KEEP retained deadlines, re-armed a timer, and served the original V1 client. Renewal at the exact deadline was refused and the room released once. [Report](xx9-community-hall-bookings.md) |
| Volunteer skills exchange | The oracle found 394 common neighbors through bounded pages. Withdrawal removed one edge in both directions and invalidated the old cursor. [Report](xx10-volunteer-skills-exchange.md) |
| Civic services directory | Minima and Nyxus each published three 256-row revisions and returned 180 matching entries in eight ordered pages. Stale tokens were refused, and Minima reused the retired block. [Report](xx11-civic-services-directory.md) |
| Component dependency explorer | An independent oracle matched all 24 package distances. The original four-hop search took 22 bounded turns. A graph edit invalidated the old cursor and shortened the fresh path to one hop. [Report](xx12-component-dependency-explorer.md) |

Each app passed a separate replay of its final installed checks. The bookings
replay used both original artifacts and the original V1 client. The directory
replay ran both storage controls over identical rows, queries and results.

## What went into the skills

- Quickstart supplied the owner/root split, private data and the first
  client call. The standalone copy exposed workspace metadata inheritance.
  The inbox needed the root probe's typed `arguments` tuple. The directory
  needed public visibility on the attributed memory module even with a
  private enclosing root. Both paths now link to the working examples.
- Crypto agents used the family catalog and independent host implementations.
  Graph and fixed-width storage agents needed the graph guide and the Minima
  example's provider wiring. The creation skill now routes directly to those
  sources and names the exact `request_limits` and `response_limits` options.
- The procurement inbox isolated an in-cap constructor failure to native
  allocation accounting. Its next in-cap reply exceeded the node allowance.
  The creation skill now suggests replaying the exact bytes and limits with
  the Rust codec to identify which allowance failed.
- The bookings trial froze its real V1 client before KEEP. The maintained timer
  guide supplied the restart rule. The maintenance skill now directs agents
  to retain deadlines and re-arm transient timer registrations in restore,
  then exercise the original client and restored behavior separately.

## Follow-up investigation

The directory's first tuple-valued `FrozenSortedMap` triggered a duplicate
`core::ptr::drop_glue` symbol during native metadata compilation on the pinned
toolchain. Changing the owner descriptor alone left the same failure. A named
`fixed_record!` payload with `FixedBytes<48>` passed the canonical build and
installed work. The trial identifies a working authoring path. The compiler
failure still needs an isolated source-level reproduction.
[Civic services directory](xx11-civic-services-directory.md)

Two explorer launches served a port but created no instance. The same Wasm
and host runner passed with a shorter private PocketIC state path. The replay
recipe records the working setting and the observed startup symptom.
[Component dependency explorer](xx12-component-dependency-explorer.md)

The follow-up reproduced the Unix socket bind failure and narrowed the
Minima error to native code generation with the app's tuple-valued map.
A standard-library-only program then isolated the compiler's reflection
failure. The harness, Wire and cursor changes have separate checks.
[Issue triage and controls](handling.md) ·
[Compiler reproduction](codegen-reduction.md) ·
[Fix qualification](qualification.md)

## Standalone creation skill check

Copied the maintained Quickstart source into a new standalone Cargo package
using explicit package metadata and SDK path dependencies. An initial edit
mistakenly gave `rust-version` the app's package version. Cargo rejected the
manifest. With separate values, lock generation and locked offline fetches
passed for both the app and SDK manifests. The canonical build took 69 seconds
with a seeded registry and fresh Cargo target. The generated client passed the
controller, malformed-request, and missing-key checks on local PocketIC. A
populated same-artifact KEEP preserved all 33 records and accepted fresh writes.
[Quickstart](../../../../tests/canisters/quickstart/README.md) ·
[Generated-client runner](../../../../tests/pocketic/packaged-quickstart.mjs)

The runner verified 1,619 input and output hashes. Prepared Wasm SHA-256 was
`1e472df3d63000e11553ab72c769d8682130793ec518761d75963b0f723e0189`.
The 1,589-file SDK subset has SHA-256
`672eabf5232fa7f8796fde7569605ddaaf8e5ee9181117c4a6a5147fee66a7cd`
over records sorted by SDK-relative path as `<sha256> <bytes> <SDK-relative path>\n`.
