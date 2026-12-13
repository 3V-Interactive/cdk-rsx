#!/usr/bin/env bash
# Pin this script with taskset. Each arm gets fresh processes and a fresh memory cap.
set -euo pipefail
fixture=${1:?expected a native fast fixture executable}
guest=${2:?expected guest.deflate}
corpus=${3:?expected 500 signed records}
out=${4:?expected new output directory}
suite=${5:-xmss}
scheme=xmss
policies=(default retain compact)
case "$suite" in
  xmss) cells=('32 8 400' '100 8 800' '32 24 100' '100 32 200' 'burst 6 220') ;;
  xmss-repeat) cells=('100 32 200' '32 24 100'); policies=(compact retain default) ;;
  sphincs) scheme=sphincs; cells=('burst 3 900') ;;
  *) echo 'expected xmss, xmss-repeat or sphincs' >&2; exit 1 ;;
esac
mkdir "$out"
for cell in "${cells[@]}"; do
  read -r size jobs period <<<"$cell"
  for policy in "${policies[@]}"; do
    echo "$scheme $cell $policy" >&2
    systemd-run --user --scope --quiet -p MemoryMax=10240M -- \
      python3 -B "$(dirname "$0")/pool.py" "$fixture" "$guest" "$corpus" \
      --scheme "$scheme" --size "$size" --jobs "$jobs" --period-ms "$period" \
      --policy "$policy" --budget-mib 10240 >"$out/$size-$period-$policy.json"
  done
  policies=("${policies[@]:1}" "${policies[0]}")
done
