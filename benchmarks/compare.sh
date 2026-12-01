#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cc -O3 -fPIC -shared policy.c -o "$tmp/libc_policy.so"
rustc --edition 2021 -C opt-level=3 -C panic=abort --crate-type cdylib policy.rs -o "$tmp/librust_policy.so"
for impl in c rust; do
    cc -O3 driver.c -L"$tmp" -l"${impl}_policy" -o "$tmp/$impl"
    LD_LIBRARY_PATH="$tmp" "$tmp/$impl" > "$tmp/$impl.txt"
done
python3 - "$tmp" <<'PY'
from pathlib import Path
from statistics import median
import sys
root = Path(sys.argv[1])
def rows(name):
    return [line.split() for line in (root / (name + '.txt')).read_text().splitlines()]
left, right = rows('c'), rows('rust')
assert len(left) == len(right) == 28
for a, b in zip(left, right):
    assert a[:2] == b[:2] and a[3] == b[3] and int(a[3]) > 0
for mode in dict.fromkeys(a[0] for a in left):
    print(mode, *(round(median(float(a[2]) for a in group if a[0] == mode), 2)
                  for group in (left, right)))
PY
