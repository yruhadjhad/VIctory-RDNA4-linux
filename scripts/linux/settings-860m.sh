# Conservative shared-memory profile for low-memory AMD APUs such as Radeon 860M.
#
# This is a starting point, not a benchmarked guarantee. It deliberately avoids the
# RX 9070 XT-specific allocations and the patched-Wine dma-buf renderer port.
# Any value already supplied by the caller wins.

# Enable the runtime's existing RAM/commit-pressure admission control. On a 16 GiB
# host this throttles speculative texture uploads and releases idle staging blocks.
: "${VICTORY_RESIDENCY:=1}" "${VICTORY_RESIDENCY_LIMITED:=1}"

# Shared system memory is not dedicated VRAM. Keep card-side buffer mirrors modest:
# only copy large title buffers, cap their copies, and leave room for render targets.
: "${VICTORY_CARD_BUFFERS_MIN_MB:=16}" "${VICTORY_CARD_BUFFERS_MIN_KB:=16384}"
: "${VICTORY_CARD_BUFFERS_MB:=256}"
: "${VICTORY_CARD_ROOM_FOR_TARGETS_MB:=1536}"

# Cap host-side copies of title-filled textures so they can be swept instead of
# growing without bound. This does not cap the game's own allocations.
: "${VICTORY_TEXTURE_BUDGET_MB:=1024}"

# Reduce speculative texture-block lookahead. Keep the pool itself enabled because
# disabling it causes many more individual GPU allocations during world loading.
: "${VICTORY_RIPE_BLOCKS:=2}"

# The fast port-1 path requires custom Wine and vkd3d-proton patches. Do not enable
# it on a stock Proton/UMU installation.
: "${VICTORY_PORT_CONSTANTS:=0}" "${VICTORY_PORT_SECTION:=0}"
: "${VICTORY_PORT_CONSTANTS_ORDER_BATCH:=0}"
: "${VICTORY_WINDOWS_BAR_MB:=0}"

# Start at a conservative render size. Caller-supplied values can raise it.
: "${GAMESCOPE_W:=1280}" "${GAMESCOPE_H:=720}"
: "${GAMESCOPE_MODE:=windowed}"

# Frame generation and the PC FSR4 path need extra components and are not part of
# the initial compatibility baseline.
: "${VICTORY_FIDELITYFX_FRAMEGEN:=0}"
: "${VICTORY_FSR_4K:=0}"
