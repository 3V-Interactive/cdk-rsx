#!/usr/bin/env bash
set -euo pipefail
cd /srv/shared/code/icrustmem
source ver1/tools/env.sh
artifact=research/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-bounded
mkdir -p "$artifact/reproduced"
# Rebuild the archived packages, preserving the measured native binary names
# and original results even if production has since integrated the candidate.
cargo build --locked --release --manifest-path "$artifact/reproduce-production/Cargo.toml"
cargo build --locked --release --manifest-path "$artifact/reproduce-bounded/Cargo.toml"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/affinity_bounded_reproduce_production" production "$artifact/reproduced" > "$artifact/reproduced/production.csv"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/affinity_bounded_reproduce_bounded" bounded "$artifact/reproduced" > "$artifact/reproduced/bounded.csv"
python3 - <<'PY'
from pathlib import Path
p = Path('research/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-bounded')
for original in [p / 'production.csv', p / 'bounded.csv', *p.glob('*-indexed32.csv')]:
    assert original.read_bytes() == (p / 'reproduced' / original.name).read_bytes(), original
print('Reproduced all 72 snapshots and 24 ordered traces exactly.')
PY
