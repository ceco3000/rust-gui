#!/usr/bin/env bash
set -euo pipefail

readonly LIMIT_BYTES=5000000000
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"
readonly TARGET_DIR="$REPO_ROOT/target"

format_gib() {
  awk -v bytes="$1" 'BEGIN { printf "%.2f GiB", bytes / 1073741824 }'
}

if [[ -d "$TARGET_DIR" ]]; then
  used_kib="$(du -sk "$TARGET_DIR" | awk '{print $1}')"
  used_bytes=$((used_kib * 1024))
else
  used_bytes=0
fi

current_gib="$(format_gib "$used_bytes")"
limit_gib="$(format_gib "$LIMIT_BYTES")"

if (( used_bytes > LIMIT_BYTES )); then
  printf 'target 超限：%s（%s bytes）> 限额 %s（%s bytes）。\n' \
    "$current_gib" "$used_bytes" "$limit_gib" "$LIMIT_BYTES" >&2
  printf '请运行：cargo clean\n' >&2
  exit 1
fi

printf 'target 正常：%s（%s bytes）<= 限额 %s（%s bytes）。\n' \
  "$current_gib" "$used_bytes" "$limit_gib" "$LIMIT_BYTES"
