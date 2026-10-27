# Historical native-report renderers

These four scripts were moved without content changes from the SDK's
`ver1/benchmarks/`. They publish older encoded-kernel measurements and retain
their original assertions, expected dataset shapes and report text.

| Script | Historical input |
| --- | --- |
| [render-report.py](render-report.py) | Complete native matrix, archived baseline and optional locality/IC captures |
| [render-scaling.py](render-scaling.py) | Completed native scaling suite |
| [render-locality.py](render-locality.py) | Recorded locality comparison |
| [render-hybrid.py](render-hybrid.py) | Recorded hybrid-routing matrix |

Every script accepts a positional input directory and `--report` output path.
Their default paths and generated links still assume their former directory
layout. Supply explicit input paths and a fresh output file outside frozen
evidence; the scripts create directories and overwrite the selected report.
`render-report.py` also looks for optional IC data relative to its historical
source layout. Reproduction may require a disposable copy of that layout and
reviewing the generated links. Relocation supplies no missing captures and does
not qualify the current SDK. Keep archived reports and source snapshots intact.
