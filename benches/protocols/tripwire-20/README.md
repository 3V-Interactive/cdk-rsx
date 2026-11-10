# Twenty-case protocol comparison

[CONTRACT.md](CONTRACT.md) fixes the exact logical work and measurement scope.
The build owner pins the SDK source in each canonical artifact receipt.
The three separately built images expose the same twenty updates, with Wire,
SDK Candid 0.10.38 (optimized cache), or Tripwire. An otherwise identical empty
feature build supplies the Wasm size control. This is a benchmark fixture, not a
production protocol recommendation.

The build owner prepares each image through the canonical SDK builder and runs
the native layout helper with the Tripwire feature to capture `layout.json`.
Use fresh immutable artifact directories. The runner checks canonical output
hashes and archived source receipts; it performs no implicit compilation.
The empty feature image and WABT section inspection are optional: supply
`--empty` for the existing size comparison, or omit it for instruction runs.

```sh
node benches/protocols/tripwire-20/run.mjs \
  --tripwire /absolute/artifacts/tripwire \
  --wire /absolute/artifacts/wire \
  --candid /absolute/artifacts/candid \
  --empty /absolute/artifacts/empty \
  --layout /absolute/artifacts/layout.json \
  --pocket-ic /absolute/pinned/pocket-ic \
  --out /absolute/fresh/results
```

Each artifact argument accepts a canonical artifact directory, manifest, or
prepared Wasm path. The host Candid package is pinned to `@dfinity/candid 3.4.3`.
Wire serialization uses the official runtime exported with the selected Wire
artifact. Tripwire serialization uses the actual native generated descriptors;
its host codec verifies the descriptor/schema hash before constructing bytes.
The row cases use `List<Row,4096>` and parent `RowsReqArgs` directly. Native
descriptor collection supplies child schemas to the same generic host codec.
Other blob fields remain intentionally opaque bytes. Historical reports retain
their original source and API; the typed row cases need fresh qualification.
Pure host checks can run as `node .../run.mjs --self-test --layout layout.json`.
These checks start no server and compile no Rust.

The runner owns and closes one pinned PocketIC server, using the existing
6a9a75 measurement helper and a short temporary RAM path under `/dev/shm/tw20`
(or an explicit `CDK_RSX_BENCH_TMPDIR`). It installs one canister per codec.
Exactly one startup update per codec is excluded. The first recorded suite pass
is labelled as a first suite pass: shared DTOs and codec caches may already be
warm. Steady samples are case-major blocks of eight physical calls to the same
API, rotating codec order per repetition. There are no unrecorded case warmups;
the first steady call can include a previous-API schema switch.

Every sample validates the complete logical response against an independent
host oracle. Requests vary numeric boundaries and record exact producer seeds;
large bytes/text are retained as SHA-256 and byte lengths, never megabyte JSON
arrays. Returned blobs are checked byte for byte. Raw trace captures and receipts
retain exact whole-call instructions, page charges and execution identities.
Observer queries and host encoding/validation are outside measured guest calls.
No body counters substitute for complete updates.

`rows.ndjson` retains every physical sample and payload digest. `result.json`
separates first-pass observations from steady mean/min/max and exact totals.
`artifacts.json` records the four raw/prepared uncompressed Wasm sizes and
source identities. Code-section payload bytes and function-body counts come from pinned official
WABT `wasm-objdump 1.0.36`; complete raw and prepared `-h` output is retained. `sources.json`, `startup.json`, `order.json`,
the copied `layout.json`, and per-call trace receipts preserve reproduction
inputs. A failed run retains completed rows and `failure.json` before closing
its own server.

`--row-matrix` keeps the guest protocols unchanged and uses the same loader,
codecs and trace harness. After one excluded startup call per codec, it records
all twenty smoke methods, then cases13/14 at 0, 1, 512, 1024 and 4096 rows.
Each count uses all nine numeric boundaries as nonces, with varied full-width
row words from the documented XOR recipe. All three codecs receive identical
words; Wire/Candid keep packed bytes and Tripwire uses typed records. This mode
records 330 physical updates and requires only the three codec artifacts,
`--layout` and `--out`. The default initial-suite/eight-steady schedule remains
unchanged. Whole-call instructions, page fees and cycle debit are reported;
these unchanged guest replies do not contain an isolated body counter.
