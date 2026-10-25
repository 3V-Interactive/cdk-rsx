# Rooted module field measurements — 2026-10-16

Actual prepared wasm64 canisters on the same pinned PocketIC 16 server and application subnet. Each cell is the median of three verified independent installs. Every measured call restores the same initialized snapshot. A batch counts client pairs; each pair invokes two injected services using the same private module, so field-operation counts are twice the batch size.

Body instructions include generated root access and scope finalization. Loop instructions cover the two service calls per pair. Both use IC performance counter 0. Request decoding and complete post-call state checks are outside the counters. Scalar reads, Cell reads and Deque reads acquire root::read inside an update method; writes acquire root::with.

Baseline uses the archived pre-change production Store and whole-record edit for scalar assignment. Final uses the generated field setter. The logical memory record, shared clients, root topology, endpoint loops and verification remain identical. This measures normal app behavior before and after the new field API; stored representations intentionally differ.

| Placement | Operation | Client pairs | Before body | After body | Body speedup | Before loop | After loop | Loop speedup |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| retained | ScalarRead | 1 | 101,550 | 100,440 | 1.01× | 8,958 | 7,315 | 1.22× |
| retained | ScalarRead | 32 | 251,404 | 135,904 | 1.85× | 158,812 | 42,779 | 3.71× |
| retained | ScalarRead | 1,024 | 5,046,732 | 1,270,752 | 3.97× | 4,954,140 | 1,177,627 | 4.21× |
| retained | ScalarWrite | 1 | 217,597 | 185,138 | 1.18× | 121,026 | 88,508 | 1.37× |
| retained | ScalarWrite | 32 | 1,356,723 | 276,402 | 4.91× | 1,260,152 | 179,772 | 7.01× |
| retained | ScalarWrite | 1,024 | 37,808,755 | 3,196,850 | 11.83× | 37,712,184 | 3,100,220 | 12.16× |
| retained | CellRead | 1 | 110,764 | 110,461 | 1.00× | 18,172 | 16,962 | 1.07× |
| retained | CellRead | 32 | 392,802 | 208,235 | 1.89× | 300,210 | 114,736 | 2.62× |
| retained | CellRead | 1,024 | 9,418,018 | 3,337,003 | 2.82× | 9,325,426 | 3,243,504 | 2.88× |
| retained | DequeRead | 1 | 119,310 | 108,285 | 1.10× | 26,718 | 15,160 | 1.76× |
| retained | DequeRead | 32 | 587,348 | 279,095 | 2.10× | 494,756 | 185,970 | 2.66× |
| retained | DequeRead | 1,024 | 15,564,564 | 5,745,015 | 2.71× | 15,471,972 | 5,651,890 | 2.74× |
| retained | DequePush | 1 | 206,695 | 193,825 | 1.07× | 110,129 | 97,200 | 1.13× |
| retained | DequePush | 32 | 921,007 | 506,174 | 1.82× | 824,441 | 409,549 | 2.01× |
| retained | DequePush | 1,024 | 33,553,169 | 10,321,949 | 3.25× | 33,452,679 | 10,225,324 | 3.27× |
| stable | ScalarRead | 1 | 184,408 | 182,884 | 1.01× | 91,127 | 89,070 | 1.02× |
| stable | ScalarRead | 32 | 349,700 | 225,230 | 1.55× | 256,419 | 131,416 | 1.95× |
| stable | ScalarRead | 1,024 | 5,639,044 | 1,580,302 | 3.57× | 5,545,763 | 1,486,488 | 3.73× |
| stable | ScalarWrite | 1 | 379,821 | 346,019 | 1.10× | 282,561 | 249,036 | 1.13× |
| stable | ScalarWrite | 32 | 1,514,731 | 432,013 | 3.51× | 1,417,471 | 335,030 | 4.23× |
| stable | ScalarWrite | 1,024 | 37,831,851 | 3,183,821 | 11.88× | 37,734,591 | 3,086,838 | 12.22× |
| stable | CellRead | 1 | 194,016 | 193,259 | 1.00× | 100,735 | 99,071 | 1.02× |
| stable | CellRead | 32 | 515,672 | 316,577 | 1.63× | 422,391 | 222,389 | 1.90× |
| stable | CellRead | 1,024 | 10,808,664 | 4,262,753 | 2.54× | 10,715,383 | 4,168,565 | 2.57× |
| stable | DequeRead | 1 | 202,300 | 191,015 | 1.06× | 109,019 | 97,201 | 1.12× |
| stable | DequeRead | 32 | 704,872 | 381,975 | 1.85× | 611,591 | 288,161 | 2.12× |
| stable | DequeRead | 1,024 | 16,787,176 | 6,492,695 | 2.59× | 16,693,895 | 6,398,881 | 2.61× |
| stable | DequePush | 1 | 368,843 | 355,817 | 1.04× | 271,588 | 258,503 | 1.05× |
| stable | DequePush | 32 | 1,074,969 | 656,539 | 1.64× | 977,714 | 559,225 | 1.75× |
| stable | DequePush | 1,024 | 33,618,007 | 10,130,901 | 3.32× | 33,516,828 | 10,033,587 | 3.34× |

Initial fixture footprint, observed after a scalar read (no persistent mutation):

| Placement | Cohort | Allocated bytes | Allocated blocks | Live resources | Wasm capacity | Stable capacity |
|---|---|---:|---:|---:|---:|---:|
| retained | before | 22,016 | 19 | 5 | 17,891,328 | 65,536 |
| retained | after | 21,248 | 19 | 5 | 17,891,328 | 65,536 |
| stable | before | 22,016 | 19 | 5 | 17,891,328 | 1,114,112 |
| stable | after | 21,248 | 19 | 5 | 17,891,328 | 1,114,112 |

The fixture repeatedly accesses one child record shared by two clients. Results establish the complete rooted field-access path; they do not measure wide/deep graphs or multi-record locality, or claim that large trees or unrelated collection algorithms improve by these ratios. The full Cell/Deque operations include fetching their handle through the module record on each call.

Inputs and full raw evidence: [README](README.md), [baseline](baseline.json), [final](final.json).
