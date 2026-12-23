#!/bin/bash
# one row per evidence directory: name, files, bytes, sha256 over its sorted sha256sum lines (paths relative to the directory, LC_ALL=C order)
# usage: evidence-digest.sh <out.tsv> <root> <name-prefix> <depth>
out=$1 root=$2 prefix=$3 depth=$4
cd "$root" || exit 2
find . -mindepth "$depth" -maxdepth "$depth" -type d -print | LC_ALL=C sort | while IFS= read -r d; do
  n=$(find "$d" -type f | wc -l)
  b=$(find "$d" -type f -printf '%s\n' | awk '{s+=$1} END {printf "%d", s}')
  h=$(cd "$d" && find . -type f -print0 | xargs -0 -r -P3 -n32 sha256sum | LC_ALL=C sort -k2 | sha256sum | cut -d' ' -f1)
  printf '%s\t%s\t%s\t%s\n' "$prefix/${d#./}" "$n" "$b" "$h" >> "$out"
done
