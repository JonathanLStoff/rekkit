#!/usr/bin/env bash
# Print the first Python >= 3.11 on PATH (pack_mod.py needs tomllib); `python` is how Git Bash on Windows sees it.
for c in "${PYTHON:-}" python3.13 python3.12 python3.11 python3 python; do
  [ -n "$c" ] || continue
  if command -v "$c" >/dev/null 2>&1 && "$c" -c 'import sys; sys.exit(sys.version_info < (3, 11))' >/dev/null 2>&1; then
    echo "$c"; exit 0
  fi
done
# Windows: the py launcher finds an install that is not on PATH (or sits behind an older one).
if command -v py >/dev/null 2>&1; then
  c=$(py -3 -c 'import sys; print(sys.executable.replace("\\", "/")) if sys.version_info >= (3, 11) else sys.exit(1)' 2>/dev/null | tr -d '\r')
  [ -n "$c" ] && { echo "$c"; exit 0; }
fi
echo "No Python 3.11+ found" >&2
exit 1
