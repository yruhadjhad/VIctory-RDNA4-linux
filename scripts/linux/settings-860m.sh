# Low-memory APU profile for Ryzen AI 7 350 / Radeon 860M and 16 GiB system RAM.
#
# Target: stable frame pacing near 30 FPS at reduced rendering quality. This is
# deliberately conservative about shared-memory growth. It is not a guarantee
# of 30 FPS; the title's own workload and the 860M's GPU throughput still apply.
# Caller-supplied values win, so each setting can be overridden per launch.

# Use the Series S device/memory model where the title supports it. Set
# VICTORY_CONSOLE=series-x to compare against the original Series X profile.
: "${VICTORY_CONSOLE:=series-s}"

# The game's actual output-size patch, not just the Gamescope window size.
: "${VICTORY_OUTPUT:=1920x1080}"
: "${VICTORY_RENDER_SCALE:=0.5}"
: "${GAMESCOPE_W:=1920}" "${GAMESCOPE_H:=1080}"
: "${GAMESCOPE_MODE:=windowed}"

# Start host-memory admission earlier on a 16 GiB machine. The runtime uses
# the stricter limited-host thresholds and smaller per-frame texture budget.
: "${VICTORY_RESIDENCY:=1}" "${VICTORY_RESIDENCY_LIMITED:=1}"

# Keep no more than two empty 64 MiB texture or staging blocks. The default
# high-end policy can retain up to 4 GiB of empty texture blocks when the card
# appears to have room, which is not appropriate for a shared-memory APU.
: "${VICTORY_POOL_SPARES:=2}"
# Keep a small idle command-prelude cache; active lists are unaffected.
: "${VICTORY_PRELUDES_KEPT:=32}"
# Retire Win32/D3D12 resources only after their last fence and two full frames.
: "${VICTORY_BURY_FRAMES:=2}"
: "${VICTORY_BURY_LAG:=0}"

# Reserve CPU capacity for the renderer and Wine/VKD3D submission threads.
# Override with VICTORY_DSTORAGE_WORKERS=... when measuring other values.
: "${VICTORY_DSTORAGE_WORKERS:=6}"
: "${VICTORY_DSTORAGE_SCRATCH_KEEP_MB:=16}"
: "${VICTORY_RIPE_BLOCKS:=2}"

# Limit duplicated host copies of title-filled textures. This is not a cap on
# the title's own allocations, but it bounds one additional source of growth.
: "${VICTORY_TEXTURE_BUDGET_MB:=768}"
: "${VICTORY_CARD_ROOM_FOR_TARGETS_MB:=1536}"

# Avoid three-times catch-up bursts. Keep the per-pass upload window short so
# speculative texture work cannot monopolize a frame while memory is tight.
: "${VICTORY_TEXTURE_CATCHUP:=0}"
: "${VICTORY_TEXTURE_STAGE_MS:=12}"

# Keep card-side mirrors modest on shared system memory. MIN_KB takes
# precedence over MIN_MB; 16384 KiB means only buffers >=16 MiB are mirrored.
: "${VICTORY_CARD_BUFFERS_MIN_MB:=16}" "${VICTORY_CARD_BUFFERS_MIN_KB:=16384}"
: "${VICTORY_CARD_BUFFERS_MB:=256}"

# Retain the generally useful CPU-side optimizations from the measured profile.
# The custom Wine/VKD3D renderer-port path remains disabled below.
: "${VICTORY_THIN:=1}" "${VICTORY_RELAY:=2}" "${VICTORY_WIDE_BACK:=1}"
: "${VICTORY_CARD_REHASH_RUNS:=1}" "${VICTORY_JOIN_COPIES:=1}"
: "${VICTORY_INDIRECT_WINDOW:=1}" "${VICTORY_RELAY_COPY:=1}"
: "${VICTORY_CARD_STEPS:=2}" "${VICTORY_INDIRECT_BATCH:=2}"
: "${VICTORY_MAP_THREADS:=1}" "${VICTORY_SHOW_AFTER:=1}"
: "${VICTORY_UPLOAD_AHEAD:=1}" "${VICTORY_FETCH_CHECK:=1}"
: "${VICTORY_WC_NO_BACK:=1}" "${VICTORY_HAIR:=1}"

# Renderer port 1 requires the project's custom Wine and VKD3D patches.
# Do not enable it with stock UMU-Proton.
: "${VICTORY_PORT_CONSTANTS:=0}" "${VICTORY_PORT_SECTION:=0}"
: "${VICTORY_PORT_CONSTANTS_ORDER_BATCH:=0}"
: "${VICTORY_WINDOWS_BAR_MB:=0}"

# These optional paths add complexity or memory pressure and are not part of
# the initial low-memory baseline.
: "${VICTORY_FIDELITYFX_FRAMEGEN:=0}"
: "${VICTORY_FSR_4K:=0}"
