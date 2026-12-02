# Wave 13 · Browser clients and published CLI coverage

The React trials continue the six working 0.1.1 applications from the
[onboarding and evolution trials](../wave-12-agent-prompt/overview.md). The same
agents preserved the frozen evidence, improved their apps, and exercised React
TypeScript using generated IC Wire modules and an installed local PocketIC
canister. Each trial records where identity, transport, encoding and decoding
run. Working apps and receipts remain in ignored `playground/`.

Fresh projects use the exact [published prompt](https://github.com/3V-Interactive/cdk-rsx/blob/v0.1.1/cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart)
with business briefs and focused CLI checks. They use independent empty Cargo,
Rustup and npm homes with stock Rustup command shims. Astra 6.2 Max and Sol 6.2
are assigned different projects for coverage.

## Independent TypeScript control

TypeScript 5.9.3 accepted the frozen Queue Pulse V3 `.wire.ts` with both generated
`.mts` sources and `.mjs` runtime modules. The command used `--noEmit --strict
--skipLibCheck --target es2022 --module esnext --moduleResolution bundler`.
Repeating it with only the `.wire.ts` and `.mjs` files produced `TS7016` for the
runtime import. Copying the generated group together provides type information
without intermediary declarations. The follow-up Wire guide now records this
and names `cdk-rsx build` as the application entry point.

The released `cdk-rsx tool wire-runtime-js` exported both generic runtime
modules as `.mts` and `.mjs`. Using the frozen V3 descriptor, `tool
wire-bindings --javascript` reproduced all five app-specific files byte for
byte, and `tool check-wire` matched the descriptor to the prepared Wasm.

The published 0.1.1 `profile symbolize` also replayed the saved Wave 11
support-dashboard trace against its exact debug artifact and archived sources.
It reproduced 1,098 recorded blocks, 19 dynamic sites and 394 of 419 requested
source points. This was an offline attribution control using the original trace.
[Wave 11 profile baseline](../wave-11-registry-cli/overview.md)

## React projects

| App | Change | Browser and CLI evidence | Local trial |
| --- | --- | --- | --- |
| Neighborhood Board | Added a viewer-permissions query and a React board with reply paging and moderator actions. | Direct signed calls passed Unicode compose and reply, 13 tied timestamps across pages, anonymous queue refusal, and moderator invite and close. The released Wire manifest showed nine shared methods and the constructor unchanged. A populated V2 client KEEP passed. | `playground/xx1-agent-prompt` |
| Community Grants | Added a query to restore a member's ballots on reload. The React awards view verifies public history and supports member actions. | Chrome directly verified 11 certified records with nine visible awards across report events. A private-text read was refused. Manifest exports repeated exactly and a populated original V2 client KEEP passed. | `playground/xx2-agent-prompt` |
| Equipment Exchange | Added buyer receipt and pickup recovery to the React listing, reservation, payment and collection flow. | Chrome discarded a completed payment response, reloaded, and retried identical Wire bytes under the same signer. It checked the original receipt, one debit, maximum `u64` and role refusals. Both actual Takt graphs checked, `check-project` passed, and the original pickup client replay passed. | `playground/xx3-agent-prompt` |
| Common History Archive | Added an editor-only draft listing so the React editor can recover partial uploads after reload. | Direct signed browser calls recovered offsets of 1,048,576 and 524,288 bytes. Five downloads matched expected bytes and chunks stayed within 256 KiB. The draft listing refused a different signer. `verify` refused a changed codec then passed after exact restoration, and the V1 client passed KEEP. | `playground/xx6-agent-prompt` |
| Community Room Desk | Added desk context for caller permissions and a hold countdown to the React schedule. | Direct signed calls admitted one of two competing holds. A time advance reopened the hour without booking updates. Staff block and clear, member actions, and both prior clients passed. `tool inspect` matched the verified artifact and `check-wire` passed. | `playground/xx9-agent-prompt` |
| Queue Pulse | Rebuilt the report and upload flow in React and added CSV export. | One browser bundle used the generated V3 bindings for direct signed calls to frozen V2 and V3 canisters seeded with 32,768 tickets each. V2 showed an absent median and an empty CSV cell. V3 displayed `1,800.5 s` and exported `1800.5`. Counts, p95 and retry receipts matched. | `playground/xx13-agent-prompt` |

## Browser integration findings

- The browser can use the generated Wire frames with a signed
  `@icp-sdk/core` `HttpAgent`. The successful demos used PocketIC 16.1.0's local
  HTTP gateway. Their static asset servers supplied the UI and fixture
  connection details, while application traffic went to PocketIC directly.
  The tests asserted the exact installed Wasm or its build receipt and ran
  normal role, reload, retry, and paging actions in Chromium.
- The 0.1.1 starter uses `@dfinity/pic` 0.16.1. It can install canisters and
  control time, while the JavaScript gateway helper was found in 0.25.0.
  Some trials used that version's `makeLive`; others followed the public
  PocketIC Rust client's HTTP gateway setup. A single packaged browser
  starter can use the tested helper and show the raw agent calls, with the
  browser responsible for encoding, signing and decoding. Keep the existing
  host install and KEEP support in the app testing recipe.
- A test advancing canister time for expiry had to advance certified time
  and align the Chromium clock so signed ingress stayed valid. That was
  observed in the bookings replay. Nix browser loader and Crashpad issues
  recovered by selecting a working host Chrome executable.
- Compare resolved method schemas and limits when checking shared contracts.
  A new method can renumber anonymous type references without changing
  shared method bytes. The browser trials preserved original-client evidence
  for the shared behavior they changed.
- `cdk-rsx tool inspect` and `tool check-wire` worked against the real room
  desk artifact. `tool --help` documented argument forwarding, while the
  subcommand list appeared through the forwarded usage error. The registry
  trial also reproduced `tool wire-runtime-js --help` writing into a directory
  named `--help`. The follow-up shares one command list between the wrapper and
  the Wasm tool and exits before processing help as an output path. The native
  CLI and Wasm suites passed, including a regression test that checks both help
  routes leave an empty working directory intact.

Each trial's `README-react.md` gives tested replay commands. Its
`notes-react.md` records generated file identities, browser and package
versions, outcomes and workarounds. The tests use demo identities on a
local gateway with the same SDK and compiler.

## Fresh public-package CLI trials

| App and agent | Released CLI paths | Installed outcome |
| --- | --- | --- |
| Repair Desk, Sol 6.2 | `skills sync` for Codex and Claude, `build` on both targets, `verify` on both manifests | Independent fresh wasm32 and wasm64 installs matched generated-client assertions for 24 repairs across two properties, including role restrictions, contractor removal and a 20-row page with continuation. The two build receipts recorded the same 38 app inputs and their Wire descriptors matched byte for byte. |
| Release Registry, Sol 6.2 | `wire manifest`, `tool check-wire`, `tool wire-runtime`, `tool wire-runtime-js`, and `tool wire-bindings --javascript` | Signed publication, public lookup, exact replay and refusals passed. Independent signing and file verification agreed with the on-canister verifier. A regenerated JS binding and an esbuild bundle exercised the real installed app, and the canonical, regenerated and standalone codecs matched byte for byte. |
| Alder Permit Desk, Astra 6.2 Max | `takt check`, `takt scaffold`, and `takt check-project` | Each replay passed 16 checks and made 390 generated Wire calls across two fresh installs. Both review orders, exact retry, a conflicting review, late evidence and automatic expiry passed. The ten-file directory had four in progress, three approved, two denied and one expired. The locked and offline replays produced identical Wasm and generated clients. |

Alder's scaffold preserved the authored decision operation byte for byte and
created the missing rules file. The agent registered the new module and
implemented its rules. The graph checker pointed to a broken edge and the
resulting reachability and terminal errors. The project checker mapped a Rust
`E0308` merge-result mismatch back to all three JSON branch result fields.
