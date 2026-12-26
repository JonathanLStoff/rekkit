#!/usr/bin/env bash
# make workit: End-to-end contributor workflow for Rekkit:
#   0. Check build environment (`scripts/setup.py --check`, cargo, claude/agy, python, CARGO_TARGET_DIR)
#   1. Run `make swam-inf` (Opus 5.6 orchestrator + Haiku workers) until a mod completes
#   2. Prompt for Rust-themed name switch (`scripts/rename_mod.py`)
#   3. Run asset replacement (`scripts/qa/run-assets.sh`, default Claude; ASSET_TOOL=agy for agy)
#   4. Repeat for the next mod until interrupted or usage limit is hit
set -uo pipefail

MOD_ARG="${MOD:-}"
ASSET_TOOL="${ASSET_TOOL:-claude}"
LIMIT_WAIT_SECONDS="${LIMIT_WAIT_SECONDS:-18000}"
DRY_RUN="${DRY_RUN:-0}"

while [ $# -gt 0 ]; do
  case "$1" in
    --mod) MOD_ARG="$2"; shift 2 ;;
    --asset-tool) ASSET_TOOL="$2"; shift 2 ;;
    --limit-wait-seconds) LIMIT_WAIT_SECONDS="$2"; shift 2 ;;
    --no-limit-wait) LIMIT_WAIT_SECONDS=0; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

# Make sure user-local Cargo / Python bins are on PATH (fresh installs on Windows/macOS/Linux).
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"

IS_WIN=0
case "$(uname -s 2>/dev/null || echo '')" in
  MINGW*|MSYS*|CYGWIN*) IS_WIN=1 ;;
esac

bootstrap_tool() {
  local name="$1" check_cmd="$2" win_id="$3" brew_pkg="$4" apt_pkg="$5" dnf_pkg="${6:-$5}" pacman_pkg="${7:-$5}"
  if eval "$check_cmd" >/dev/null 2>&1; then
    return 0
  fi
  if [ "$DRY_RUN" = 1 ]; then
    echo "[workit] DRY RUN: missing $name (would auto-install)."
    return 0
  fi
  echo "[workit] Auto-installing missing prerequisite: $name..."
  if [ "$IS_WIN" = 1 ] && command -v winget >/dev/null 2>&1 && [ -n "$win_id" ]; then
    winget install --id "$win_id" -e --accept-source-agreements --accept-package-agreements || true
  elif command -v brew >/dev/null 2>&1 && [ -n "$brew_pkg" ]; then
    brew install $brew_pkg || true
  elif command -v apt-get >/dev/null 2>&1 && [ -n "$apt_pkg" ]; then
    sudo apt-get update -qq && sudo apt-get install -y $apt_pkg || true
  elif command -v dnf >/dev/null 2>&1 && [ -n "$dnf_pkg" ]; then
    sudo dnf install -y $dnf_pkg || true
  elif command -v pacman >/dev/null 2>&1 && [ -n "$pacman_pkg" ]; then
    sudo pacman -S --noconfirm --needed $pacman_pkg || true
  fi
}

echo "=== [workit] Step 0: Bootstrapping & checking build environment ==="
if ! command -v claude >/dev/null 2>&1; then
  echo "ERROR: claude CLI not found on PATH. Install Claude Code first: https://claude.ai/code" >&2
  exit 1
fi
if [ "$ASSET_TOOL" = "agy" ] && ! command -v agy >/dev/null 2>&1; then
  echo "ERROR: agy CLI not found on PATH (needed for ASSET_TOOL=agy)." >&2
  exit 1
fi

# Auto-install make, Rust, Python 3, Pillow, JDK 25, rsvg-convert, and issuectl if missing on a fresh machine.
bootstrap_tool "make" "command -v make" "ezwinports.make" "make" "make" "make" "make"
bootstrap_tool "rsvg-convert" "command -v rsvg-convert" "" "librsvg" "librsvg2-bin" "librsvg2-tools" "librsvg"

