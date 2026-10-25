# Combined runtime lifecycle evidence

These receipts qualify the canister source `5c5ca0b7`, with the host-only
fixture correction `4545c53c`. They do not select a later runtime revision.
All four Takt canister artifacts were reused unchanged for the corrected host
run; all 16 checks pass. The separate existing codec-only fixture passes its
two changed-Wasm lifecycle. No binary or source archive is included.

`index.json` records the scope and pins. `originals.json` maps copied evidence
to the raw paths; compressed manifests record their uncompressed SHA-256. The
shared 1,261-file source freeze is already exported one directory above this
lifecycle package. `SHA256SUMS` covers this export.

The original host failure is retained. Its scalar expected-byte encoder used
`depth: 2`, while the byte-identical published and local encoders require at
least three. Only that host allowance and comment changed. No production
allowance, byte format or assertion was removed.

The source/runner commands are preserved under `reproduce/`; their absolute
paths select the original ignored artifact and cache directories. The failed
first pipeline receipt remains failed, while the corrected host and codec
receipts identify their independent successful runs. KEEP in the codec fixture
occurs after work drains; no active-future or HRRT KEEP claim is made.
