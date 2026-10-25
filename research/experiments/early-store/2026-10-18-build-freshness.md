# Shared-target Rust source freshness

An integrated `ValueSlot` test run passed seven tests and failed two unchanged
reference proofs. The source contained both proofs. Its shared Cargo target had
reused a proc-macro library built from the older ranked-edge checkout, whose
derives did not generate those methods. DWARF identifies that checkout; the
failing executable calls the conservative default implementation instead.

The saved proc-macro fingerprint selected `mtime`. Its invocation timestamp was
23:08:05 UTC, newer than the integrated derive sources at 22:30:45. Relative
package paths shared the same artifact namespace. A fresh narrow target built
the exact integrated revision `6f6faa9a` and passed all nine tests in 0.06s,
after 10.50s compilation. No missing Write-cache dependency or wrapper source
defect was found. The original failing executable and proc-macro binary remain
preserved under the ignored `rrt/tmp/perf-round1/integrated-valueslot-cache-audit/`.

The pinned Cargo 1.101.0-nightly (`3960fa69b`) needs **both** settings:

```
CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true
CARGO_BUILD_FINGERPRINT=content
```

The checksum feature gate alone still leaves the fingerprint mode at `mtime`.
The shell profile and canonical application builder now force both settings;
the builder records content mode in its build receipt. Native descriptors,
SDK tools and Wasm application builds receive the same settings. This changes
build admission, not persistence contracts or runtime checks.

A three-checkout proc-macro canary uses same-length source differences and
timestamps one hour older than compilation. The default mode and feature gate
alone both incorrectly reused macro output 1 from checkout A in checkout B,
whose source produces 2. Content mode rebuilt A→B→A correctly, then reused both
crates without compilation in a third checkout identical to A. Rebuilds were
about 0.23s and identical-input reuse about 0.022s in this tiny canary; these
are mechanism measurements, not complete-application build-time claims.

The new real-Cargo regression compiles this older-timestamp macro case through
the SDK shell profile, including identical-checkout reuse. It passes in about
one second. Three shell-profile and 35 builder tests pass; their assertions cover
native/Wasm/tool environments and overriding inherited mtime selection. Replacing
the bad proc-macro and fingerprints into the isolated narrow target, then building
with the fixed shell profile, also rebuilt it and passed all nine integrated tests.

Run the focused checks with:

```
python3 ver1/tools/test-cargo-freshness.py
python3 ver1/tools/test-wasm-env.py
python3 ver1/tools/test-build-app.py
```

**Separate limitation:** Cargo build-script `rerun-if-changed` file inputs still
use mtimes. A tiny build script reading an older, same-length `input.txt` reused
old generated output across checkouts even in content mode. This fix covers
Rust compiler inputs; it does not replace source receipts or qualify generated
workflow input freshness. That generator issue is assigned separately.
The [Cargo documentation](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#checksum-freshness)
describes the content selection and build-script exception.

`build-freshness-evidence/` contains the compact canary, logs, versions, old/fresh
source hashes, fingerprint/origin receipts and integrated test logs. Large original
binaries stay in the ignored audit directory; their hashes are recorded. Runtime
performance and prior benchmark provenance remain separate qualifications.
