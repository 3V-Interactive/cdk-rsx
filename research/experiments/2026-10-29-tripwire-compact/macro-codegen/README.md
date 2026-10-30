# Compact Tripwire macro/codegen experiment

These independent experiments start from SDK `4847007fcd6bd95c41b98a179f3affe77cf065d4`.
Their source is frozen in the `macro-sdk` worktree. They change neither the wire
layout nor scalar domains. The combined cold-executor candidate was later
[rejected after runtime qualification](../reviews/final-candidate-rejection.json);
the independent hygiene and cold-rejection changes were retained in the
[Stage C selection](../../2026-10-29-tripwire-message-bytes/README.md).
The development notes below describe these frozen candidates. Stage B continues
to use exact SDK `4847007`.

| Candidate | Commit | Change and evidence |
| --- | --- | --- |
| Shared writer | `f8c256396ade397d1ae4df78d290c2a23ac936d0` | Share output writing after sizing; add variable-input exact-byte coverage. [Receipt](candidate-2.json), [patch](candidate-2-shared-writer.patch). |
| Cold rejection | `3e7d327775f7e62a329dfebc883a56aab2905b8c` | Share the existing rejection formatting/trap path, preserving its exact text. [Receipt](candidate-3.json), [patch](candidate-3-cold-rejection.patch). |
| Cold executor initialization | `489b69a9f55d4309a3bf7fe641d2a0dfce21769d` | Outline the same `Control::new()` write followed by the same initialized-flag publication. [Receipt](candidate-4.json), [patch](candidate-4-cold-executor-initialization.patch). |

Each commit applies independently to `4847007`; choose only selected hashes with
`git cherry-pick <hash>`. For combinations, use table order. These checks used
temporary external Git indexes without changing frozen source or its real index:
[independent selection checks](independent-selection.json).

The first experiment, safe append-based owned encoding, was rejected during
source investigation. It removed zeroing but expanded the representative native
owned encoder from 45 to 192 LLVM instructions and 5 to 29 branches, retaining
seven Vec growth calls. These are static native IR observations, not IC charges
or Wasm measurements. Reusable encoding stayed unchanged. The tested experiment
passed 50 native tests and 8 doctests before its implementation was reverted;
its patch and IR remain as evidence. See the [rejection receipt](candidate-1-rejected.json),
[IR comparison](native-ir-summary.json) and [patch](candidate-1-safe-append.patch).
The baseline already eliminated repeated sizing and fixed-area zeroing for the
representative reusable-buffer probe. [Existing 20-method WABT inspection](existing-20methods-inspection.json)
identified repeated cold rejection and executor initialization code; it motivated
the later candidates without establishing their benefit.

The [source-only review](source-only-review.json) found a pre-existing primitive-name
resolution bug; its separate [hygiene fix](hygiene-fix.json) is commit `1c6e618`,
with [patch](primitive-hygiene.patch). Caller aliases could previously alter an
emitted type without changing its compiled wire kind. Canonical primitive paths
fix that without runtime checks. Combined source `5c9a67f` contains the hygiene
fix plus cold rejection/initialization, excluding shared writer `f8`. The original
matrix inputs remain frozen. Positional/source/lifetime review found no other
issue; its exact semantics remain:

- Total-size and fixed-area truncation checks precede copying or subtraction;
  a zero-byte fixed area performs no source copy.
- The final variable end is `source.len() - FIXED_LEN`; nested records require
  exact child spans. Scalar-only and empty records deliberately leave admitted
  trailing bytes unselected. Empty records canonically encode as zero bytes.
- A getter validates only its adjacent boundaries and selected bound. This
  proves range arithmetic safe even on wasm32; no global interval scan is promised.
- Bool checks remain lazy, UTF-8 is checked only when text is fetched, and source
  bounds, scoped lifetimes and final-allocation publication checks are unchanged.
- Every declared scalar is transmitted at its full width. Empty Bytes/Text add
  no payload bytes, although necessary directory boundaries remain. There is
  no automatic Option/enum support, schema prefix or runtime schema match.

All selections need the 100-method exact-byte, all-method/error, instruction,
Wasm size/WAT and KEEP checks. Shared-writer native gates cover Tripwire/derive
and the facade; cold rejection also needs export-macro tests and exact malformed
input rejection text. The executor candidate additionally needs actual IC
startup/callback/recovery checks and the final Heavy RRT regression if selected.
The fixture owner completed the original `489` native gates successfully:
[core/macros/executor tests](native-candidates-tests.log),
[facade tests](native-facade-tests.log), [facade doctests](native-facade-doctests.log).
Final combined source `5c9a67f` passed 85 native tests and 23 doctests, including
both primitive-shadowing regressions; source checksums stayed unchanged and no
compatibility aliases/waivers were added. See its [native summary](hygiene-native/summary.json).
Its final 100-method/Heavy selection is recorded in the
[rejection receipt](../reviews/final-candidate-rejection.json).
The original `f8` 100-method row grew by 337 bytes and is excluded from selection;
other size/cost results remain owned by the complete fixture reports.

The [future enum/Option view note](future-optional-views.txt) recommends real tagged
variants and conditional value spans, with no sentinel fields. It is design
advice only and introduces no format or API during these A/B runs.
