#!/usr/bin/env bash
# Deterministic public leanSPHINCS records. Each input passes upstream direct
# verification before the fixture proves and independently checks a new leaf.
set -euo pipefail
prover=$(realpath "${1:?expected lean-vm-fixture executable}")
upstream=$(realpath "${2:?expected pinned upstream checkout}")
out=${3:?expected fresh output directory}
generate=$(dirname "$0")/../cases/src/lean_sphincs/generate.sh
mkdir "$out"
bash "$generate" "$upstream" distinct 500 >"$out/distinct.bin"
bash "$generate" "$upstream" one-key 300 >"$out/one-key.bin"

python3 - "$out" <<'PY'
from pathlib import Path
import sys

root = Path(sys.argv[1])
distinct = (root / 'distinct.bin').read_bytes()
one = (root / 'one-key.bin').read_bytes()
r = 5718
assert len(distinct) == 500 * r and len(one) == 300 * r
for i in range(5):
    # Rotate to disjoint N100 windows. For N500 even the sorted set must
    # change, so the wrapped part replaces key 0's message with message i.
    offset = 100 * i * r
    data = distinct if not i else distinct[offset:] + one[i*r:(i+1)*r] + distinct[r:offset]
    (root / f'{i}.bin').write_bytes(data)
for i in range(3):
    (root / f'same-{i}.bin').write_bytes(one[100*i*r:100*(i+1)*r])
PY

for i in 0 1 2 3 4 same-0 same-1 same-2; do
  batches=(100)
  case $i in
    0) batches=(1 32 33 100 256 500 --diagnostics) ;;
    1|2) batches=(1 32 33 100 256 500) ;;
  esac
  "$prover" "$out/$i.bin" "$out/$i" 2 "${batches[@]}"
  mv "$out/$i.bin" "$out/$i/corpus.bin"
done
