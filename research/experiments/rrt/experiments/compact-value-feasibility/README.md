# Exact native-payload storage: compiler-only probe

This is not an SDK implementation. It tests whether the pinned Rust compiler can
hide exact-sized payload storage behind a generic `T: Native` interface. The
stand-in Native trait and Cell handle deliberately contain no persistence,
reference tracking, validation or actual fallback allocation.

`helper.rs` is the initial single-crate size test. `library.rs` moves the private
storage projection and generic methods into a separate library. `consumer.rs`
has no unstable feature attributes and no extra generic bounds. Its normal
generic functions construct and copy both representations, including a Data type
that is not Copy but has a Copy slot. A command-line feature injection tests the
consumer-side compiler requirement without changing that source.

From the repository root:

```sh
source ver1/tools/env.sh
python3 rrt/research/experiments/compact-value-feasibility/run.py
```

The script expects and records two compile failures: the ordinary consumer hits
an internal compiler error; selecting only the older trait solver produces a
normalization overflow. Enabling `generic_const_exprs` in the consumer compiles
and passes the layout/roundtrip assertions. This feature also makes the pinned
compiler select its older trait solver. The feature cannot currently be confined
to the helper library.

See [the report](../../compact-value-feasibility-2026-10-19.md) for evidence and
the reason this remains an unselected mechanism. None of these files replaces
the production ValueSlot or its existing tests.
