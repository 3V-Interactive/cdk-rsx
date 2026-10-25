# Matched first-V2 installation control

The original 480-row gate retains ten higher complete cycle charges, with the
largest +125.45099% in retained adopted Set10k. To distinguish a candidate cost
change from unmatched full/reduced compilation charging, this additional control
runs each artifact on its own fresh PocketIC process/server. It installs only
the same V1 artifact, seeds it, and measures one first V2 upgrade. There is no
snapshot restore or earlier V2 installation before that interval.

There are twelve independent instances: two retained profiles × two artifacts
× three fresh trials. The existing typed client, `install`, `build`, `verify`,
`upgrade` and `ordinary` helpers are reused. The only client addition selects one
cold profile/variant; SDK, canister source, Wasm bytes and measurement bodies are
unchanged. The rate configuration matches the full gate. All source builds,
pre-upgrade information and memory metrics match within each paired trial.
Every trial repeats these exact counts:

| Retained profile | Prefix: baseline → candidate | Prefix change | Charged cycles: baseline → candidate | Cycle change |
| --- | ---: | ---: | ---: | ---: |
| Adopted Set10k, the worst-outlier profile | 63,369,529 → 63,365,734 | −0.005989% | 6,908,495,471 → 6,855,837,676 | −0.762218% |
| Fixed100k, `u32` → `u64` | 2,639,122,129 → 1,638,331,504 | −37.921346% | 9,484,248,071 → 8,430,803,446 | −11.107308% |

All 60 ordinary read comparisons and 102 allocation/backing comparisons match.
The known numeric Set write residual remains six instructions. Complete charges
are raw cycle-balance deltas immediately around `upgrade_eop_canister`, with no
observer calls inside the interval; they are not converted to instructions.
All drivers/servers stop and their owned temporary state is removed.

This controls first-target installation conditions and demonstrates a lower
complete charge for these two profiles. It does not query internal cache/
checkpoint state, identify the branch used for any original outlier, or establish
that every future upgrade is cheaper. The original 480-row raw receipt and all
ten higher charges remain unchanged. The IC peer's [pinned source review](../ic/compilation-charge-review.md)
explains why complete charging can vary independently of a repeatable prefix.

[evidence/cold-qualification.json](evidence/cold-qualification.json) pins both
runner versions, the unchanged artifacts and all six paired trials. Raw merged
JSON SHA256 is
`5435599cd39c87ede8faba7d511fea7554ff1c4227d55061113f33b689985286`.
`run-cold.py` reproduces the control with eight independent processes at a time;
each individual wrapper receipt pins its own server lifecycle and raw result.
