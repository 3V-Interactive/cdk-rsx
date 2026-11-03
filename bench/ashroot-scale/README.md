# Ashroot schema scale bench

This fixture measures uncompressed linked/prepared Wasm and executable Code
bytes as an application grows to 100 typed tables. Gzip is excluded from the
capacity budget. `build.py` records exact factory/SDK source, compiler, flags,
schema axes, actual Wire method/type counts and section sizes. Failed canonical
preparation retains linked-image evidence; that image is not a deployable
capacity result. Runtime instruction qualification uses separate host workloads.

Every selected table has reachable insert, replace, upsert, remove, bounded batch,
point-read, primary-page and score-index paths. Runtime table IDs select narrow
typed operations. Common dispatch and result work stay outside generic table
functions. `inspect` digests every actual row field; `indexes(table)` returns
entry counts and ordered digests for every ordinary and reverse index, bounded
to 4096 entries per index. The native tests independently derive and sort expected
entries from owned protocol records rather than invoking library projections.

Select exactly one table feature (`tables0`, `tables1`, `tables10`, `tables25`,
`tables50`, `tables100`) and one base index feature (`indexes0`, `indexes4`,
`indexes8`). `relations` adds a reverse foreign index per valid relation, beyond
the base index count. `repeated` shares one Rust row type; its absence declares
distinct row types cycling through six portable shapes. `hylix` and `minima`
select the engine; omit both for Nyxus. The empty database is an intercept
control. All engines retain the same logical workload.

Four base indexes cover descending score, unique name, country and composite
country/score. Eight adds sparse score, unique external ID, flag/country and
nested tuple keys. Rows use integer widths, bounded text, booleans and nested
tuples. They own no external resources. Resource-owning payloads remain covered
by the separate [structural overhead bench](../ashroot-overhead/README.md).

Relations form four-table groups. The first can reference its cascade child;
the other three reference the first with Cascade, Restrict and SetNull. Default
seeding leaves the backlink absent. Explicit updates create a two-node cascade
cycle to test deduplication and row/edge bounds. Partial groups never reference
omitted tables. `info` reports the exact ordinary/reverse index counts.

V2 adds `revision` to the first table and changes Restrict children to Cascade.
Its converter copies actual stored fields into the new record, reindexes all
remaining tables, and validates the complete target graph in one continuous
root upgrade. It introduces no continuation messages or migration lockout.
The native upgrade test mutates source fields independently of the row factory,
then checks all rows and indexes. Actual IC upgrade qualification must use fresh
V1/V2 images from this same source generation and target/environment.

The common schema axis has seven public methods and eight named Wire DTOs.
Optional `api10` or `api100` adds 10 or 100 distinct methods and two distinct
request/response DTOs per method. These methods perform a point read plus payload
roundtrip, cycling six nested Wire shapes. This isolates method/DTO costs from
table-count costs. Every method reaches private storage and exposes an owned
protocol row. Native checks exercise every handler, encode/decode every DTO,
reject oversized Vec/text payloads, and verify actual registry counts against
`info`. Stable memory types never become public protocol records.

`generate.py` owns generated Rust files; this is a benchmark generator, not an
Ashroot product authoring layer. `generate.py --check` detects stale output.
Use the pinned compiler and private Cargo targets. Freeze a complete source
generation before canonical builds. In particular, an earlier frozen V1 fixture
is separate evidence and is not this generation's upgrade source.

```sh
source tools/env.sh
export CARGO_HOME="$HOME/.cargo"
export CARGO_TARGET_DIR="$PWD/bench/tmp/scale-native"
export TMPDIR="$PWD/bench/tmp/scale-temp"
mkdir -p "$TMPDIR"
python3 bench/ashroot-scale/generate.py --check
# opt0 is a native semantic screen, not a performance measurement.
CARGO_PROFILE_TEST_OPT_LEVEL=0 cargo test --lib \
  --manifest-path bench/ashroot-scale/Cargo.toml \
  --features tables100,indexes4,relations,api100 --offline --locked
```

Select the complete Cargo registry cache used by your checkout. Keep separate
native and Wasm targets; reused compiler artifacts can retain another source
root's proc-macro paths.

Build a fresh size cell with `build.py --engine nyxus --tables 100 --indexes 4
--relations on --public-api 0 --versions v1 --output
bench/ashroot-scale/tmp/size-100 --target-dir <exclusive-wasm-target>`.
`--public-api 10` or `100` selects the independent public-interface axis.

Aggregate explicit completed receipts with `report.py --matrix
bench/ashroot-scale/tmp/size-100/matrix.json --output
bench/ashroot-scale/tmp/size-report`. Repeat `--matrix` to add cells. The report
verifies canonical artifact hashes and actual section sizes, then emits JSON,
Markdown and CSV. Raw preparation failures remain visibly separate from prepared
modules. Table marginals require identical protocol, engine, index settings and
source generation; changing public DTOs cannot become a claimed table cost.

An unrun matrix cell is not a capacity, engine or migration claim. Normal
application ownership and authoring rules remain in
[Ashroot's conventions](../../ashroot/docs/convention.md).
