# Round 8 final-source lifecycle qualification

PASS on the exact selected four-change composition. Both archived PocketIC host runners exited 0; fresh reports were copied from their actual output paths. All owned servers stopped and both temporary directories were removed. [Summary](summary.json), [execution and cleanup](execution.json).

Fresh builds installed **13 Wasm revisions**: ten application revisions and three memory-demo revisions. The freeze covers 348 inputs and both build guards cover 337. All 51 manifest-listed artifacts match their archives; sources, artifacts, runners and PocketIC 16 stayed unchanged through execution. [Source](source.json), [builds](build-execution.json), [provenance](execution-provenance.json).

The final source passed **1,253 overlapping native executions**: 779 native-all, 4 shop-v1, 167 store-no-derive, 303 collections-no-derive. Three existing documentation tests remain ignored. Format, static codec contracts, source policy and Wasm contracts also passed. These counts are executions, not unique coverage. [Native summary](native-summary.json), [gate receipt and supplemental local-log hashes](build-execution.json).

The application report covers Quickstart, Shop typed conversion, Workflow, World and cross-subnet async callbacks, Store release, query discard, growth/trap retry, timers and upgrade draining. The memory-demo report covers typed and nested conversion, complete backing-image rollback, KEEP upgrades, bounded reclamation and sparse retained/stable addresses above 4 GiB. Actor installation consumed 4,103,450,701 instructions over 3 rounds; its late failure restored both backing images and the old binary. Same-geometry lookup used 947,991 instructions with the 8,192-retirement backlog and 947,991 after draining. [Application report](apps-report.json), [IC report](ic-report.json).

This is the existing13-Wasm lifecycle campaign. Separate collection/conversion and boundary campaigns retain their own receipts. Lifecycle instruction figures are correctness probes; the full operation benchmark uses separate measurement boundaries.
