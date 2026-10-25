# Round 7 final-source existing lifecycle qualification

PASS on the frozen selected composition. Both archived PocketIC host runners exited 0; fresh reports were copied from their actual output paths. All owned servers stopped and both temporary directories were removed. [Execution and cleanup](execution.json).

Fresh builds installed **13 Wasm revisions**: ten application revisions and three memory-demo revisions. The freeze covers 344 inputs and both build guards cover 333. All 51 manifest-listed artifacts match their archives, and source, artifact, runner and PocketIC 16 hashes remained unchanged through execution. [Source](source.json), [builds](build-execution.json), [provenance](execution-provenance.json).

The final source passed **1,234 overlapping native executions**: 769 workspace/all-features, four Shop V1, 167 Store without derives and 294 Collections without derives. Three existing documentation tests remain ignored. Format, static codec contracts, source policy and Wasm contracts also passed. These counts are executions, not unique coverage. [Native log](native-all.log), [build steps and log hashes](build-execution.json).

The application report covers Quickstart, Shop typed conversion, Workflow, World and cross-subnet async callbacks, Store release, query discard, growth/trap retry, timers and upgrade draining. The memory-demo report covers typed and nested conversion, complete backing-image rollback, KEEP upgrades, bounded reclamation and sparse retained/stable addresses above 4 GiB. Actor installation consumed 4,103,450,701 instructions over three rounds; its late failure restored both backing images and the old binary. Same-geometry lookup used 947,991 instructions both with and without the 8,192-retirement backlog. [Application report](apps-report.json), [IC report](ic-report.json).

This is the existing 13-Wasm lifecycle campaign. Separate collection/conversion and clear-boundary campaigns retain their own qualification receipts. Lifecycle instruction figures here are correctness probes; the full operation benchmark has separate measurement boundaries and evidence.
