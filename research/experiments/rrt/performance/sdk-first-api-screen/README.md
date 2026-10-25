# First SDK optimization regression screen

All 1,024 cases match exactly between `59e3bfa1` and candidate `218c0136`:
complete observed endpoint instructions, body/loop counts, cycle debits, results,
and every committed memory boundary. No cases or samples were discarded.

| Metric | Baseline | Candidate | Change |
| --- | ---: | ---: | ---: |
| Observed endpoint instructions, suite sum | 1,258,513,818 | 1,258,513,818 | 0% |
| Observed cycle debits, suite sum | 9,642,799,636 | 9,642,799,636 | 0% |
| Cases with an instruction regression | — | 0 | — |

The candidate avoids collecting unchanged native owning references and refreshes
cached control bytes without temporary buffers. Its 857 passing native tests are
a separate correctness gate. This screen covers 13 **encoded** collection
families and two backing placements at size 100, one trial, in 26 independent
PocketIC cohorts. It does not establish large-population performance or measure
the native retained improvements used by RRT. Native RRT measurements remain a
separate gate before selection.

Each sequence follows committed population and an untimed no-op. Original versus
observed endpoint checks pass. The common observer includes normal endpoint
decode, business work, reply and teardown with its small sampling overhead;
replica round accounting is outside it. No no-op cost was subtracted.

Both canonical builds and all source/worker guards passed. The
[receipt](receipt.json) identifies inputs, failed pre-measurement launches and
the unchanged comparison reader. [Baseline](baseline.json.gz) and
[candidate](candidate.json.gz) preserve raw merged outputs; the
[summary](summary.json.gz) and [case table](cases.csv.gz) preserve every comparison.
Source inventories, compiler closure audits and worker cleanup receipts are
archived alongside them. Binaries and temporary build trees remain ignored.
