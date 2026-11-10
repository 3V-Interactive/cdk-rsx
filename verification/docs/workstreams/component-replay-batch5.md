# Fifth-batch component replay

All 24 component phases completed successfully on 5 November 2026 at factory
`6020b7b61366e7dfcdf27cf57be2aa41e4b74ecc`, with unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Creusot used owner-built immutable
tool `6jsb7a72jzazhdgzpil4sh0w75lk8a70`; Kani and Verus retained their separate
pinned installations and admission checks. Each checkout owned its mutable
compiler/solver caches and fresh output directories. The replay driver checked
both repositories' exact revisions and clean status before and after every phase.

This note is an independent read-only audit of the completed status manifest,
replay driver, phase logs and relevant runner scopes. No checker, proof, SDK or
runtime source was changed, and this audit ran no compiler or solver. Counts
below are observed scoped results, not acceptance constants or a percentage of
allocator correctness. A successful negative phase means its designated fault
was rejected; it does not mean the deliberately false assertion was proved.

## Completed component phases

Every phase named below exited zero through its runner's complete admission gate.
Native harness counts and deductive goals/leaves use different units. Repeated
bridge producers are not added together as unique coverage.

| Phase names | Positive result and scope | Required negative results |
| --- | --- | --- |
| `native-geometry`, `native-pointer-fit`, `native-negative` | Four allocation-geometry harnesses and one native pointer/header recovery harness pass. | One exact-stride counterexample. |
| `native-buddy-step`, `native-buddy-split`, `native-buddy-split-negative`, `native-buddy-coalesce-witness`, `native-buddy-coalesce-negative` | One exhausted-provider branch, two actual split-fragment harnesses and one seven-level coalescing witness pass. | Acquired-cell-stays-free and consumed-buddy-stays-free assertions each fail only as designated. |
| `native-slab-links`, `native-slab-links-negative`, `native-slab-slots`, `native-slab-slots-negative` | Six local list harnesses cover both heap policies; two ordinary-Heap class-zero slot harnesses cover bump and one-free-cell reuse in a 28-slot span. | Old-head predecessor and false following-bump-slot assertions reject. |
| `physical` | Four selected-body/oracle harnesses check raw byte/word reads, writes and frames in owned 24-byte native objects. | One deliberately wrong-endian assertion rejects. |
| `platform-native` | Eight native harnesses check provider/count arithmetic, both profile contexts, fixed Vec bounds and empty/overflow branches. | The claim that successful growth must increase the count rejects. These are native count-model checks, not Wasm execution. |
| `stable-direct`, `stable-direct-negative`, `stable-adapter`, `stable-adapter-negative` | Two full-domain capacity harnesses and two actual adapter count/growth harnesses pass. | The claims that failed growth supplies the requested cached capacity and that a lease error rolls back physical growth reject separately. |
| `stable-bytes` | Six harnesses check full-domain scalar bounds/operand bits and actual read/write effects over a 16-byte stable image and eight-byte caller window. | One false changed-neighbor assertion rejects. |
| `target-configs` | Three native width/configuration harnesses pass. Default and page-profile configurations compile for native64 and Wasm32; the native64 header witness executes. | The lossless high-word narrowing assertion rejects, and seven malformed native configurations fail their designated const assertion. No actual Wasm32 execution or Wasm64 compilation occurred in this replay. |
| `allocator-all` | Strictly erased scalar helpers and the actual coalescing-loop fragment/owning clients pass 14 reports, 73 independently printed goals and 187 closed leaves. Each logical invocation refreshes 11 native producer harnesses and four designated native negatives. | Both erased-body changes, false scalar result, false coalescing frame and wrong numeric-model mapping reject. |
| `global-bins` | Six actual bin harnesses and three live-count/history harnesses pass; the separate conditional global representation model verifies 23 obligations. | Two heap-policy bin negatives, one double-decrement negative, and model duplicate-membership/wrong-bin negatives reject. Each model negative retains 23 verified obligations and exactly one error. |
| `buddy-partition` | Five actual iteration/geometry harnesses pass; a separate conditional partition-history model verifies 17 obligations, including recursive termination. | The native wrong-buddy assertion and model reserved-alias assertion reject. The model negative retains 17 verified obligations and exactly one error. |
| `provider-resource` | The native byte-resource producer passes seven reports, 32 goals and 32 closed leaves, including the selected native page-count body and explicit owned byte-loan witnesses. | A false byte frame leaves exactly one designated goal open, with 41 closed leaves; changed erasure and overlapping-loan controls reject at compilation. |

The allocator phase refreshes its numeric, bitmap and iteration producers for
the positive run and each of the three logical controls. Its two erasure controls
stop at their designated compiler rejection. The wrong numeric-model control
proves only its selected model file and requires the designated open main leaf;
the scalar-result and frame controls validate the complete report population.
Those repetitions establish fresh handoffs, not additional distinct algorithms.

The [allocator refinement](allocator-refinement.md),
[global bins](global-bins.md) and [partition model](buddy-induction.md) retain
their explicit correspondence and ownership premises. Neither the separate
Verus histories nor a native header/window fixture proves complete production
allocation/release histories, live payload ownership, PageSource admission or
arbitrary heap representation. Stable capacity and finite-window byte effects
remain separate from actual VM effects and Hylix/Minima correctness.

## Separate native zero-body qualification

The core checkout also completed `provider_zero.py all` at the same frozen
source/tool identities. Its positive selected native zero-body suite passes
three reports, 11 goals and 11 closed leaves. The false-frame semantic control
retains the same three reports/11 goals, closes 23 leaves and leaves exactly its
one designated goal open. The altered fill-value body fails strict erasure.
These two controls pass separately from the 24-phase component manifest.

This qualifies the actual selected native zero body under its bounds/frames and
the explicit trusted Copy-slice-fill contract. It does not prove a compiled
memset, moving Vec growth, built-in Wasm backing admission or the page-pool
initializer. See the [initialization handoff](initialization-handoff.md) for the
separate resource and physical-provider boundary.

## Fresh target and core limits

The fresh target summary explicitly records `executedWasm32=false` and
`compiledWasm64=false`. It ran native64 header observations and native/Wasm32
const compilation for both configuration features. Earlier PocketIC Wasm32
execution and Wasm64 compilation in the [target workstream](targets-config.md)
retain their historical source identities; neither is a fresh result of these
24 phases. The native width/count models do not supply a general Wasm ABI,
saved-format or VM refinement theorem.

The separate full page-pool attempt independently inventories 179 checked files
and 655 goals, but **is not qualified**: `vc_initialize_proof_B` closes 361 of
362 leaves and leaves one initializer leaf unproved. That attempt exits through
the failure gate. A repair and fresh complete core/control replay were required;
the successful component and zero-body phases did not turn that failure into a
whole-core pass. The subsequent `29d92b04` full positive and final controls
qualify separately in the [parallel report](../../../research/verification/qualifications/batches1-5.md), retaining that
later source identity.

The current whole-crate goal gate was active in the affected successful Creusot
component phases. Its separate classification of 20 original-derived files
containing 25 goals remains explicitly **unproved**; these are not extra closed
component goals. The full core inventory contains that classification as well,
but that attempt's initializer failure prevented core qualification. Existing source,
staged-file, complete report/diagnostic, installed-tool and cross-verifier
producer checks remain part of each component's admission.

Generated logs, translations, binaries and receipts remain ignored run output.
This authored summary preserves the frozen source identity and does not qualify
later source changes or add a runtime/performance claim.
