#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if ! py="$(bash ./scripts/fleet/python.sh 2>/dev/null)"; then
  echo "[workit] Python 3.11 or newer is required." >&2
  case "$(uname -s)" in
    Darwin) echo "  Install it with: brew install python@3.13  (or https://www.python.org/downloads/)" >&2 ;;
    Linux)  echo "  Install it with: sudo apt install python3.12  (or your distro's python3.11+)" >&2 ;;
  esac
  exit 1
fi
exec "$py" ./scripts/preflight.py --launch "$@"
