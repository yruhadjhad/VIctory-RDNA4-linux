#!/usr/bin/env bash
# Build the diagnostic VIctory binary and launch it with the conservative 860M profile.
# Override TITLE_EXE, PROTON_DIR, WINEPREFIX, VICTORY_DIR, or REPO_DIR if needed.
set -Eeuo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="${REPO_DIR:-$(cd "$SCRIPT_DIR/../.." && pwd)}"
TITLE_EXE="${TITLE_EXE:-$HOME/Downloads/game/game_scarlett_master.exe}"
VICTORY_DIR="${VICTORY_DIR:-$HOME/Games/victory}"
PROTON_DIR="${PROTON_DIR:-$HOME/.local/share/Steam/compatibilitytools.d/UMU-Proton-10.0-4}"
WINEPREFIX="${WINEPREFIX:-$HOME/Games/umu/umu-default}"

for required in "$REPO_DIR/Cargo.toml" "$REPO_DIR/scripts/linux/build-xwin.sh" "$REPO_DIR/scripts/linux/run.sh" "$REPO_DIR/scripts/linux/settings-860m.sh" "$TITLE_EXE" "$PROTON_DIR/files/bin/wine"; do
    if [ ! -e "$required" ]; then
        echo "Missing required path: $required" >&2
        exit 1
    fi
done

mkdir -p "$VICTORY_DIR/logs"

# Keep the cross-build from competing too aggressively with the 16 GiB APU host.
# Set this before invoking cargo-xwin, not after the build has already finished.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

echo "===== Building diagnostic VIctory binary ====="
echo "Repository: $REPO_DIR"
echo "Title:      $TITLE_EXE"
echo "Proton:     $PROTON_DIR"
echo "Prefix:     $WINEPREFIX"
bash "$REPO_DIR/scripts/linux/build-xwin.sh" --diag --deploy-dir "$VICTORY_DIR"

export TITLE_EXE VICTORY_DIR PROTON_DIR WINEPREFIX
export VICTORY_SETTINGS_FILE="$REPO_DIR/scripts/linux/settings-860m.sh"
export GAMESCOPE=0
export WINEDEBUG="${WINEDEBUG_OVERRIDE:--all}"
export VICTORY_D3D12_DEBUG="${VICTORY_D3D12_DEBUG:-0}"
export RUST_BACKTRACE=1

LOG_FILE="$VICTORY_DIR/logs/860m-diag-$(date +%Y%m%d-%H%M%S).log"
echo
echo "===== Launching game ====="
echo "Settings: $VICTORY_SETTINGS_FILE"
echo "Log:      $LOG_FILE"
echo "Gamescope disabled for this stability test."
echo "Press Ctrl+C to stop the game."

set +e
bash "$REPO_DIR/scripts/linux/run.sh" "$@" 2>&1 | tee "$LOG_FILE"
status=${PIPESTATUS[0]}
set -e

echo
echo "Game process exit status: $status"
echo "Launch log: $LOG_FILE"
exit "$status"