if ! command -v cargo >/dev/null 2>&1; then
  if [ "$DRY_RUN" = 1 ]; then
    echo "[workit] DRY RUN: missing cargo (would auto-install via rustup)."
  elif [ "$IS_WIN" = 1 ]; then
    bootstrap_tool "Rust (rustup)" "command -v cargo" "Rustlang.Rustup" "" ""
    export PATH="$USERPROFILE/.cargo/bin:$HOME/.cargo/bin:$PATH"
  else
    echo "[workit] Auto-installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || true
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
fi
command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo still not on PATH. Restart your terminal after Rust finishes installing." >&2; exit 1; }

PYTHON="$("$ROOT/scripts/fleet/python.sh" 2>/dev/null || command -v python3 || command -v python || true)"
if [ -z "$PYTHON" ]; then
  bootstrap_tool "Python 3" "command -v python3 || command -v python" "Python.Python.3.13" "python@3.13" "python3 python3-pip" "python3 python3-pip" "python python-pip"
  PYTHON="$("$ROOT/scripts/fleet/python.sh" 2>/dev/null || command -v python3 || command -v python || true)"
fi
[ -n "$PYTHON" ] || { echo "ERROR: Python 3.11+ not found on PATH. Restart your terminal after Python installs." >&2; exit 1; }

if ! "$PYTHON" -c "import PIL" >/dev/null 2>&1 && [ "$DRY_RUN" != 1 ]; then
  echo "[workit] Installing Python Pillow (needed for texture & GUI scripts)..."
  "$PYTHON" -m pip install --user --break-system-packages -q pillow 2>/dev/null || \
    "$PYTHON" -m pip install --user -q pillow 2>/dev/null || \
    "$PYTHON" -m pip install -q pillow || true
fi

if ! command -v java >/dev/null 2>&1; then
  bootstrap_tool "JDK 25" "command -v java" "EclipseAdoptium.Temurin.25.JDK" "--cask temurin@25" "openjdk-25-jdk" "java-25-openjdk-devel" "jdk-openjdk"
fi

if ! command -v issuectl >/dev/null 2>&1; then
  if [ "$DRY_RUN" = 1 ]; then
    echo "[workit] DRY RUN: missing issuectl (would install via cargo install issuectl)."
  else
    echo "[workit] Auto-installing issuectl via cargo..."
    cargo install issuectl || true
  fi
fi

if [ -z "${CARGO_TARGET_DIR:-}" ] && [ -f "$ROOT/.env" ]; then
  env_ctd="$(grep -E '^[[:space:]]*CARGO_TARGET_DIR=' "$ROOT/.env" | tail -n 1 | cut -d= -f2- | tr -d '\r"'"'" )"
  [ -n "$env_ctd" ] && export CARGO_TARGET_DIR="$env_ctd"
fi

# Keep legacy rustpower_2 runtime.rs synced so setup.py's runtime_fresh check never blocks resuming after a swarm pass.
if [ -f "$ROOT/mods/rustpower_2/native/gen_runtime.py" ]; then
  "$PYTHON" "$ROOT/mods/rustpower_2/native/gen_runtime.py" --check >/dev/null 2>&1 || \
    "$PYTHON" "$ROOT/mods/rustpower_2/native/gen_runtime.py" >/dev/null
fi

"$PYTHON" "$ROOT/scripts/setup.py" --check --skip-smoke
doc_rc=$?
case "$doc_rc" in
  0) echo "[workit] Environment check passed." ;;
  2) echo "[workit] Environment ready for coding/building (note the '!' manual step above for live game tests)." ;;
  3)
    if [ "$DRY_RUN" = 1 ]; then
      echo "[workit] DRY RUN: setup.py --check --skip-smoke returned 3 (would run setup.py --skip-smoke automatically)."
    else
      echo "[workit] Running setup.py --skip-smoke to finish machine setup..."
      "$PYTHON" "$ROOT/scripts/setup.py" --skip-smoke || { echo "ERROR: setup.py failed." >&2; exit 1; }
    fi
    ;;
  *)
    echo "ERROR: Environment check failed (exit $doc_rc). Fix the '✗' items above before running make workit." >&2
    exit 1
    ;;
esac

