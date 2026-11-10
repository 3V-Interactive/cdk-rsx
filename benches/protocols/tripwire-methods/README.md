# Tripwire method population

This fixture measures a real compiled API with zero, one, ten, or one hundred
public update methods. Select no feature, `methods-1`, `methods-10`, or
`methods-100`. The latter features include the smaller populations. There are no
extra public layout or measurement endpoints.

`build.rs` generates the same declaration prefix for each population and asserts
that all one hundred ordered request carriers differ, ignoring names. Requests
have one through ten required fields: u8/u16/u32/u64/u128/i64, bool, inline byte
arrays, bounded Bytes and bounded Text. Scalar widths, inline lengths, bounds,
field counts and declaration order vary. Each handler consumes every field into
one deterministic FNV-1a checksum; text includes UTF-8 and byte payloads may be
empty. Native byte sources borrow selected byte fields when available. IC
sources fetch each selected payload into bounded stack scratch.

Each method builds its own small generated reply. Six patterns cover fixed
scalars/arrays, text, bytes, two variable fields, signed values and u128. Even
numbered methods call `encode_into` with a fixed stack workspace; odd numbered
methods call `encode`. Both send only the returned exact frame. Generated source
stays in Cargo OUT_DIR. Change the checked-in generator, never its emitted Rust.
Canonical source receipts include the generator SHA-256; each measurement also
records that checksum explicitly. The empty typed Store root owns only unit memory and
adds no application state or storage algorithm.

The fixture uses the common getter and Args builder API. It contains no header
constant alias or old decoder. It can therefore be compiled unchanged on the
pre-compact SDK for an isolated size control. Its host client accepts only the
compact metadata format; this is not a live protocol compatibility test.

Build through the canonical SDK builder with a sole Cargo target owner:

```sh
python3 cdk-rsx/ver1/tools/build-app.py \
  --manifest-path benches/protocols/tripwire-methods/Cargo.toml \
  --features methods-100 --name tripwire_methods \
  --out-dir /absolute/fresh/artifacts --locked --offline
cargo run --manifest-path benches/protocols/tripwire-methods/Cargo.toml \
  --release --features methods-100 --bin layout --locked --offline > layout.json
```

Native tests check actual generated compact bytes, encode/encode_into equality,
a mixed-width golden checksum and borrowed byte ranges. The native layout helper
exports the generated descriptors without adding a canister endpoint. Run host
oracles with `node --test benches/protocols/tripwire-methods/oracles.test.mjs` and
the shared codec tests in `../tripwire-codec.test.mjs`.

`run.mjs sizes` takes `--inputs inputs.json`, `--out FRESH_DIRECTORY`,
`--wasm-objdump PATH` and `--wasm2wat PATH`. Inputs are records with `label`,
`manifest`, `layout`, and `sdkCommit`. It verifies canonical source archives and
outputs, compares logical ordered request/reply carriers between SDK controls,
and uses pinned official WABT 1.0.36 output for Code payload bytes, function body
counts and named custom section payloads. Whole raw/prepared bytes, gzip level9
bytes and all section framing bytes are reported separately. Complete official
WAT is retained for each hundred-method image. No handwritten Wasm parser runs.

`run.mjs smoke` takes `--manifest`, `--layout`, `--sdk-commit`, `--pocket-ic`,
`--label`, and `--out FRESH_DIRECTORY`. It verifies all one hundred requests and
complete replies on actual wasm64 IC, then captures eight full physical updates
for each of seven representative APIs, with varying inputs. Captures include
SDK entry, argument reads, all-field checksum, generated reply encoding, cleanup
and page charges. Discarded attempts remain counted. Host encoding, validation,
and one excluded startup call stay outside recorded updates. These are method
population probes, not application performance claims.

A required bool followed by a required u64 carries nine bytes even when the bool
is false. An explicit `{kind:u8,payload:Bytes<8>}` record carries one byte for an
empty selection and nine when its eight-byte value is present. A native golden
example shows those exact sizes. The application must define and validate the
kind/payload relationship. This is an explicit record convention; the macro
does not provide an automatic Option or enum codec. The hundred-method size
population uses required records, and does not label empty fixed value slots as
an optimized variant representation.
