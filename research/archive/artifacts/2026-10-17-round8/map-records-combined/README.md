# Packed edits plus object-value records: decision screen

This run keeps the original record-companion fixture unchanged (readiness
`789af586b746966e7c4daabbb1113360102689a3ca754392c5d17b0988eddaee`) and compares
baseline `80b18c3` with the reviewed **combined packed-edit and object-value**
candidate `5d321f195460555bfe9b7a7db28599502fb79d2237af0d914c1e3e91178a94f7`.
Unlike the fixture's initial object-only campaign, these results include both
changes. They do not represent the final composition of all round8 candidates.

The relative `control` link reuses the original immutable baseline artifacts and
source snapshot; `reuse.json` records their identity. Only the two selected
placement Wasms were rebuilt. All four workers ran fresh canisters: 432 calls,
216 paired trials, 72 scenario rows with three repetitions each. All logical
oracles, source/artifact guards and owned-process cleanup passed.

Body and inner instruction medians improve in 66 scenarios and regress in six.
At 100,000 Record16 entries, stable Map/NodeStore edits improve by 11.88%/37.89%,
while retained edits regress by 5.81%/5.53%. Map replacement still regresses by
20.46% retained and 27.92% stable. Retained Record16 gets still add 79,631
instructions; this observation does not identify the charging mechanism.
Iteration improves by about 30–31%, and allocated block bytes remain 32.62%
below baseline. Allocated bytes are not the same metric as total IC memory.

See `comparison.md` for all rows and `comparison.json` for per-trial counters,
committed memory statistics, and population pairs. The JSON retains transient
instruction variation; reported percentages use the specified three-trial median.
