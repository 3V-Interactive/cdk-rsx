# Bulk table clear from compiled integrity facts

The frozen baseline exposes a substantial shared-path cost. With only the
four-index table populated, Hylix `clear_table` at 1,024 rows costs 123,174,475
finished instructions; `clear_all` costs 9,643,871. Minima is 18,933,090 versus
2,193,306. These are different public operations, so the numbers establish a
hotspot, not an already qualified optimization ratio. The corrected direct
control uses bulk table reset only when its statically known contract permits it.

The Ashroot fast path needs two independent compile-time facts:

- No table/index in the complete database targets this table. Self-relations,
  Cascade, Restrict and SetNull each exclude the bulk path.
- Every definition certifies that clearing its storage has the same observable
  result as deleting every valid stored row through ordinary deltas, and that
  deletion preparation cannot reject such a row. Built-in ordered/unique/
  descending/foreign definitions satisfy this; custom definitions default false.

The second fact matters: TARGET=None alone does not prove a custom deletion
constraint or auxiliary query state can be bypassed. Add one conservative
capability to the existing unsafe Definition contract, fold it across the sealed
index list in const evaluation, and retain the existing path otherwise. An
opting-in custom author must capture its complete promise/implementation in its
policy. This adds no runtime schema registry, row scan or stored flag.

With both facts, read the stored primary count, preserve health/resource access
and reject work limits before mutation. Positive limits must admit the exact
existing logical planning charge: N distinct roots/rows and
`N * 2 * size_of::<RowId<Key>>()` bytes, with overflow checks. Zero rows, edges
or bytes retain their current refusal, including an empty table. No edges are
examined, but the existing positive edge-budget requirement is preserved.
An empty admitted table can return zero without replacing its owners.

After admission, begin the mutation gate, invoke the existing private primary
and index clear operations, retire actual owners, and finish. Every failure
after begin traps. Outgoing references disappear with their own reverse entries;
parents are not deleted. Actual Minima collection/owner validation and Hylix
retirement remain in the existing adapters. No persistent progress, message
continuation, overlays, saved node pointers or rollback journal is introduced.

Qualification must cover exact-bound and short-bound refusal, both primary and
index emptiness, writable reuse, non-Clone/owning retirement, outgoing FKs,
incoming/self-relation fallback, and custom refusal/query-state fallback. Include
the existing full independent corpus and actual IC rollback/upgrade gates.
