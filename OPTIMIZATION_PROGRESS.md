# 860M Optimization Campaign Progress

Target: Ryzen AI 7 350, 16 GiB shared system RAM, Radeon 860M, Fedora/Linux, Wine/Proton, VKD3D-Proton, Mesa RADV.

Working branch: `laptop-860m-30fps-memory`
Repository: `yruhadjhad/VIctory-RDNA4-linux`

## Execution constraints and evidence policy

This campaign is being inspected through the connected GitHub repository interface, not a checked-out local worktree. That interface can read and commit source files, but it cannot run this repository's Cargo commands, benchmarks, Linux runtime, AMDGPU telemetry, or the game. Therefore no build, test, Clippy, sanitizer, benchmark, or runtime result will be represented as passing unless it is actually run in a suitable local environment and its output is recorded.

The user-provided runtime evidence is historical and remains the current baseline:
- Approximately 30 FPS initially, then severe degradation to approximately 1.2 FPS.
- GPU memory usage reached about 2,690 MiB against a dynamically reported budget of about 2,700 MiB.
- Texture queue reached about 35,276 entries, with thousands waiting for memory.
- Host-rendered/written copies reached about 1,010 MiB; title-fill copies about 793 MiB.
- Texture refresh work reached about 192 ms/frame.
- AMDGPU logged VM validation / command-submission memory failures, followed by VKD3D Vulkan `VK_ERROR_DEVICE_LOST` and D3D12 device removal.
- The later failure occurred with one submission ahead and one list, so excessive in-flight submission count is not established as the root cause.
- After the crash, system RAM showed about 9.3 GiB available. This post-crash snapshot does not describe peak runtime pressure.

Do not equate system RAM availability, visible VRAM aperture, GTT capacity, DXGI local/non-local budgets, and the runtime's own texture-copy budget. Do not raise `VICTORY_TEXTURE_BUDGET_MB` or `VICTORY_CARD_ROOM_FOR_TARGETS_MB` as a substitute for fixing admission, queueing, residency, and lifetime correctness.

## Stage 1 — Repository and hotspot map

Status: **initial mapping recorded; exhaustive inventory pending local tree access and executable inspection.**

### Architecture map from inspected source and prior verified project context

| Area | Files / symbols | Responsibility and current concern |
|---|---|---|
| GPU resource model and admission | `crates/victory-gpu/src/resource.rs`; `card_has_room()`, `room()`, heap/resource creation, texture footprint | D3D12 resource/heap model, allocation sizing, memory-budget admission. Re-audit local vs non-local budget semantics on UMA; do not assume GTT equals DXGI budget. |
| Host GPU, submission, fences, retirement | `crates/victory-gpu/src/host.rs`; `Host`, submission/fence tracking, `RetiredAt`, `RETIRED`, `bury()` | D3D12 device/queue, submissions, fence completion, deferred object destruction. Verify every retirement path and synchronization invariant. |
| Draw/command recording | `crates/victory-gpu/src/draw.rs` | D3D12 command recording and state filtering; repeated state calls already filtered in prior work. Inspect transient allocation and command-list resource binding density. |
| CPU shadow/mirror memory | `crates/victory-gpu/src/shadow.rs`, `memory.rs`, `watch.rs` | Host-side copies, write-watch tracking, page/mirror synchronization. Need quantify duplicate copies, lock contention, capacity retention, and dirty-range behavior. |
| Texture store / residency / upload | `crates/victory-gpu/src/texstore.rs` and resource/host call sites (exact queue symbols to enumerate) | Texture storage, upload work, residency and memory-pressure response. Prior runtime evidence identifies queue growth and refresh cost as top hotspots. |
| Pipeline/shader cache | `crates/victory-gpu/src/pipeline.rs`; `crates/victory-pipeline/src/cache.rs` | Pipeline/shader lifetime, cache, conversion deduplication. Preserve weak shader table and existing conversion-gate behavior unless evidence identifies a defect. |
| DirectStorage and file/decompression staging | `crates/victory-hle/src/modules/dstorage.rs` | Worker I/O, decompression buffers, command vectors and scratch reuse. Prior work introduced per-worker reuse; inspect bounds and peak retained capacity. |
| Linux profile and launch | `scripts/linux/settings-860m.sh`, `scripts/linux/run.sh`, `scripts/linux/build-run-860m.sh` | 860M settings and repeatable build/launch. Current profile uses 768 MiB texture-copy cap, 1536 MiB target reserve, limited residency, two pool spares, 12 ms texture stage, upload-ahead enabled. |
| Findings / build workflow | `README.md`, `docs/findings.md`, scripts under `scripts/linux/` | Existing measured findings, profiling and reproducibility. Runtime profiling with strace is not valid for FPS comparison. |

