# VIctory on Linux, Windows and RDNA hardware

A fork of [VIctory](https://github.com/Marvisak/VIctory), a compatibility layer that runs an Xbox
Series title on a PC from files the user supplies. This fork runs it **on Linux under Wine/Proton, on
an AMD RDNA 4 card**. It is "playable", check the frame time table for more information.

**Upstream is [Marvisak/VIctory](https://github.com/Marvisak/VIctory)**: fixes are taken from there,
and changes meant for everyone go there as pull requests. The tree started from
Belobug/VIctory-Belobug-AMD with avatarmanz/VIctory-7900XTX's fixes.

**This repository contains no game files, code or assets.** You need your own copy of the game. It is
not affiliated with or endorsed by the game's developer or publisher.

## Where it stands (2026-11-28)

Tested on one machine:

| Part | Setup |
|---|---|
| CPU | AMD Ryzen 9 5950X (16 cores, 32 threads) |
| GPU | AMD Radeon RX 9070 XT, 16 GB (GFX1201) |
| RAM | 32 GB, plus swap |
| OS | Fedora 44, kernel 7.3.6, KDE Plasma on Wayland |
| Driver | Mesa 26.2.8 RADV |
| Wine | Proton Experimental `experimental-11.0-20261112` with the view-tree wineserver and [`patches/wine`](patches/README.md), in gamescope |
| Direct3D 12 | vkd3d-proton's `d3d12core.dll` with dxil-spirv `b540c8a2` and [`patches/vkd3d-proton`](patches/README.md) |
| Upscaler | PC FSR 4.1.2: 1920x1080 inside, 3840x2160 out |

| Scene | Frame time |
|---|---|
| Standing in the house (~7,100 draws) | 52-54 ms (19 fps) |
| Walking in the house, camera turning (3,000-8,500 draws) | 48-66 ms (15-21 fps) |
| Driving (~4,600-6,800 draws) | 63-79 ms (13-16 fps) |
| Standing outdoors (~6,500-8,700 draws) | 56-60 ms (17-18 fps) |
| Busy outdoor scenes (~7,500-9,500 draws) | 80-86 ms (12 fps) |
| Memory | game process 14-16 GB resident |

Frame generation (`VICTORY_FIDELITYFX_FRAMEGEN=1`) works and roughly doubles the shown frames, but at
this frame rate it flickers while moving, so it is off for now.

Known to be wrong: ~330 draws a frame are dropped (the ray-tracing builder is off), so indoor light is
an approximation; loading the world takes over 40 s, and memory grows with play time.

## Additional target: Ryzen AI 7 350 / Radeon 860M

The Linux-first low-memory profile also targets this 16 GiB UMA laptop:

| Part | Setup |
|---|---|
| CPU | AMD Ryzen AI 7 350 (8 cores / 16 threads, Zen 5 / Zen 5c) |
| GPU | AMD Radeon 860M integrated graphics (RDNA 3.5, GFX1150) |
| Memory | 16 GiB system memory shared by Fedora, the CPU, Wine and the GPU |
| OS | Fedora KDE Plasma on Wayland |
| Runtime | UMU-Proton / Wine + VKD3D-Proton + Mesa RADV |
| Build | Rust MSVC target via cargo-xwin (`x86_64-pc-windows-msvc`) |

This is an optimization target, **not a completed performance benchmark**. The RX 9070 XT
measurements above must not be treated as expected 860M performance. The 860M profile
is in [`scripts/linux/settings-860m.sh`](scripts/linux/settings-860m.sh); it limits
speculative texture work, retained staging/pool memory, DirectStorage worker count and
idle command-prelude retention. A stable 30 FPS and a 6–8 GiB resident-memory ceiling
remain goals to validate on the laptop.

The same Win32 executable remains the intended runtime on native Windows and under
Wine/Proton on Linux. Linux-specific launch and memory policies are kept in the Linux
scripts/profile; shared Rust code continues to target Windows MSVC.

The separate Windows desktop validation target is a Ryzen 7 7800X3D, 32 GiB DDR5 and
Radeon RX 7900 XT. It is not represented as tested by the measurements above.


### D3D12 state filtering and deferred destruction

The command-list state cache suppresses redundant PSO, root-signature, descriptor-heap,
render-target, root-constant, topology, viewport, scissor, blend, stencil and depth-bound
updates. Root-constant payload storage is reused per root parameter and invalidated when
the host root signature or command list changes.

Host resources and COM objects are retired against two independent clocks: the last
possibly using submission must have completed, and two full frames must have elapsed
(`VICTORY_BURY_FRAMES=2`). An optional `VICTORY_BURY_LAG` adds a submission-count grace
period; the 860M profile sets it to zero so high submission rates do not retain resources
for an unbounded number of frames. This policy applies to native Windows and Wine/Proton.

The write-watch journal already uses sharded page-note locks, submission-wide ahead
queries, and reusable per-thread GetWriteWatch answer buffers. Diagnostics builds already
record GetWriteWatch duration and call counts. The pipeline library also already releases
mapped-file pages after quiet periods, while shader-cache entries are weakly held and
pruned. Those mechanisms are being audited and measured before deeper redesign.

### Profile Wine/Proton syscall and synchronization overhead

Before changing Wine synchronization or memory-mapping behavior, capture a syscall summary
for the full Proton/Wine process tree:

```bash
bash scripts/linux/profile-wine-syscalls.sh
```

The report is written to `~/Games/victory/logs/wine-syscalls-*.log`. It summarizes
futex, GPU ioctl, virtual-memory, file I/O, event and process syscalls. This is a
diagnostic run only: ptrace adds overhead, so do not compare its FPS to normal runs.
Use the syscall counts and wall-time totals to choose a hot path, then benchmark again
without tracing. Set `STRACE_SYSCALLS=futex,ioctl,mmap,mprotect,munmap` to narrow it.

## How to run it on Linux

Built on Linux with [cargo-xwin](https://github.com/rust-cross/cargo-xwin); no Windows machine needed.

```bash
git clone https://github.com/anoyarou/VIctory-RDNA4-linux
cd VIctory-RDNA4-linux
cp victory.example.toml victory.toml      # then set your paths, outside this folder
scripts/linux/build-xwin.sh --diag
```

What you need (Proton, the patches, the DLLs), the launch command and the settings that matter:
**[docs/linux-wine.md](docs/linux-wine.md)**. Scripts: [scripts/linux/](scripts/linux/README.md).
Optional PlayStation button prompts: [docs/playstation-prompts.md](docs/playstation-prompts.md).
Finding a picture fault by capturing and replaying a frame: [docs/replay.md](docs/replay.md).

## Credits

This is a tree of other people's work with a little on top. The history is kept, and commits taken
from elsewhere name the commit and its author.

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its contributors: the loader, the
  runtime services, the Direct3D 12 back end and the shader recompiler.
- **avatarmanz/VIctory-7900XTX**: the base of this branch (how it differs, measured on Windows:
  [docs/findings.md](docs/findings.md)), and the Linux testers' pull requests and reports
  (#13, #59, #111, #148, #166, #200 and others); the face fix of #114 with Beqren's raw typed loads.
- **beloooo (Belobug/VIctory-Belobug-AMD)**: the RX 9070 XT fixes and HUD (`81ebb7b`, `e942896`),
  prelude texture uploads (`5d6bd84`), the FSR 4.1.2 bridge (`cd8dfc0`), the ambient light idea and
  pipeline workers, and work by romainhedouin.
- **tippythetaidum** (fxceless/victory-fork#927): the half views that make faces right on Radeon;
  **bordersky/victory-linux** and **Fedalv** for testing the face pieces together under Linux.
- **borntofrag34**: the Wine branch of avatarmanz/VIctory-7900XTX#440; **LloydNicholson**: the plant fix
  (#437); **icecreammule277-dot**: `VICTORY_WC_NO_BACK` (Belobug/VIctory-Belobug-AMD#477); the authors of
  avatarmanz/VIctory-7900XTX#423, #429, #443, #446, #447, #448 and Belobug/VIctory-Belobug-AMD#512, #518.
- **[Slaktarn700/SlaktarnVI](https://github.com/Slaktarn700/SlaktarnVI)**: FSR frame generation and its
  UI-layer split (`e5b0dc81`); **[MTrv0/VIctory-AMD-UM](https://github.com/MTrv0/VIctory-AMD-UM)**: stale
  texture slots brought up to date (`0074263a`); **[crossducking/RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN)**:
  the lighting settings.
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**: invismann's mesh-record fix (#996)
  and seabed-dev's page-table fix (#1183) for the black sand, regiumlepidi's placed-view leak fix (#58, from
  project-flamingo and Vice-Tay), the large write-watched allocations of #1038; **kilolimaVI**: wave32 lane masks on
  64-lane AMD waves (Marvisak/VIctory#3556).
- **[maren-halv/VIctory-Fast](https://github.com/maren-halv/VIctory-Fast)**: watch-journal and heap-pass
  changes (`79a92c7`, `7da8eb5`).
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**, **[DexNom/VIctory](https://github.com/DexNom/VIctory)**,
  **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**,
  **[myokex/victory-amd](https://github.com/myokex/victory-amd)** (with Spexivus, joroyt, tightfall and
  Joshua Odom), **Geckomacabre** and **cxy0072019-sketch**: fixes carried through the base.
- **[HansKristian-Work/dxil-spirv](https://github.com/HansKristian-Work/dxil-spirv)** and
  **vkd3d-proton**: the shadow-pipeline fix (`694cc674`) and FSR 4 under Vulkan.
- **Kenney** and **Xelu** (both CC0): the PlayStation prompt art `victory glyphs` builds; not stored here.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only) was read for how the title behaves under another
  layer; none of its code is here.
- This fork's changes were made with [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE); the one file not covered is named in
[docs/asset-policy.md](docs/asset-policy.md).
