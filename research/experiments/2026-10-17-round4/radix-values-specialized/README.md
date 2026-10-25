# Compile-time Radix terminal projection

This is one narrow refinement of the first keyless-values candidate. The full
patch applies to `c2ae4fa`; `refinement.patch` isolates the change from the
reviewed `c5cb01e2` candidate. The binding and test files are byte-identical to
that first candidate. No persistent layout or public API changes.

Exact candidate `ec1ce5ab26b8e43154040217228aaf89778e81d37080be116769cf37059e2f7f`
passed source review. The frozen manifest records its earlier pre-review state;
the subsequent standalone measurements are recorded below.

The first screen, `034452` against `032600`, showed the intended value-stream
gain but small regressions for keys and pairs. At 100,000 entries, full values
save 98,499,998 instructions, keys add 6,899,998 and pair traversal adds
4,499,994, with the same absolute deltas in both placements. That pattern
points to per-element traversal/code generation rather than a stable-specific
mapping penalty. It is not an instruction-by-instruction attribution.

The frozen retained Wasms confirm a changed call shape. Their hashes match
the runs' artifact manifests; selected `wasm-objdump` output and hashes are in
[`codegen/summary.json`](codegen/summary.json).

| Generated path | Baseline | First keyless candidate |
| --- | --- | --- |
| Keys digest | Calls terminal helper directly | Calls a separate `try_next_key`, which calls terminal helper |
| `next_admitted` body | 279 bytes | 389 bytes; key allocation calls moved here |
| Terminal helper body | 925 bytes | 879 bytes; returns payload only |

Those are static body sizes and call relationships, not metered costs. Moving
the clone across the terminal-helper boundary changed both return handling
and inlining decisions. The follow-up restores the original location and
return shape for key-bearing results instead of adding broad inlining hints.

The private terminal helper has a `const WITH_KEY: bool` parameter. The `true`
specialization clones the working key at the original terminal location and
returns the original `(Vec<u8>, ValueRef)` tuple. Entries and keys use that
specialization and their original mapping shape. The `false` specialization
returns `Vec::new()` with the payload reference; the value path discards that
empty descriptor and decodes the payload. The empty vector allocates nothing.
This is a compile-time internal choice, with no runtime option or new iterator
framework. The compiled Wasm still needs inspection and measurement to confirm
the desired result.

Bounds, pruning, the cursor's working key, admission/revision checks, exact
payload decoding and error fusion are unchanged from the first reviewed
candidate. Its tests already cover both projections, mixed continuation,
empty/binary/long keys, prefix/range bounds, excluded unreadable values, alias
invalidation, reopen and both placements. They are retained unchanged.

The standalone gate uses the same native checks and complete 306-case ordinary
Radix screen. The original frozen candidate and its result remain evidence of
the initial tradeoff. The follow-up must keep the value gain and resolve the
key/pair regression without new material costs; combined qualification remains
a separate gate.

The subsequent `035920` screen passed 44 native executions and all 306 measured
cases: 18 improve, 288 match and none regress. Key/pair controls match the
baseline. The archived retained Wasm is
`750a481f8522458eb33514147eef511fd7f8209aed45cd7099790774b0c4c2a4`.
Its key-bearing terminal helper is again 925 bytes, `next_admitted` is again
279 bytes and the keys digest is again 641 bytes; the extra `try_next_key`
function is gone. This confirms the intended code shape alongside the actual
matched measurements. The candidate is provisionally selected for combined
qualification with inline values and the independently selected Store changes.