if [ "$DRY_RUN" = 1 ]; then
  echo ""
  echo "=== [workit] DRY RUN Pipeline (limit_wait=${LIMIT_WAIT_SECONDS}s) ==="
  echo "  1. Swarm port:      bash scripts/qa/run-swarm.sh --until-limit --limit-wait-seconds $LIMIT_WAIT_SECONDS --stop-on-mod-complete ${MOD_ARG:+--mod $MOD_ARG}"
  echo "  2. Name switch:     $PYTHON scripts/rename_mod.py <completed_mod>"
  echo "  3. Asset converter: bash scripts/qa/run-assets.sh --tool $ASSET_TOOL --limit-wait-seconds $LIMIT_WAIT_SECONDS --mod <renamed_mod> --stop-on-mod-complete"
  echo ""
  bash "$ROOT/scripts/qa/run-swarm.sh" --dry-run --limit-wait-seconds "$LIMIT_WAIT_SECONDS" ${MOD_ARG:+--mod "$MOD_ARG"}
  bash "$ROOT/scripts/qa/run-assets.sh" --tool "$ASSET_TOOL" --dry-run --limit-wait-seconds "$LIMIT_WAIT_SECONDS" ${MOD_ARG:+--mod "$MOD_ARG"}
  exit 0
fi

QA_DIR="$ROOT/tmp/qa"
mkdir -p "$QA_DIR"
FINISHED_FLAG="$QA_DIR/.workit-finished-mod"

while true; do
  rm -f "$FINISHED_FLAG"
  echo "=== [workit] Stage 1: Porting mod via make swam-inf (auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit) ==="
  bash "$ROOT/scripts/qa/run-swarm.sh" --until-limit --limit-wait-seconds "$LIMIT_WAIT_SECONDS" --stop-on-mod-complete ${MOD_ARG:+--mod "$MOD_ARG"}
  rc=$?
  MOD_ARG=""
  if [ "$rc" -eq 130 ]; then
    echo "[workit] Interrupted by user."
    exit 130
  fi

  if [ ! -s "$FINISHED_FLAG" ]; then
    echo "[workit] Swarm loop stopped without a newly completed mod (exit=$rc). Exiting."
    exit "$rc"
  fi

  DONE_MOD="$(tr -d '\r\n' <"$FINISHED_FLAG")"
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  echo "=== [workit] Stage 2: Rust-themed rename for $DONE_MOD ==="
  "$PYTHON" "$ROOT/scripts/rename_mod.py" "$DONE_MOD"
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  NEW_MOD="$("$PYTHON" - "$ROOT" "$DONE_MOD" <<'PY'
import json, pathlib, sys
root, old = pathlib.Path(sys.argv[1]), sys.argv[2]
for p in sorted((root / "mods").glob("*/rekkit-release.json")):
    try:
        d = json.loads(p.read_text(encoding="utf-8"))
        if d.get("original_id") == old and d.get("mod_id"):
            print(d["mod_id"])
            raise SystemExit(0)
    except Exception:
        pass
print(old)
PY
)"

  echo "=== [workit] Stage 3: Replacing copied assets for $NEW_MOD (tool=$ASSET_TOOL, auto-wait ${LIMIT_WAIT_SECONDS}s on usage limit) ==="
  bash "$ROOT/scripts/qa/run-assets.sh" --tool "$ASSET_TOOL" --limit-wait-seconds "$LIMIT_WAIT_SECONDS" --mod "$NEW_MOD" --stop-on-mod-complete
  arc=$?
  if [ "$arc" -eq 130 ]; then
    echo "[workit] Interrupted by user."
    exit 130
  fi
  if [ "$arc" -eq 42 ]; then
    echo "[workit] Hit usage/rate limit during asset replacement for $NEW_MOD. Stopping."
    exit 42
  fi

  # Record the renamed mod ID as completed so the next pass advances directly to the next mod.
  touch "$QA_DIR/swarm-completed.txt"
  if ! grep -Fxq "$NEW_MOD" "$QA_DIR/swarm-completed.txt"; then
    printf '%s\n' "$NEW_MOD" >>"$QA_DIR/swarm-completed.txt"
  fi
  "$PYTHON" "$ROOT/scripts/update_readme_progress.py" || true
  echo "=== [workit] Finished $NEW_MOD (ported, renamed, assets converted). Advancing to next mod... ==="
done
