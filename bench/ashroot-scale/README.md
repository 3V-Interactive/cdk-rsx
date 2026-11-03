# Ashroot schema scale bench

This fixture measures uncompressed prepared Wasm and executable Code bytes as
an application grows from one to 100 typed tables. Gzip is excluded from the
capacity budget. Root's canonical build/report tools record exact SDK/factory
source, compiler, flags, schema axes, uncompressed bytes and instruction results.

The initial V1 fixture has independent CRUD/batch/read entry paths for every
selected table. Runtime table IDs select small typed operation calls. Common
protocol dispatch and bookkeeping are outside generic table functions; the old
large operation switch is not repeated once per table. Inspect returns a digest
of every actual row field; primary pages expose records and the score index can
be paged independently. No fake table count or unused table declarations are
accepted as a measured scale point.

Select exactly one of `tables0`, `tables1`, `tables10`, `tables25`, `tables50`,
`tables100`, and one of `indexes0`, `indexes4`, `indexes8`. `relations` adds a
reverse foreign index per valid declared relation in addition to the base index
count. `repeated` shares a single Rust row type; its absence uses 100 distinct
row types, cycling through six portable domain shapes. `hylix` and `minima`
select optional backends; absence selects Nyxus. All must retain the same logical
fixture semantics. The empty database is only an intercept control.

Rows combine integer widths, bounded text, booleans and nested tuples. They own
no external resources and work on all three backends. Resource-owning application
payloads remain covered by the separate structural-overhead bench; this fixture
does not silently substitute ordinary heap objects for durable storage.

Relations form four-table groups. The first table can point back to the cascade
child, and the other three refer to the first with Cascade, Restrict and SetNull.
Default seeding leaves the backlink absent; explicit parent updates create a
cycle to test bounded deletion and deduplication. A partial final group never
references an omitted table. The exact relation count is exposed through info.

`generate.py` deterministically owns generated Rust files. It is a benchmark
fixture generator, not a product schema generator. `generate.py --check` detects
stale output. Use the pinned compiler and private, single-owner Cargo targets.
Freeze a source generation before canonical builds. Upgrade versions must use the
same target/environment; debug remap paths affect compiler admission identity.

V2 field/relationship conversion and full calibration are added after the first
100-table V1 image has produced its size result. An unrun cell is not a capacity
or migration claim. Normal application authoring and private memory conventions
remain in [Ashroot](../../ashroot/docs/convention.md).
