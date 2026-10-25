# Derivation and scope

This is a derived report of completed actual-Main measurements. It does not
produce a new performance qualification or change product/source documentation. Everything
written for this task stays in this ignored directory.

The measured product is actual Main `c5c905dc2b3b7da6b9888336bd084d38c244cad3`,
compared with `614c714fa372e48132ecf85006ccd43f056f3110`. Canonical build
receipts record HEAD `904f811d1ee35693267eb85229d629210eb165ab` with the frozen
compiled product sources; source/build proofs bind them to c5c905dc. The CSV records each row's exact Wasm hash; the JSON also pins manifests. The earlier
[c865 qualification](../qualification/all-functions.csv) remains frozen separately.

The original
[qualification](qualification-final.json)
pins the exact
[all-functions CSV](all-functions.csv)
(its exact SHA-256 is in `minima-costs.json` and `minima-costs-validation.json`).
The CSV has 426 existing cases, 156 default write cases and eight Slot cases.
Four scalar Slot cases overlap; shared labels also occur in distinct core and
batch fixtures. Identity is `(cohort, lane, label)`, never the label alone.

The offline renderer performs only offline validation and rendering:

- Checks all 590 case identities and both sides' exact means against pinned
  original raw result files and audited comparisons. That is 1,180 raw rows.
- Checks the 32 saved body replies where collected, write execution groups,
  sample denominators, complete instructions, heap fees, accessed/dirty regions,
  discarded/committed attempt metrics, and write work/reservations.
- Imports the pure fixture case generators to verify family/kind/mode/count
  metadata. Every fixture source consulted for semantics must match the compiled
  source or executed host hash in the frozen audit.
- Retains every complete-instruction increase and the exact heap-fee comparison
  counts. It checks the complete paired profile ledgers and zero observer delta,
  preserving all partial physical-stack and runtime-origin attribution limits.
- Validates the capacity CSV identity without using capacity bytes as an
  instruction or live-allocation measure.

No build, benchmark, install, canister call or repeated behavioral qualification
was run. `minima-costs-validation.json` and the JSON report record each consulted file's
size/hash. The original audit/raw files are read and remain unchanged.

`minima-costs.csv` and `minima-costs.json` contain 52 selected rows:
one query/progress workload and one complete 32-input lifecycle per family.
`minima-write32-alternatives.csv` contains every 32-input write-fixture alternative,
including the graph's distinct star pattern. Within equivalent scalar/grouped
lifecycles the representative is the lower current complete mean; this does not
establish significance for small differences or the best mode at other sizes.
Graphs select the path pattern explicitly. `minima-fixture-metadata.json` preserves
the pure generators' output.

The accepted c865 source is a second explicit reference: all 590 incremental
rows are reconciled exactly against both qualified matrices. Its seven
complete-instruction increases each add 80k heap-page instructions and remain
visible in the report and JSON. No c865 artifact is relabeled as c5.

All numerical metric strings preserve exact integers or rational fractions;
use `fractions.Fraction`. Markdown costs round to 0.1k / 0.001M / 0.001B and
percentages to two decimals, with four decimals for the small regressions.
No no-op subtraction or pooled performance mean is used. Blank/uncollected
metrics are not converted to zero. All displayed reads execute as updates;
there is no measurement of true-query dirty charges here.

The 32-input lifecycle figure includes input generation, all named mutations,
verification, scalar-reference construction where used, and retirement. It is
not one insert's price and dividing it by 32 does not isolate that insert.
Frozen replacements perform two complete builds; sketches and graph/Rateless
rows execute different logical work. Read and write fixture geometries also
differ; the table and exact configuration fields make those limits explicit.

For selection advice and full API contracts, consult the existing
[collection index](../../../benchmarks/minima/collections-2026-10-22.md),
[Minima guide](../../../../docs/minima.md) and
[collection API](../../../../ver1/crates/cdk-rsx-collections-minima/README.md).
Their earlier instruction snapshots retain their original source attribution.

The offline derivation was run against the finalized original capture files;
the companion validation record pins their exact hashes. Later product changes
need their own complete matched evidence before replacing this snapshot.

Original capture paths inside machine receipts identify the measured source;
they do not promise those ignored work directories exist in another checkout.
