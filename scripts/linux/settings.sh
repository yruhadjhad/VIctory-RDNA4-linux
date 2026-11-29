# VIctory settings for the RX 9070 XT under Wine/Proton, as measured on this branch
# (docs/linux-wine.md has the runs behind each one). Sourced by run.sh; variables already set in the
# environment win, so any of them can be changed per launch: VICTORY_RELAY=1 ./run.sh ...
# SETTINGS=0 skips this file.

# The settings of the original base's scripts/play.ps1 (Belobug/VIctory-Belobug-AMD `rx9070xt`, no longer
# on GitHub; the file is in this history), not -Safe,
# without ray tracing: 575 -> ~300 ms a frame on this base (docs/linux-wine.md, runs 33-34).
: "${VICTORY_TEXTURE_NO_WAIT:=1}" "${VICTORY_RELAY:=2}" "${VICTORY_WIDE_BACK:=1}" "${VICTORY_CARD_REHASH_RUNS:=1}"
: "${VICTORY_JOIN_COPIES:=1}" "${VICTORY_INDIRECT_WINDOW:=1}" "${VICTORY_RELAY_COPY:=1}" "${VICTORY_CARD_STEPS:=2}"
: "${VICTORY_INDIRECT_BATCH:=2}" "${VICTORY_MAP_THREADS:=1}" "${VICTORY_TITLE_PRIORITIES:=0}" "${VICTORY_CARD_AWAKE:=1}"
: "${VICTORY_SHOW_AFTER:=1}" "${VICTORY_D3D12_DRED:=light}" "${VICTORY_SKIP_PIPELINES:=none}"
: "${VICTORY_THIN:=1}" "${VICTORY_JOIN_PARTS:=8}" "${VICTORY_UPLOAD_AHEAD:=1}"
: "${VICTORY_HAIR:=1}"

# With RELAY=2 a few fetched pieces are torn (oily or flat skin, wrong eyes); the check fetches them
# again at no measured cost (avatarmanz/VIctory-7900XTX#13, #138, #148).
: "${VICTORY_FETCH_CHECK:=1}"

# Ambient stand-in without ray tracing, as crossducking/RAZDA4A-XEN sets it. No ,floor: on AMBIENT: night scenes
# stayed lit, the exposure came down and the night sky went black.
: "${VICTORY_AMBIENT:=0.75}" "${VICTORY_AMBIENT_AIR:=1.5}" "${VICTORY_AMBIENT_REFLECT:=1.0}"

# Title buffers of 1 MiB and more keep their copy on the card (16 GB cards default to 4 MiB): 75 -> 67 ms
# standing, ~130 -> ~29 MB compared a frame (idea from Belobug/VIctory-Belobug-AMD#444).
# Alone it costs a few textures in one colour and some artifacts; the MIN_KB line below overrides it.
: "${VICTORY_CARD_BUFFERS_MIN_MB:=1}"
# Every title buffer from 64 KiB on the card, up to 4 GiB of them (Belobug/VIctory-Belobug-AMD#546). On an RX 9070 XT:
# 57-59 ms a frame instead of 59-60, and the one-colour textures of MIN_MB=1 gone; ~14 of 16 GiB of VRAM in use.
# MIN_KB overrides MIN_MB. Lower CARD_BUFFERS_MB on cards with less VRAM.
: "${VICTORY_CARD_BUFFERS_MIN_KB:=64}" "${VICTORY_CARD_BUFFERS_MB:=4096}"

# Shaders' writes into write-combined title memory stay on the card (Belobug/VIctory-Belobug-AMD#477):
# copy-back 27 -> 13 ms, 67 -> 59-61 ms standing.
: "${VICTORY_WC_NO_BACK:=1}"

# Renderer port 1 with its heap given to the card as a dma-buf, its clamps in one pass: ~58 -> ~51 ms standing.
# Needs patches/wine and patches/vkd3d-proton (see patches/README.md); without them set VICTORY_PORT_CONSTANTS=0.
: "${VICTORY_PORT_CONSTANTS:=1}" "${VICTORY_PORT_SECTION:=1}" "${VICTORY_PORT_CONSTANTS_ORDER_BATCH:=1}"
# Windows outside buffers in Resizable BAR VRAM: the house 47.9-49.3 ms a frame vs 52-55 on an RX 9070 XT.
# Needs Resizable BAR; windows go there only while the VRAM budget has room. 0 turns it off.
: "${VICTORY_WINDOWS_BAR_MB:=2048}"

# Left off on purpose (measured here; see docs/linux-wine.md):
#   VICTORY_PORT_GUARD=1, VICTORY_PORT_JOURNAL=1        plastic-looking clothes, waxy skin
#   VICTORY_SUBMIT_FRAMES=2                             no gain, waxy faces
#   VICTORY_PORT_DESCRIPTORS/CBV=1 (#440)               untested with the dma-buf port; the #440 set was slow
#   VICTORY_FIDELITYFX_FRAMEGEN=1, VICTORY_BVH_BUILDER=1  flicker while moving at ~17 fps; ray tracing ~+38 ms
