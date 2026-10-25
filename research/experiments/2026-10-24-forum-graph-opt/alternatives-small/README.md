# Rejected and unselected graph variants — Small

This report preserves three completed alternatives for the final source-selection record. **No Large run was performed for any of them.** Each uses the original app source, byte-identical to baseline `f0c3ba4f…`; none includes the later combined app/cache fixes. Status is a decision for this selection, not a universal claim about the mechanism.

All three recorded **exact** comparisons pass **107 primary rows, 1,667 logical samples, 2,147 physical calls and 21 lifecycle records per arm**; each fresh run passes 134 total rows. Every raw/business reply and counter, ordering/cursor, call denominator, PIN/settings, Wire contract and canonical build class matches. Initial Small fixture: **100 users, 16 categories, 200 topics, 2,000 posts, 6,000 likes**, plus graph/community fixtures. Ordinary rows warm once and use 16 samples; first transitions/multi-call scenarios retain their actual denominators.

| Alternative | Status | Frozen mechanism / canonical source | Wasm | Cheaper / tied / costlier | Complete 107-row evidence |
| --- | --- | --- | --- | ---: | --- |
| Native Lazy | Rejected for this selection | `a660df72` / `5f6e6198` | `79e75992…` | 19 / 52 / 36 | [CSV](native-lazy.csv) |
| Minima H1 | Unselected | `d45ac7e9` / `91e90bb5` | `ef46ab6f…` | 10 / 86 / 11 | [CSV](minima-h1.csv) |
| Minima H3 | Rejected for this selection | `0631f23a` / `d28f30a0` | `632e1dc5…` | 17 / 61 / 29 | [CSV](minima-h3.csv) |

[Input hashes and complete qualification scope](inputs.json) retain full source/Wasm identities, original comparator hashes, all population totals and capacity checkpoints. Each CSV preserves every operation name, exact instruction/fee totals and means, gains, ties and regressions. Costs below are whole instructions per sample, including fees; ordinary stable fees are unavailable separately, not zero. No sum of unrelated means is presented as throughput.

Frozen source diffs preserve the experiments independently of disposable
worktrees: [Lazy](native-lazy.patch), [H1](minima-h1.patch) and
[H3 over H1](minima-h3.patch). Apply these context-free patches only to their
recorded parent commits with `git apply --unidiff-zero`. They are reproduction
artifacts, not supported runtime alternatives.

**Native Lazy 79e7:** this includes the degree-adaptive NativeGraph base 42fd and adds vacant/materialized 2,000-row chunks; it does not isolate lazy storage against the old flat graph. Its Small first-follow growth rises **1,302,983→1,859,218 (+42.69%)**. Common APIs also rise: follow addition **+25.71%**, follow removal **+37.52%**, celebrity insertion/removal **+33.74%/+33.91%**, feed **+10.06%**, suggestions **+16.69%** and public profile **+19.04%**. Gains remain recorded, including idle-expiry first post **−399,941** and duplicate preflight **−130,000** instructions. Common-call penalties reject this variant for the current selection; its intended 300k-domain first-growth benefit was **not measured**, so no Large conclusion is drawn. A first changed edge materializes full 64,000-byte row payloads; chunks remain owned until graph drop. Small allocated heap/stable capacity ties baseline, which does not establish equal live space.

**Minima H1 ef46:** conservative relation/key bounds and root-depth tags admit bounded prefix reads while preserving shared slabs. Measured gains include related topics **−9,019.0625 (−0.63%)**, one-tag **−1,596.3125** and AND **−395.75** instructions/sample. Context rises **777.0625**, hub backlinks **656.875**, and private thread/inbox retain **+80,000/+10,000** measured heap-fee differences. First-follow growth and sampled heap/stable capacities tie baseline. These modest/mixed Small results leave H1 **unselected, not proven useless**. There is no targeted depth-stratified IC measurement or Large run; a deeper-tree benefit remains unmeasured.

**Minima H3 632:** H3 includes H1 and reserves one 4 KiB granule per logical slab. It is rejected on complete Small cost and space: topic-tag replacement rises **62.70%**, citations replacement **67.00%**, the knowledge interaction **23.22%**, AND browse **14.33%** and hub backlinks **11.27%**. One-tag improves **16,601.3125** instructions; other gains, including private inbox **−130,000**, remain in its full comparison and are not assigned to the slab mechanism without attribution. Pre-lifecycle stable capacity rises **9,502,720→15,335,424 bytes (+5,832,704)**; after graph/community population it is **10,616,832 versus 5,570,560**. Heap allocation remains 16,842,752 bytes at these Small checkpoints. Logical slab capacities and promotion above 128 edges are unchanged; reserving 4 KiB does not turn it into a 256-edge slab.

Population is separate; all committed seed calls are included:

| Variant | Base population Δ (19 calls) | Graph population Δ (12 calls) | Community population Δ (one call) |
| --- | ---: | ---: | ---: |
| Native Lazy | −800,478 | +442,645 | −193 |
| Minima H1 | −480,000 | +107,620 | 0 |
| Minima H3 | −480,000 | +20,989,931 | +1,705 |

Memory values are IC allocated/accounting capacity, not live payload bytes or RSS. The default 3 GiB limit covers Wasm heap alone; stable memory and total accounting are separate. First transitions stay unwarmed; no setup or population cost is hidden in a per-operation average.

The geometries differ. Wasm/stable growth pages and Minima's exclusive ownership blocks are **64 KiB**. Direct stable-read eligibility is checked over every overlapping **4 KiB logical source granule** in a physical execution. If any requested granule was already touched, the whole span takes native handling; an untouched sibling granule can still be direct. On pinned 6a9, first native heap or mapped-stable access charges an aligned **64 KiB region**, with dirtying a separate update charge. It is not an 80,000-instruction fee per 4 KiB page or per provider call. H3 separates 4 KiB slabs but several can share a 64 KiB fee region; API/copy and heap-destination costs remain. Narrower reads and isolation therefore do not automatically lower complete costs. No source attribution is inferred from whole-call fee deltas.

Every arm passed actual own-artifact KEEP, full Small stable-byte checks, rollback and fresh work after recovery. Compatible cross-artifact KEEP was **not attempted**: private representations/contracts changed, so each was populated fresh; no admission rule was weakened. Policy receipts keep their recorded proof boundaries, including H1's separate metadata proof. These Small lifecycle results and source checks do not supply missing Large/depth measurements. PocketIC pin: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

This report was assembled from preserved runs without new server calls, builds or tests. Raw replies, traces and SDK archives remain local.
