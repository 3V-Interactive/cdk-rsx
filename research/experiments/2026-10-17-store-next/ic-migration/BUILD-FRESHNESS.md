# Research fixture build attribution

The original research `build.py` copied different fixtures into reused snapshot
directories with `copytree(..., dirs_exist_ok=True)`. Its default `copy2` kept
source timestamps and merged old files. The semantic and expanded payload
fixtures share a Cargo package name and target cache. Cargo could therefore
reuse a previously compiled root crate despite a different snapshot's source
bytes. Hashing the intended sources before/after did not detect that reuse.

The audit in [fixture-attribution-audit.json](evidence/fixture-attribution-audit.json)
found two endpoint mismatches. `stream128-build.json` describes the eight-method
semantic fixture but its measured Wasms expose all fourteen payload-enabled
methods. Its scalar result remains supporting evidence for those exact mixed
artifacts, with limited same-fixture attribution. The initial, unexecuted
`payload-final` build instead exposed eight methods when fourteen were intended.
Neither receipt is relabeled. Pre-repair build records are retained under
`evidence/pre-freshness-*-build.json`.

This issue is specific to this research snapshot harness. The canonical SDK
`build-app.py` builds its supplied original source directly and checks the
generated Candid against the actual Wasm exports; no SDK build-tool change was
made. The repaired research builder removes the previous snapshot's `src`,
copies bytes with fresh timestamps, touches root sources before each artifact,
and requires both native descriptor and Wasm root compilation in the compiler
log. It also derives the expected public method/mode inventory from the frozen
fixture and checks the generated DID. Canonical `check-candid` independently
checks the actual Wasm exports/modes and exact public Candid metadata bytes.

The final qualification uses fresh compilations of the unchanged eight-method
semantic fixture, fourteen-method payload fixture and four-method Stack fixture.
The frozen baseline is rebuilt with the same identities and compared byte for
byte with its earlier artifact hashes. Every repaired build records endpoint
checks, root compilation counts, fixture and SDK input hashes, and compressed
compiler receipts. Rebuilt controls are evaluated by their own artifact hashes;
an unchanged hash permits reuse of the corresponding existing execution result.
