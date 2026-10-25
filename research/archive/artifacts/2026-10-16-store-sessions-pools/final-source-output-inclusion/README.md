# Preserved source-manifest methodology correction

The original 357-file umbrella manifest accidentally included `ver1/tests/apps/report.json` and `ver1/tests/ic/measurements.json`, generated outputs overwritten by qualification. All other 355 files were rehashed and exactly matched. The corrected final manifest excludes these two outputs explicitly. The original manifest/archive and earlier before/after equality check remain here; `correction.json` records both changed output hashes. No benchmark or compiled artifact was changed or invalidated by this correction.
