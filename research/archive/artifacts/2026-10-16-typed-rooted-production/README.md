# Rooted typed-object implementation evidence

Completed 16 October 2026. This archive records the replacement format-7 Store
implementation, complete root/lifecycle qualification, matched benchmarks and
independent reviews. It is evidence, not a supported old runtime.

- `before/` and `before-sha256.json`: format-6 production source, actual Wasm,
  qualification and benchmark results frozen before implementation.
- `source-frozen.json` / `source-frozen.tar.gz`: first 333-file candidate used by
  the dedicated module-fields benchmark. These remain immutable.
- `final-source.json` / `final-source.tar.gz`: final 333-file source, differing
  only in Shop's banner setter using the generated field API. The complete app
  suite was rebuilt and rerun after that cleanup.
- [Qualification](qualification.md): native/static/real-IC guarantees and limits.
- `initial-qualification/`: initial app pass before the Shop authoring cleanup.
- `final/`: completed native/static/app/IC logs, exact Wasm artifact archives,
  raw Map/control and collection cohorts, native access trace, and executed
  server/harness hashes. `final-sha256.json` hashes these final records.
- [Module fields](module-fields/results.md): 180 verified baseline/final samples
  through opaque child memory and injected services; complete root scope costs.
- [Matched mo:fast](matched-mofast/README.md): 432 verified new observations using
  unchanged Motoko controls and the current RSX Map/Deque artifacts, including
  explicit harness-correction provenance.
- [Nested invalid layouts](nested-invalid-object/): four permanent unused-root
  compile fixtures reject malformed object alignment through collection handles.
- [Pruning diagnostic](prune-diagnostic/README.md): isolated explanation of the
  retained 10k AppendLog regression; native access addresses support a locality
  inference, not direct IC page-fault attribution.

The [dated report](../../../bench-2026-10-16-173800.md) compares measured results.
Independent reviews cover implementation semantics, benchmark equivalence,
source/artifact provenance and limitations.
