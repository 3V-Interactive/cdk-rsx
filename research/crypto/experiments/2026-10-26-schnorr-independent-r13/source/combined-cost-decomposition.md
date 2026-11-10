The complete N100 ledgers support retaining the transposed layout without an additional ablation. The matched baseline is `4c5fe56c`; the candidate is `aac90290`. Pages and API charges are identical, and every physical function outside the two groups below has the same total cost. Both ledgers reconcile with zero unexplained instructions.

| Disjoint function group | Baseline | Candidate | Saving |
| --- | ---: | ---: | ---: |
| Public GLV, recoding and associated scalar helpers | 5,488,306 | 3,677,780 | 1,810,526 |
| Dense kernel, outlined field/gather helpers, normalization and workspace initialization | 29,407,456 | 22,783,720 | 6,623,736 |

The kernel alone changes from 23,290,497 to 22,705,717. That comparison omits old outlined helpers and normalization now inlined into the kernel. In particular, the standalone normalization function changes from 12,956 entries / 3,355,604 instructions to 200 / 51,800 before the optional unit converter is imported. Its work cannot be counted as eliminated independently of the new kernel. The combined layout/conversion group captures both locations.

The GLV group includes `Digits::new`, both recoder versions, the old scalar decomposition/multiply/reduction helpers, the new split/rounded-quotient helpers, and the changing `subtle` helper costs. Six SDK `__multi3` entries remain in both profiles. All field multiplication and squaring entry counts and costs match.

These are complete flat physical-function self totals, with static and dynamic charges included exactly once. They do not turn source boundary samples into inclusive call stacks. The isolated residual is strong evidence for this layout plus its compiler decisions; a future compiler or different table conversion could merit another comparison. The optional unit conversion remains a separate candidate and needs actual Wasm qualification.
