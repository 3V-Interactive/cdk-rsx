# Offline trial audit

Only result/evidence files are written. No engine changes, builds, server launches
or canister calls are performed. Source candidates A through D remain frozen.

`trial-audit.mjs` checks the exact frozen trial driver, current independent
oracles, every canonical source-archive byte and manifest record, all output and
Wasm/interface hashes, installed module hashes, 32 exact varied start/count/mode
arguments for each of 32 workloads, every saved first and varied reply, trace
receipts and raw compressed/uncompressed hashes, complete committed update rows,
statistics, profile ledger reconciliation and owned server cleanup. It checks
the saved incremental rows against result.json and rejects repeated physical or
logical execution identities. Only trials with result.json and successful
cleanup are complete evidence.

PHOBIC's setup permutation was checked inline by the driver but not saved as a
separate reply. The auditor reconstructs its complete deterministic build in
separately coded JavaScript, using the frozen Q32 table, independent XXH64 model,
partition/bucket placement and bounded pilot search. The reconstructed 2,048
indices form a permutation, and all saved PHOBIC first/varied checksums match
that exact model. This avoids weakening those saved-reply checks to a bound.

The exact Rateless setup difference was also checked inline by the driver; its
separate setup reply is not retained. Saved Rateless measurement replies are
rechecked for bounded ongoing stream work, as defined by the oracle. The driver
and setup state show that the initial difference had completed before reset.

Comparisons use baseline-v4 and only the same frozen trial harness. They do not
compare against historical full-paper IC v3 totals. The harness population and
state differ from that full qualification. The aggregate weights these 32 rows
equally, with Aeris range work contributing much of the total; it is not a
deployment frequency model.

The remainder after observed heap fees includes stable API/copy/page work and
other Wasm/API work. It is not pure CPU, and no no-op subtraction is used.
First measured calls and 32 varied calls are retained separately. Profiles show
observed direct/native stable-read rule events only for those bounded captures;
they do not establish every primary read's helper selection. Partial physical
stack attribution is retained when the instruction ledger itself is complete.

The first audit implementation rejected the management status module hash
because JSON represents its Uint8Array as an object with numeric keys. The
auditor was corrected to reconstruct all 32 bytes explicitly; the corrected
audit passed without changing any benchmark evidence. Source-difference reports
also normalize the canonical build's project root, so a worktree path change
does not mislabel every source as added/removed.

Observed so far:

- authority-v2 reduces the 1,024-call total by 0.054631%, with no heap-fee change.
- alignment-v1 reduces it by 0.000128%, with no heap-fee change.
- heap-v1 increases it by 0.190700%. Aeris point and range each add 160,000 heap
  instructions per call. The range saves 9,955 remaining metered instructions
  but still regresses by 150,045 because the heap charge is larger.
- loan-v1 increases it by 0.014548%, with no heap-fee change; every row regresses
  slightly. ExaLogLog estimate adds 10,721 instructions per call.
- combined-v2 reduces it by 74.020654%: 6,028,095,402 to 1,566,059,790 complete
  instructions. All 32 rows improve. Heap fees drop by 41,120,000 and remaining
  metered work by 4,420,915,612. Heap and stable capacities remain unchanged.
  The four bounded profiles keep all their observed stable reads on the direct
  helper. Aeris point reduces five direct reads to two, stable API/copy charges
  from 20,580 to 3,120 and heap fees from 1,360,000 to 720,000.

For all twelve completed artifacts, each separately captured first call has exactly
the same instructions and heap fees as the first varied call at the same input.
A first call's difference from the 32-call mean reflects input/path variation,
not a demonstrated startup/cache surcharge. Saved semantic replies are exactly
identical to baseline after excluding only the body instruction counter;
checksum/found/work/state/traffic sequences also have a strict equality guard.

All twelve completed trials pass the offline source, saved-reply, raw-trace and
cleanup checks. Future completed trials will be added to the same report.

The later matched controls are combined-v3 (A+B authority) and main-inline-v1
(the same selected implementation with local typed endpoint buffers). Scratch
cache variants must also be compared with the matching codec, because allocator
placement can hide a cached allocation's charged page. Pre-inline cached Global
and Nyxus tie exactly. Their matched inline variants also tie exactly on all
primary/no-op statistics and bounded profile ledgers. Prefer Global among these
variants because it uses the ordinary allocator and has a 35-byte smaller binary;
final lifecycle qualification remains separate. Populated setup has already exercised the caches; these
captures do not establish their cost on first creation or after reconstruction.