### Known prior changes to preserve pending evidence

- Resource admission helper and tests for local reserve, target reserve, pool credit, shared pressure, and missing telemetry.
- Weak-reference shader table and periodic expired-entry pruning.
- D3D12 root-constant and repeated-state filtering.
- Two-frame plus fence/submission resource retirement.
- DirectStorage per-worker scratch/buffer reuse.
- Pipeline conversion deduplication and prefixed hashing without concatenating a temporary input.
- Existing write-watch journal, sharded page-note locks, and reusable per-thread GetWriteWatch buffers.

These are inherited repository changes, not newly revalidated in this campaign.

### Unsafe inventory

Not yet exhaustive. The inspected source includes at least:
- `resource.rs`: Win32/D3D12 feature query and host resource descriptor access.
- `host.rs`: explicit `Send`/`Sync` implementations for the D3D12 host object, plus Windows API calls and pointer/interface operations.
- `draw.rs`, `shadow.rs`, `watch.rs`, `memory.rs`, and DirectStorage: previously identified as high-impact unsafe-audit targets.

No new unsafe code has been added. No claim is made that all unsafe blocks have been enumerated or audited. Stage 2 must build a complete inventory from the checked-out source and inspect every unsafe expression, unsafe function, unsafe trait implementation, FFI boundary, raw pointer, and GPU lifetime boundary.

### Stage 1 verification

- Repository metadata and selected source files fetched from branch `laptop-860m-30fps-memory`.
- Cargo check: **not run** (no local worktree/build environment exposed through the GitHub repository interface).
- Cargo test: **not run** for the same reason.
- Cargo clippy: **not run** for the same reason.
- Benchmarks/runtime: **not run**; require the user's Fedora machine and game.
- Structural impact: documentation only. No change to GPU memory, GTT usage, queue depth, copies, CPU overhead, or unsafe behavior.
- Commit hash: recorded below after this file is committed.

## Stage queue

1. Stage 2 — Complete unsafe inventory and soundness audit. Requires full repository checkout; no unsafe changes until invariants are proven.
2. Stage 3 — Validate UMA memory model and admission accounting in `resource.rs`.
3. Stage 4 — Dynamic budget tracking and pressure-aware admission.
4. Stage 5 — Texture queue ingestion and hard backpressure.
5. Stage 6 — Texture priority, deduplication, stale-job cancellation, and per-frame scheduling budget.
6. Stage 7 — Texture residency accounting and safe eviction/demotion.
7. Stage 8 — Host shadow/mirror deduplication and release policy.
8. Stage 9 — Allocation pool reuse and fence-gated suballocation.
9. Stage 10 — Staging rings, buffer reuse, and zero-fill/copy elimination.
10. Stage 11 — Format conversion and host-copy path audit.
11. Stage 12 — Profiled hot-loop optimization; unsafe fast paths only when measurable and fully encapsulated.
12. Stage 13 — AMDGPU VM validation and command-submission failure investigation.
13. Stage 14 — Fence, synchronization, and retirement audit.
14. Stage 15 — Descriptor and small-buffer overhead.
15. Stage 16 — Unified memory-pressure telemetry and pre-failure snapshots.
16. Stage 17 — Second-pass unsafe, retention, and stress audit.
17. Stage 18 — Re-scan and add evidence-driven stages.
18. Stage 19+ — To be generated from actual code findings and benchmark/profile evidence; do not declare the campaign complete while high-impact paths remain uninspected.

## Rejected / unproven approaches

- Blindly raising the 768 MiB texture-copy cap or 1536 MiB target reserve: rejected as a root-cause fix because the previous run reached the reported driver budget and had a rapidly growing queue.
- Blindly increasing GPU submission concurrency: rejected because the latest failure occurred with one submission ahead and one command list.
- Assuming post-crash free RAM proves the GPU had sufficient allocation capacity: rejected; it is not a peak capture and does not describe DXGI budgets or VM mapping constraints.
- Treating FSR4 pipeline deserialization fallback messages as the cause of device loss: unproven; investigate separately, but the established terminal error is Vulkan device loss after AMDGPU submission/VM errors.

## Required local verification protocol for each implementation stage

Run from the repository root after each stage:
```bash
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
Also run any repository-defined benchmarks and focused tests discovered during Stage 1/2. Record exact commands, exit status, warnings, test counts, and hardware/runtime conditions. Then perform an actual game run and capture pre-failure memory/queue telemetry before claiming runtime improvement.
