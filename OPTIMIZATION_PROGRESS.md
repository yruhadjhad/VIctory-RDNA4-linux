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

Status: **repository tree enumerated; architecture map expanded; unsafe inventory still pending.**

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

- Repository tree fetched from branch `laptop-860m-30fps-memory`: 316 files total, including 260 Rust source files. Relevant GPU texture, descriptor, resource, residency, pool, submission, shadow, and staging modules were identified.
- Cargo check: **not run** (no local worktree/build environment exposed through the GitHub repository interface).
- Cargo test: **not run** for the same reason.
- Cargo clippy: **not run** for the same reason.
- Benchmarks/runtime: **not run**; require the user's Fedora machine and game.
- Structural impact: documentation only. No change to GPU memory, GTT usage, queue depth, copies, CPU overhead, or unsafe behavior.
- Commit hash: `22955934df4aa09b4b04c74d8ee7e3259b5cee9f`.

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


## Campaign execution update — preparatory queue fixes

The user explicitly authorized source optimization without waiting for local-machine verification. Work will continue on source-level correctness, tests, bounded data structures, and static reasoning. No claim of successful Cargo execution or hardware performance is made.

The following queue-focused fixes were committed early while mapping the relevant code. They are recorded as preparatory implementation, not as a claim that the earlier-numbered stages are complete.

### Preparatory Stage 5 — Speculative upload-ahead queue admission

Status: **implemented; tests added; not executed locally.**

Files/functions:
- `crates/victory-gpu/src/texture/ahead.rs`
- Added `reserve_in()`, `reserve()`, `release_in()`, and `release()`.
- `claim()` now atomically reserves the exact staging byte count after the staging footprint is known.
- Added a hard cap of 512 pending/in-flight jobs in addition to the existing byte ceiling.
- `finish()` releases both byte and job reservations.

Commits:
- Implementation: `312df70f7fac38b771004b2bcce261768a81004e`
- Follow-up syntax correction: `fce432627d40c21782137acc5970bc1976ba9d66`

Structural impact:
- Closes the load-then-fetch_add race where multiple concurrent claimers could all pass the same pre-check and oversubscribe the upload-ahead byte budget.
- Caps tiny-job accumulation at 512 jobs; byte cap remains 32 MiB on limited-host mode and 96 MiB otherwise.
- Bounds only the speculative upload-ahead queue, not the main descriptor texture queue that produced the 35,276-slot runtime observation.
- No measured change to GPU memory, GTT, frame time, or CPU overhead. The change bounds host staging/job admission and should reduce worst-case queue retention.
- No unsafe code added or modified.
- Tests added: byte/job cap and concurrent reservation oversubscription.
- Verification: not run locally by explicit user direction.

### Preparatory Stage 6 — Bounded texture backlog ordering

Status: **implemented; stress-style unit test added; not executed locally.**

Files/functions:
- `crates/victory-gpu/src/descriptor/host.rs`
- `TextureQueue::in_order()`

Changes:
- Preserve priority for previously inspected entries.
- Preserve the existing newest/oldest alternation for fresh entries.
- Use `select_nth_unstable_by` to select only candidates that can be returned, then sort the bounded selection rather than sorting every due entry.
- Add a 20,000-entry backlog ordering test.

Commits:
- Implementation: `a8aca2aa2687b2b00d07e13335247ff21628edce`
- Follow-up oldest-tail selection correction: `54ed58955fb832bfd2373818470ba830f320219c`

Structural impact:
- Changes ordering work from sorting the entire due set to linear partition plus sorting at most the requested result count (normally 4,096), while preserving the intended selection policy.
- The current `all_due()` still scans and materializes all due entries. That is a remaining hotspot for a later incremental-index stage.
- No GPU/GTT/copy impact expected directly. Potential CPU and temporary sort-work reduction is structural only, not benchmarked.
- No unsafe code added or modified.
- Verification: not run locally by explicit user direction.

### Preparatory Stage 7 — Stale full-card hold cleanup

Status: **implemented; regression test added; not executed locally.**

Files/functions:
- `crates/victory-gpu/src/descriptor/host.rs`
- `TextureQueue::insert()`
- `TextureQueue::take_out()`

Changes:
- A new slot write removes any prior full-card hold for that slot.
- Removing/completing a slot also removes its held entry immediately.
- Added a test covering rewrite and completion cleanup.

Commits:
- Implementation: `d8467ad7786d4dbe4dacee1c707bd87c6c552be7`
- Test correction: `ac9a2b87af938c51949c86a066f783ab34ed2ab0`

Structural impact:
- Prevents stale entries in `TextureQueue::held` from retaining slot indices until a future card-room event. If the card never regains room, those stale entries no longer accumulate after the associated slots are rewritten or completed.
- The map is still bounded by slot indices, but now tracks only active holds.
- No direct GPU/GTT/copy impact. Small host-memory retention reduction; no measured amount.
- No unsafe code added or modified.
- Verification: not run locally by explicit user direction.

## Newly discovered bottlenecks and generated stages

These are appended to the roadmap; they do not replace the original 18 stages.

19. **Incremental due-queue indexing and census** — `TextureQueue::all_due()` scans every queued slot and builds full due vectors before selecting at most 4,096. Investigate a due-frame index or bounded selection during traversal, plus cached/incremental census counters. Preserve newest/oldest fairness and all recheck semantics.
20. **Upload-ahead worker failure semantics** — `Worker::work()` logs a failed `copy()` but currently calls `finish(jobs)` unconditionally. Audit failure points before and after command execution/fence signal. Never mark a texture uploaded or release resources as though a copy succeeded when the completion state is unknown. Distinguish safe pre-submit fallback from device-loss/in-flight cases.
21. **Texture staging map retention and lock contention** — inspect `texture::STAGING`, per-thread scratch, `texlate::PARTLY`, descriptor `WAITING`/`SHORT`, and resource teardown paths for stale keys, high-water capacities, and lock hold times.
22. **Complete unsafe inventory across the 260 Rust files** — enumerate every unsafe block, unsafe function, unsafe trait implementation, raw pointer conversion, FFI entrypoint, and GPU lifetime boundary. Group by subsystem and audit all invariants before any new unsafe fast path.
23. **GPU resource admission telemetry consistency** — trace how DXGI local/non-local budgets, AMDGPU GTT, pool credits, buffer mirrors, target reserves, and resource-kind counters are sourced and combined. Do not infer GTT capacity from DXGI non-local budget or treat the two as interchangeable.
24. **Descriptor-slot and resource-owner retention** — audit per-slot kept resource references, table lifetimes, and stale descriptor maps; ensure resource references are released only after both title slot replacement and GPU fence completion.
25. **Host-copy refresh batching and dirty-span coalescing** — inspect shadow/watch/copy paths for overlapping ranges, redundant refreshes, repeated map/unmap, and copy amplification. Preserve byte-exact title-visible semantics.
26. **Pipeline creation/fallback overhead isolation** — inspect pipeline cache misses, FSR4 deserialize fallback handling, shader compilation scheduling, and first-bind stalls. Keep correctness and avoid treating cache fallback warnings as the device-loss cause without evidence.
27. **Allocation-failure recovery state machine** — audit E_OUTOFMEMORY, failed resource creation, upload retry windows, partial staging setup, and device-removed propagation. Ensure failed allocations do not leave stale state or mark incomplete resources ready.
28. **Pool fragmentation and free-range complexity** — audit `Ranges`, texture/staging pools, coalescing, block retention, and worst-case search complexity. Add adversarial fragmentation tests and bounded spare policies.
29. **Per-frame work budget fairness** — inspect early texture passes, bake exceptions, catch-up multipliers, and pass time/byte budgets. Ensure required visible work cannot be starved by repeated high-priority stale entries and speculative work stops under pressure.
30. **Second full copy-path inventory** — map all title-to-host, host-to-title, readback, staging, mirror, detile, format-conversion, and bounce-buffer copies; classify unavoidable vs duplicate and add counters for bytes and allocations.
31. **Stress and adversarial queue tests** — cover repeated slot rewrite/hold/remove cycles, 100k-entry queues, tiny texture storms, simultaneous upload claims, device-loss interruption, and long-lived pool churn.

## Current ordering checkpoint

- Stage 1: tree and architecture map recorded; inventory not yet exhaustive.
- Stage 2: pending.
- Stage 3: pending.
- Stage 4: pending.
- Preparatory implementations corresponding to Stages 5, 6, and 7 have been committed before completing Stages 2–4; this sequencing deviation is explicit.
- Stages 8–18: pending.
- Generated Stages 19–31: queued from source findings above.



## Stage 2 — Unsafe soundness audit (partial)

Status: **high-risk GPU/FFI paths inspected; repository-wide audit remains in progress.**

The user explicitly directed that local-machine verification should not block source work. Accordingly, this campaign continues with repository inspection, static reasoning, defensive tests, and commits. Cargo execution and hardware measurements are not prerequisites for continuing, but they remain unclaimed.

### Initial unsafe occurrence inventory

The following counts are source lines containing the token `unsafe`, not counts of distinct unsafe blocks. They include comments and unsafe function declarations and must not be presented as a final block count.

| File | Lines containing unsafe |
|---|---:|
| `crates/victory-gpu/src/host.rs` | 173 |
| `crates/victory-gpu/src/watch.rs` | 148 |
| `crates/victory-gpu/src/indirect.rs` | 136 |
| `crates/victory-gpu/src/resource.rs` | 91 |
| `crates/victory-gpu/src/shadow.rs` | 61 |
| `crates/victory-gpu/src/texture.rs` | 56 |
| `crates/victory-gpu/src/draw.rs` | 46 |
| `crates/victory-gpu/src/descriptor.rs` | 36 |
| `crates/victory-gpu/src/pool.rs` | 23 |
| `crates/victory-gpu/src/memory.rs` | 20 |
| `crates/victory-gpu/src/texture/ahead.rs` | 16 |

This is a targeted first pass, not the full 260-file inventory.

### Invariants inspected

- `host.rs`: `Host` Send/Sync rests on free-threaded D3D12 interfaces; its event handle is serialized by `submitted`. `Retired` contains reference-counted D3D12 objects and is moved between retirement shards, not accessed through raw pointers.
- `texture.rs`: `Staging` contains a mapped upload pointer and title-memory pointer. Its current Send/Sync comments rely on serialized staging refresh through `last`, unique ownership of each staging piece, and title memory being read-only to this code. This invariant needs call-site verification across all submission paths; it is not yet certified repository-wide.
- `texture.rs`: `Through` holds a D3D12 buffer and immutable copy footprints; Send/Sync relies on it being recorded as a copy source/destination and retained by the relevant owners.
- `memory.rs`: `Memory` owns the mappings and is only accessed behind the static mutex. Directory and fault pointers are derived from those mappings; page indices are expected to be validated before `entry()`.
- `pool.rs`: `Upload`'s mapped pointer is protected by the staging pool mutex for allocation and by unique returned pieces for writes. The custom `Reclaim` COM object uses a static function table and an atomic reference count; its final release reconstructs the Box created by `Box::into_raw`.
- `watch.rs`: `Bits` publishes lazily allocated boxed atomic-word arrays through Acquire/AcqRel atomics and intentionally never frees them. Losing CAS allocations are reconstructed and dropped; published pointers remain valid for process lifetime.
- `shadow.rs`: `copy_wide` requires disjoint valid source/destination ranges for the full length and partitions them into disjoint scoped-thread chunks. AVX2 paths use unaligned loads and require equal, whole-dword slices plus runtime AVX2 detection.
- `descriptor.rs`: raw heap pointers in `SHADER_HEAPS` are dereferenced while holding the read lock; heap destruction must take the corresponding write lock before freeing. This is the lifetime invariant for the pointer registry.
- `draw.rs`: the local `Shared<'a>` Sync wrapper only exposes immutable `Heap::handle` reads while the referenced heap remains alive through the parallel look pass.
- `victory-hle/src/modules/dstorage.rs`: COM instance pointers are created from Box allocations and reclaimed on the final reference. File paths are caller-provided NUL-terminated UTF-16 pointers per the Win32 ABI; output helpers must reject null output pointers.

### Stage 2 defensive fix

File:
- `crates/victory-gpu/src/resource.rs`
- `allocation_info()`
- `allocation_info2()`

Fix:
- Reject null output pointers without dereferencing them.
- Avoid constructing zero-length slices from arbitrary non-null dangling description pointers.
- Return the documented unknown-size sentinel for a null description pointer with a nonzero count.
- Added a unit test for null outputs, zero-length dangling inputs, and null descriptions.

Commits:
- Implementation: `1d3c87b91049bc310cd27040f5b462bf2532507b`
- Tests: `91424feb0a59ed27bd337391f51a462e56d4264a`
- Test borrow correction: `c0807e3d2672b32106730a113f20985c98880062`

No new unsafe code was introduced. The new unsafe writes are narrowly scoped after explicit null checks and have adjacent safety comments. Tests were added but not executed, per the user's instruction to continue without waiting for local-machine checks.

### Remaining Stage 2 work

- Enumerate and inspect unsafe blocks in all remaining Rust files, including HLE COM vtables, loader hooks, shader translation, indirect command recording, descriptor host methods, and all host submodules.
- Verify every `unsafe impl Send/Sync` against all fields and all call sites, not only the type's immediate methods.
- Verify all raw-pointer output arrays, zero-length slices, pointer arithmetic, COM reference counts, mapped upload pointers, and GPU resource retention through fence completion.
- Do not add new unsafe fast paths until this audit and a measured hot-path justification exist.



### Stage 20 — Upload-ahead failure semantics and publication race

Status: **implemented conservatively; static review only.**

Files/functions:
- `crates/victory-gpu/src/texture/ahead.rs`
  - `claim()`, `send()`, `listed()`, `Worker::work()`, `finish()`
  - Added a global copy-queue failure latch and retained failed worker objects.
- `crates/victory-gpu/src/texture.rs`
  - `upload_from()` now skips a competing graphics-list upload when the copy queue has completed or still owns the pending upload.

Commits:
- Publication/fallback synchronization: `4376e8a831cee2b89cac20019ab19fd44fc0731a`
- Avoid duplicate list upload: `aa8e891b5f82a8514b2099b792ebcc5e4319cadb`
- Do not mark failed copies complete; pin worker resources: `a16b2251b1c298698e685489c7d6fbc6ec175b91`

Findings and behavior:
- Before this change, `claim()` set PENDING before constructing and publishing the job. A concurrent list could observe PENDING before the job appeared in `ON_THEIR_WAY`, fail to wait for it, and record a competing upload.
- `listed()` now waits for PENDING to become DONE or LISTED, including the pre-publication window. Claim failure paths notify waiters. A list no longer races a copy-queue upload for the same texture.
- Before this change, `Worker::work()` logged a failed `copy()` and unconditionally called `finish()`. That marked the texture uploaded, released its staging reservation, invoked descriptor-flip callbacks, and dropped resource references even though the copy had not been confirmed complete.
- The worker now calls `finish()` only after the command queue submission and blocking fence completion both succeed. On any copy/fence error, it latches the upload-ahead path failed and retains the worker plus all jobs still held by `ON_THEIR_WAY`/`QUEUE`. This intentionally favors lifetime safety over recovery: completion is unknown, so the runtime must not claim success or release potentially in-flight resources. Further speculative uploads are disabled.
- This failure path can retain up to the bounded pending set until process exit. It is a fail-safe for device-loss conditions, not a recovery mechanism. A future stage must distinguish definitely pre-submit failures from post-submit/unknown-completion failures before implementing fallback.
- No GPU memory or GTT savings are claimed. Queue cardinality remains bounded by 512 jobs and the existing byte cap. The main texture queue is unaffected.
- No unsafe code added. Worker retention relies on the existing `unsafe impl Send for Worker` and the worker's thread-exclusive command allocator/list/fence ownership.
- Verification: not executed locally by explicit user direction.

### Stage 2 audit checkpoint

The high-risk source review and the defensive FFI patch above are committed, but Stage 2 remains **in progress**. The audit has not yet covered all unsafe blocks in all 260 Rust files. The line-count inventory above is partial. No blanket claim of unsafe soundness is made.



### Stage 2 unsafe audit finding — descriptor mark-map replacement race

Status: **one concrete out-of-bounds race fixed; broader audit remains in progress.**

File/functions:
- `crates/victory-gpu/src/port_descriptors.rs`
- `adopt_now()`, `mark()`, `mark_slot()`, `mark_range()`, `let_go()`
- Added `MAX_SLOTS` and `map_capacity()`.

Finding:
- Patched title stores do not take `ADOPTED`'s RwLock. A marking thread can load the previous nonzero `MARKS.len`, then race with `let_go()` and a subsequent `adopt_now()` that publishes smaller slot/chunk arrays.
- Because the pointer arrays were replaced with arrays sized only for the new heap, a stale slot index derived from the old length could be applied to a smaller new array. The arrays were intentionally leaked, so this was not a use-after-free, but it could still be an out-of-bounds raw-pointer write.
- New maps now have monotonically nondecreasing capacity. `MAX_SLOTS.fetch_max` ensures the new slot and chunk arrays are at least as large as every previously published map. The current `Adopted` slices still expose only the active heap's actual count.
- The arrays remain leaked intentionally because patched title stores may still be marking during heap replacement. This bounds pointer validity at the cost of retaining the largest-ever map allocation, not every map's active memory.
- Added a regression test for non-shrinking capacity.

Commits:
- Safety fix: `07556e11774ebce139308e77351d66e42372e34f`
- Initial test addition: `4a92dfbeaf38d28d0f04747b38baeef82bcab859`
- Test-module placement correction: `76c5eb8d84d270776bfcc7b5c93b0543ce6330e1`
- Test placement correction: `a3233a1bd15166ad3cc1bbcf6bb60dfe3c4a833c`

Residual:
- The monotonic capacity proves the raced index remains within the allocated arrays, but the separate atomic fields (`start`, `len`, `slots`, `chunks`) do not form one coherent snapshot. A race can still mark an incorrect slot in the replacement heap; the existing page-based fallback is intended to recover missed marks. This semantic race needs a versioned publication design if profiling/correctness tests show it matters.
- No unsafe blocks were added. The pointer writes in `mark()` and `mark_slot()` now have a stronger allocation-bound invariant.
- Verification: unit test added, not executed locally by explicit user direction.



## Stage 3 — Integrated GPU architecture model (partial)

Status: **architecture telemetry and segment-query behavior improved; allocation placement accounting still needs full audit.**

Files/functions:
- `crates/victory-gpu/src/host.rs`
- `create()`: query `D3D12_FEATURE_DATA_ARCHITECTURE1` and log whether the host reports UMA, cache-coherent UMA, and isolated MMU.
- `Host::query_video_memory_groups()`: continue querying both DXGI local and non-local segments under Proton.
- `Host::video_memory()`: preserve a valid local budget if the non-local query is unavailable.

Commits:
- Architecture telemetry and initial UMA query handling: `62324200bece9f7d144c777002979f826896c049`
- Correction retaining Proton non-local heap reporting: `c41dcaa0adb98b6df9844c7b227a1a069ff3d3a5`
- Local-budget fallback when non-local query fails: `f6ba1c62a413ae6581a073ad1a3ffb7b9f53137f`
- Helper qualification correction: `1fb99cca4746f8eb175954475e75026b6e0633b0`

Important design correction:
- Native Windows documentation describes non-local DXGI memory as zero on UMA. However, this runtime runs through Proton, whose DXGI implementation can map Vulkan heaps into local/non-local groups according to Vulkan heap flags. Therefore, **do not skip the non-local query merely because D3D12 reports UMA**. A host-visible GTT heap may be exposed as non-local by the Proton stack.
- The initial attempt to replace the non-local segment with zero was reverted. The runtime now logs D3D12 UMA architecture while retaining both segment queries.
- If the non-local query fails, the local segment remains available for admission. The absent non-local segment is represented as zero/unknown to the current admission helper; the independent host commit/residency pressure checks remain important.

References consulted:
- Microsoft DXGI memory-segment semantics: `DXGI_MEMORY_SEGMENT_GROUP_LOCAL` and `NON_LOCAL`.
- DXVK `QueryVideoMemoryInfo` implementation groups Vulkan heaps according to `VK_MEMORY_HEAP_DEVICE_LOCAL_BIT`, relevant to Proton's DXGI behavior.

Structural impact:
- Avoids discarding a valid local budget solely because the non-local query failed.
- Adds architecture telemetry needed to interpret UMA and GTT behavior.
- No measured GPU/GTT or frame-time impact.
- No unsafe code added or modified.
- Tests: no new architecture test; existing memory-query helper tests are recorded below.

## Stage 4 — Dynamic budget tracking and admission cache (partial)

Status: **monotonic cache publication fixed; budget-change notifications and global allocation coverage remain open.**

File/functions:
- `crates/victory-gpu/src/host.rs`
  - `Host::video_memory()` now requires the local segment but can retain it if non-local information is unavailable.
  - Existing `sample_video_memory()` continues polling both segments and logging large budget changes.
- `crates/victory-gpu/src/resource.rs`
  - Added `cached_bucket()`.
  - `video_memory_percent()` and `room_lately()` use compare-exchange publication instead of unconditional stores.

Commits:
- Optional non-local query handling and test: `f6ba1c62a413ae6581a073ad1a3ffb7b9f53137f`
- Monotonic cache helper and regression test: `de982878994bb3c2250c229b193bd5be7c7aeb68`
- Unused import cleanup: `dfd0077119b92717358086a6b8141f7c6f973011`

Finding:
- Concurrent threads could calculate answers for different 100 ms buckets, then a slower older query could overwrite the newer cache value using `store()`. The cache now publishes with CAS and refuses to regress to an older bucket.
- This reduces stale admission decisions caused by query completion order. It does not make the DXGI budget itself stable; the OS can still change it dynamically.
- Existing admission checks remain focused on selected runtime texture/copy allocations. They do not yet cover every title resource allocation or every Vulkan/GTT mapping.
- No measured GPU/GTT/copy impact. Structural reduction in stale-cache windows only.
- No unsafe code added or modified.
- Added a regression test for older-bucket publication; not executed locally by explicit user direction.

### Rejected approach

- **Do not ignore DXGI non-local usage on UMA under Proton.** Native Windows guidance alone is insufficient for the Proton stack; DXVK may expose non-device-local Vulkan heaps through the non-local segment. The attempted shortcut was reverted in commit `c41dcaa0adb98b6df9844c7b227a1a069ff3d3a5`.

### Remaining Stage 3/4 work

- Trace heap/resource memory placement for DEFAULT, UPLOAD, READBACK, custom L0/L1 pools, placed resources, and committed resources.
- Determine how the installed Proton/DXVK version maps the Radeon 860M's Vulkan memory heaps to DXGI local/non-local segments.
- Add allocation-kind accounting without double-counting resources already included in DXGI CurrentUsage.
- Consider budget-change notification events if supported by the adapter, while retaining periodic polling as fallback.
- Extend pressure admission to every runtime-owned allocation class where deferral/eviction is semantically safe; do not reject title-required resources without a defined fallback.
- Keep host physical-memory/commit pressure separate from DXGI segment budgets and AMDGPU GTT capacity.



### Stage 19 — Combine texture due scan and census

Status: **implemented; regression test added; not executed locally.**

File/functions:
- `crates/victory-gpu/src/descriptor/host.rs`
- `TextureQueue::all_due_and_census()`
- `TextureQueue::due()`
- `TextureQueue::census()`
- `HostHeap::texture_slots_due()`

Commits:
- Combined traversal: `9019d80506896d022ee22bc3da287acc17121d16`
- Test borrow correction: `bc44164548196c942f798671b9e5011ffe7fd305`

Change:
- Previously, `texture_slots_due()` called `all_due()` and `census()` separately under the same lock. Both traversed the complete descriptor-slot BTreeMap.
- They now share one traversal that computes due candidates and all five census counters together.
- When `max == 0`, the traversal computes census only and does not allocate due vectors.
- Added a consistency test comparing the combined snapshot against the separate test helpers.

Structural impact:
- Removes one full scan of every queued texture slot per normal texture pass.
- Reduces repeated BTreeMap traversal and lock-held work; exact CPU-time savings are not measured.
- Does not cap or discard the main texture queue. The 35,000-entry queue is a set of active descriptor slots, naturally bounded by the descriptor heap, not evidence of an unbounded duplicate-job queue.
- No GPU/GTT or copy-byte change expected directly.
- No unsafe code added or modified.
- Verification: test added, not executed locally by explicit user direction.



## Stage 8 — Host-side mirror metadata cleanup

Status: **implemented; collision and cleanup regression test added; not executed locally.**

File/functions:
- `crates/victory-gpu/src/texture.rs`
- `host_written()`
- `forget()`
- Added `HOST_WRITTEN_BY_RESOURCE` reverse index and `remove_host_written_at()`.

Commits:
- Reverse index and O(log n) removal: `ce77fc97ea45f192b4c9dad330627e15dc6c3212`
- Collision regression test: `9b1bf654023cc9d4ac41ebda3987e5fe763a9fbb`
- Lock-order/publication race correction: `fd90baa38d96e9d07e372d48e45525050160e6be`

Change:
- `HOST_WRITTEN_AT` is a BTreeMap keyed by title-memory address. The old `forget()` scanned the entire map with `retain()` for every released texture.
- Added a reverse resource-to-address HashMap. Resource release now finds its address directly and removes the BTreeMap entry only if that entry still belongs to the same resource. This protects address reuse when a new texture is allocated at an old texture's address.
- The resource set, reverse index, and address map now use a consistent lock order during publication and removal. This prevents a concurrent `forget()` from removing an entry and then having `host_written()` reinsert stale metadata afterward.
- Added a regression test proving that forgetting an older resource does not remove a replacement texture that reused the same address.

Structural impact:
- Resource release changes from O(number of host-written textures) scanning to expected O(1) reverse lookup plus O(log n) BTreeMap removal.
- Adds one reverse-index entry per host-written resource. This is a small host metadata cost in exchange for cheaper teardown.
- No direct GPU/GTT or copy-byte change.
- No unsafe code added or modified.
- Verification: test added, not executed locally by explicit user direction.



### Stage 8 follow-up — Host-written publication/teardown lock order

Commit: `82a20346963e7f5cd65345a2c025797de1974e53`

The resource metadata lookup is now performed outside the host-written metadata lock to avoid holding that lock across resource-table access. Publication then rechecks that the resource remains registered before inserting the reverse-index and address entries. Teardown uses the same lock order. This closes the stale-reinsertion race without holding a global metadata lock across the resource lookup.

## Newly generated Stage 32 — Fence-gated staging-buffer reuse

Status: **investigation required; no code change yet.**

Files/functions to audit:
- `crates/victory-gpu/src/texture.rs`: `Staging`, `Staging::refresh_timed()`, `Staging::detile()`, `PreludeUpload::record()`, `staging()`, `let_go_idle()`.
- `crates/victory-gpu/src/host.rs`: `Host::submit()`, `STARTED`, `FINISHED`, list reset and fence completion.

Potential hazard:
- A `PreludeUpload` retains an `Arc<Staging>` until its host list is reset after GPU completion.
- The global `STAGING` map can hand the same `Arc<Staging>` to a later submission.
- `Staging::refresh_timed()` writes the mapped upload buffer under the CPU-side `last` mutex, but that mutex does not itself prove that an earlier GPU copy from the same buffer has completed.
- The host submission path can keep multiple submissions in flight. If a later submission detects changed title texture memory and rewrites the same staging mapping before the earlier GPU copy has consumed it, this could be a CPU-write/GPU-read hazard.
- This is a source-level risk, not yet a proven runtime fault. Verify all queue ordering and deferred-list lifetimes before changing it.

Candidate resolution:
- Track the last host submission that reads each staging buffer.
- If changed texture data must be written while that submission is still in flight, use a distinct backing-buffer version and retain the old pool piece/resource until its fence completes.
- Bound the number and bytes of staging versions by the actual in-flight submission limit; do not blindly allocate a new buffer every frame for unchanged textures.
- Add a stress test that repeatedly updates the same texture across overlapping submissions and verifies that no staging allocation is reused before its fence.
- Do not introduce raw-pointer mutation or a new unsafe fast path until the ownership model is explicit.



## Stage 33 — Texture-store LRU eviction complexity

Status: **implemented with an amortized O(1) access queue and bounded stale-entry compaction; tests extended; not executed locally.**

File/functions:
- `crates/victory-gpu/src/texstore.rs`
- `Kept::get()`
- `Kept::insert()`
- `Kept::evict_oldest()`
- Added `Kept::compact_lru()`

Commits:
- Initial ordered LRU index: `a8a0e287fcc631208361a62b774483679c53f771`
- LRU consistency assertions: `23a21d1c5a1c445242ce1d25766648ad49194fe4`
- Final constant-time access queue: `3dbc9c258f5d12edc4327e3e2fa7e94896c1280c`

Change:
- The previous eviction path found the least-recently-used blob with `HashMap::iter().min_by_key()`, scanning the whole cache for every eviction.
- A BTreeSet experiment made eviction logarithmic but also added O(log n) index maintenance to every cache hit. That approach was rejected because hits are more frequent than evictions.
- The final implementation uses an append-only `VecDeque<(tick, blob)>`. Cache hits update the HashMap and append one record in O(1). Eviction skips stale records until it finds the current tick for the oldest live blob.
- The queue is compacted only when it exceeds `4 * live_entries + 1024`, removing stale records while preserving tick order. This bounds stale metadata growth.
- Existing least-recently-used tests now assert that the queue and live map remain consistent after access, eviction, and trim.

Structural impact:
- Cache-hit LRU bookkeeping returns to O(1) amortized rather than O(log n).
- Eviction no longer scans the entire HashMap; it is O(1) amortized across stale records.
- Periodic compaction can perform an O(n) pass, but only after the stale queue crosses its bounded threshold.
- No GPU/GTT/copy-byte impact.
- No unsafe code added or modified.
- Verification: tests extended, not executed locally by explicit user direction.

Rejected approach:
- BTreeSet LRU indexing was replaced because its O(log n) cost would be paid on every cache hit. The VecDeque generation/tick approach better preserves the hot lookup path.



## Stage 32 follow-up — Staging upload synchronization review (2026-11-30)

Status: **hazard mechanism confirmed in the source ownership model; fix deliberately not applied yet.**

Additional source evidence:
- `upload_from()` obtains the shared `Arc<Staging>` from the global `STAGING` map and places that same allocation in each list's `PreludeUpload`.
- `PreludeUpload::finish_refresh()` decides whether to record a new `CopyTextureRegion` after the submission-time CPU refresh.
- `Staging::refresh_timed()` serializes CPU detiling with `Staging::last`, but that lock is released independently of the GPU queue's completion.
- `HostList::reset()` correctly waits until all submissions of that list have completed before dropping its deferred work. That protects the staging allocation's lifetime, but it does not prevent a different list from obtaining the same `Arc<Staging>` and refreshing its mapped bytes while a prior list's GPU copy may still read them.
- Therefore the concern is not a use-after-free. It is a possible write-after-read hazard on the shared upload allocation across different lists/submissions.

Required fix design:
- Associate each staging allocation with the last GPU submission that recorded a read from it.
- Before mutating the allocation, either prove that submission has completed or allocate a second version whose backing pool piece remains alive until the prior fence completes.
- Preserve the existing optimization for unchanged textures: no version allocation or fence wait when no staging bytes are rewritten.
- Bound per-texture versions by actual in-flight work and retire old versions only after their associated fence completes.
- Add deterministic tests around the version/fence state machine, plus a runtime stress test that repeatedly updates one texture across overlapping submissions.
- Do not use `host::moment()` as a submission fence without proving its semantics. It is a frame/use marker in this code, not by itself a GPU-completion proof.

Unsafe-audit inventory:
- The recursive Git tree contains exactly 260 `.rs` files at branch head `04a67adbf8b3c137b52c27342ad5bd05083447c9`.
- This count is a file inventory only. It is not a completed unsafe-block inventory or safety audit.
- The repository connector's source-search endpoint returned no code matches for generic unsafe queries, so it cannot be used as evidence that files are free of unsafe code.
- Stage 2 remains open until each Rust file is actually scanned and each unsafe block / unsafe impl is reviewed against its ownership, aliasing, lifetime, and FFI invariants.

Verification remains unchanged: no Cargo, Clippy, sanitizer, benchmark, or runtime checks were executed in this source-only session.


## Stage 33 — Bound asynchronous texture-store memory (2026-11-30)

Commit: `70ac2668766731b728e04d9e0a98f293641152a5`

Changed `crates/victory-gpu/src/texstore.rs`:
- Replaced the unbounded `mpsc::channel<Job>` with `mpsc::sync_channel<Job>(2)`.
- Changed the stored sender type to `SyncSender<Job>`.
- Changed producer submission to non-blocking `try_send`. If the worker is behind, the optional persistence job is dropped rather than blocking the render thread or retaining an unbounded number of full `tiled.to_vec()` copies.
- The worker can have one job in progress plus at most two waiting jobs. This bounds queued texture-store payload memory to at most two full texture copies, in addition to the one currently being processed.
- Texture-store persistence is an optimization/cache, not the live upload path; dropping a saturated persistence job does not discard a texture upload to the game.

Expected structural impact: prevents disk/index throughput from creating unbounded host-memory growth in this optional cache path. No FPS or measured RAM claim is made. No unsafe code was added.

Verification: not run. The existing GitHub Actions workflow only triggers on pull requests and pushes to `main` / `a-publier`; this branch commit has no associated workflow run or status check. Do not infer CI success.

## Stage 2 unsafe audit — partial inventory, not complete

The recursive Git tree reports 260 Rust files. A direct source scan was performed on 16 files (8 high-impact GPU files and 8 application / adjacent files). It found unsafe operations in host.rs, resource.rs, texture.rs, pool.rs, draw.rs, descriptor.rs, memory.rs, memcpy.rs, and run.rs; several other scanned files had none. This is a targeted partial scan only, not the requested 260-file exhaustive audit. No unsafe block was removed or reclassified solely from keyword counts. Full audit remains open.

## Remaining campaign status (honest closeout)

Not complete:
- Fence-safe staging reuse remains unresolved. The current shared staging mapping can be refreshed by a later list while an earlier GPU copy may still be reading it; list-deferred ownership protects lifetime, not cross-list write/read synchronization. A correct fix needs submission-fence-aware versions or waits, not a frame counter.
- Integrated GPU budget/residency accounting still needs full end-to-end review, including DXGI budget semantics under the active translation layer and UMA heap mapping.
- Incremental texture queue indexing and bounded due-work scheduling are only partially addressed by earlier commits; the descriptor-slot backlog has not been fully reworked.
- Pool fragmentation, all retirement paths, descriptor handle generations/lifetimes, copy fast paths, and telemetry consistency still need a complete cross-file audit.
- Stress tests and runtime performance measurements remain unexecuted.

This ledger intentionally distinguishes confirmed source changes from outstanding work. No campaign-complete claim is authorized until the remaining items have actual source fixes, regression coverage, and available CI results. User-side runtime testing is still deferred until the source campaign is ready.


## Stage 1 — Fence-safe staging reuse (2026-11-30)

Status: **allocation-version isolation implemented; source-level fence lifetime verified; runtime and Cargo verification pending.**

Files/functions changed:
- `crates/victory-gpu/src/texture.rs`
- Added `staging_is_exclusive()`.
- Updated `staging()` to reuse the table's current allocation only when the global staging map is its sole strong owner. If any command list or other holder retains the prior `Arc<Staging>`, a fresh staging allocation/version is created and installed in the map. The old version remains owned by the command list that recorded its GPU copy.
- Added `staging_versions_are_not_reused_while_lists_own_them`, a deterministic ownership/version-isolation unit test.

Fence/lifetime invariant:
- A list's deferred `PreludeUpload` retains its `Arc<Staging>` while the prelude command list references the staging resource.
- `HostList::reset()` documents and enforces the lifecycle boundary: it is called only after the list's last submission has finished, and the ordinary submission path waits for the D3D12 fence before completion. In the late/relayed path, lists remain held until their flight is settled. Therefore a list-held staging allocation cannot return to the map's reusable state while its GPU copy may still read it.
- The map lock serializes the exclusivity check and map replacement. Concurrent list acquisition cannot both observe the same map-only allocation as exclusive: the first returned `Arc` raises its strong count before the second lookup can pass the check.
- Reuse state is represented by ownership rather than a second, independently maintained fence token: map-only is reusable; list-held is unavailable; dropping the list's final reference after fence-gated reset makes it eligible again. This is deliberately conservative at whole-allocation granularity, not per-subresource slicing.
- No `unsafe` blocks were introduced or modified. The pre-existing `unsafe impl Send/Sync for Staging` was not re-audited in this stage; its existing comments and pointer invariants remain an outstanding unsafe-audit item.

Rejected design:
- Do not use `host::moment()`, elapsed frames, a fixed delay, or a staging-buffer lifetime extension alone as proof of GPU completion. `moment()` is an idle/age marker, not a GPU fence.
- A separate staging fence counter was not added: the already-existing list ownership is tied directly to the actual list-reset fence boundary and prevents reuse even before a submission number is assigned. Adding a second counter without making it the allocator's ownership authority would create two sources of truth.

Structural impact:
- Prevents cross-list CPU refresh from rewriting an allocation while an earlier list can still execute a GPU read from it.
- Under overlapping submissions, allocates one staging version per concurrently retained owner; old versions are released naturally at list reset. This may temporarily increase staging bytes in proportion to genuinely overlapping list lifetimes, so Stage 4/5 must account for those bytes and enforce admission rather than reuse in-flight storage.
- Does not change `VICTORY_TEXTURE_BUDGET_MB=768` or `VICTORY_CARD_ROOM_FOR_TARGETS_MB=1536`.
- No FPS, RAM, GTT, or device-loss improvement is claimed without runtime measurements.

Verification:
- Source-path review completed for `texture::staging()`, `PreludeUpload::record()`, `HostList::reset()`, the normal fence-waiting submission path, and the late-flight settlement path.
- Unit test added but **not executed**.
- `cargo check --workspace --all-targets`: **not run**; the connected GitHub interface has no Cargo execution environment.
- `cargo test --workspace`: **not run** for the same reason.
- `cargo clippy --workspace --all-targets -- -D warnings`: **not run** for the same reason.
- No local worktree or CI run was available to validate this commit. Do not treat this stage as compiler-verified.

Rust unsafe audit progress: **16 / 260 files inspected; 244 remain unaudited**. No additional Rust file is counted as audited by this stage.

Commit:
- Source fix and test: `116383a2c8b2b663d01f75619282d10de270f2cd`.

New follow-up:
- Stage 1B — Add a real multi-command-list regression test that holds the first GPU submission behind a controllable D3D12 fence, proves the second list receives a different staging allocation, then proves the first allocation becomes reusable only after completion/reset. The current unit test verifies the ownership gate deterministically but does not itself execute two D3D12 command lists.
- Stage 1C — Add staging-version bytes to residency/admission telemetry so the correctness-driven overlap allocation cannot silently exceed the existing memory caps.


## Stage 2 — Incremental texture scheduling completion (bounded candidate phase)

Status: **partial implementation; due-candidate memory is now bounded before ordering. Full incremental indexing, stale cancellation under pressure, and CPU-time budgeting remain open.**

Files/functions changed:
- `crates/victory-gpu/src/descriptor/host.rs`
- Added `Candidate`, `keep_newest()`, and `keep_oldest()`.
- Changed `TextureQueue::all_due_and_census()` to accept the caller's maximum result count and retain only:
  - the newest `max` rechecked candidates;
  - for fresh candidates, the newest `ceil(max/2)` and oldest `floor(max/2)` entries once the fresh backlog exceeds the cap;
  - all fresh candidates only when their count is at most `max`.
- Updated `TextureQueue::due()`, `TextureQueue::census()`, `HostHeap::texture_slots_due()`, and direct tests for the new bounded interface.
- Extended the 20,000-entry backlog test to assert candidate storage is at most 8 entries before final ordering, while preserving the newest/oldest alternating result and full census.

Structural impact:
- The queue still traverses every slot to produce the full census, so time complexity remains O(total queued slots).
- Candidate tuple storage is now O(max) rather than O(number of due slots). For a 35,000-entry backlog with max=4,096, the candidate phase no longer materializes all 35,000 tuples.
- The ordering policy remains: previously rechecked entries first, then fresh newest/oldest alternation.
- No unsafe code added or modified. No GPU allocation or budget values changed.
- No CPU-time or frame-time improvement is claimed; the full census traversal remains a hotspot.

Rejected / deferred designs:
- Sorting the entire due set remains rejected; bounded heaps now select only candidates needed by the output cap.
- Dropping entries merely because the GPU budget is pressured is not implemented: a slot can still represent a live descriptor whose texture must be revisited. Safe stale cancellation needs an authoritative slot-generation/write check and must not discard current writes.
- A due-frame index and incremental census counters are deferred until all mutation paths (`insert`, `take_out`, `later`, `hold`, `room`, `partly`, `recheck`, and restore/write paths) can update them atomically under the queue lock.

Verification:
- Added/updated structural unit assertions, including the 20,000-entry case; **not executed**.
- `cargo check --workspace --all-targets`: **not run**; no Cargo execution environment is available through the connected GitHub interface.
- `cargo test --workspace`: **not run**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **not run**.
- No benchmark or runtime result is claimed.

Rust unsafe audit progress: **16 / 260 files inspected; 244 remain unaudited**. This stage added no unsafe code and does not increase the audited-file count.

Commit:
- Bounded candidate collection and backlog assertion: `b400ed26ec8f2abd7c6efe1d050656ce29ed7cba`.

Generated follow-up stages:
- Stage 2A — Incremental due-frame index with exact updates on every queue mutation; eliminate scanning not-yet-due slots.
- Stage 2B — Incremental census counters for total, due, looked-at, and partially mapped slots; retain periodic reconciliation to detect counter drift.
- Stage 2C — Pressure-aware stale candidate validation by slot write-generation; discard only superseded work, never current descriptor state.
- Stage 2D — Explicit per-frame scheduling work budget (candidate inspections and/or elapsed CPU budget) with fair continuation across frames; preserve priority and prevent starvation.


## Stage 1 — Fence-safe staging reuse (implementation checkpoint)

Status: **fence-token gating added; source-level exclusivity strengthened; runtime verification pending.**

Workstream counters at this commit:
- Rust files audited: **16 / 260** (244 remain). This stage did not count additional files as audited.
- GPU allocation/residency model: **partial**; no budget thresholds raised.
- Incremental texture scheduling: **partial**; no changes in this stage.
- Fence-safe staging reuse: **implemented at the staging-version reuse boundary; requires local verification and runtime stress.**
- Pool fragmentation/retirement: **partial / open**.
- Copy paths: **partial / open**.
- Telemetry/stress: **partial / open**.
- Unsafe additions: **0**. No unsafe block was introduced or modified in this stage.

Files/functions changed:
- `crates/victory-gpu/src/texture.rs`
  - Added `Staging::last_submission: AtomicU64`, recording the greatest submission fence value whose prelude reads that staging allocation.
  - `PreludeUpload::record()` publishes the submission token with `fetch_max(..., Release)` before recording `CopyTextureRegion`.
  - `staging_is_exclusive()` now requires BOTH sole table ownership and `completed_submission >= last_submission`. A staging allocation therefore cannot be reused just because a list reference was unexpectedly released before its fence completed.
  - `staging()` reads the completed watermark from `host::submissions()` with Acquire ordering and allocates a separate staging version whenever either exclusivity condition is not met.
  - Added a fence-watermark boundary test and a concurrent two-owner lease test. The concurrency test models two lists holding separate versions; it does not instantiate a real D3D12 device or submit actual GPU work.
- `crates/victory-gpu/src/host.rs`
  - `HostList::prelude()` now receives the already-reserved `this_submission` token from `Host::submit()`.
  - Passes that exact token to every `PreludeUpload::record()`.

Fence/lifetime invariants:
1. The staging table is the sole owner before an allocation can be selected for in-place refresh.
2. A list's deferred `PreludeUpload` retains an `Arc<Staging>` from recording through list reset; list reset is documented to occur only after its host fence completes.
3. The prelude stores its monotonic submission token before recording any GPU read of the staging bytes.
4. Reuse requires both `Arc::strong_count == 1` and the global contiguous completed-submission watermark to be at least the staging allocation's last-use token.
5. A new version is allocated rather than mutating the old bytes when either ownership or fence completion is uncertain.
6. Unchanged staging data still avoids a new version when the table is sole owner and the previous fence has completed. No unconditional per-frame fence wait was added.

Rejected designs:
- A CPU mutex around `Staging::refresh_timed()` alone: rejected because it serializes CPU writers but does not wait for a GPU read to complete.
- An arbitrary frame delay or larger staging pool: rejected because neither proves completion of the command that reads a slice.
- A global wait before every texture refresh: rejected for this stage because the existing per-list ownership plus per-allocation fence token provides a narrower reuse gate; a global wait would unnecessarily serialize unrelated resources.

Verification:
- Source-level call-site inspection completed for `Host::submit()`, `HostList::prelude()`, and `PreludeUpload::record()`.
- `cargo check --workspace --all-targets`: **not run**; the connected repository interface does not expose a checked-out build environment.
- `cargo test --workspace`: **not run** for the same reason. The new tests are committed but unexecuted.
- `cargo clippy --workspace --all-targets -- -D warnings`: **not run** for the same reason.
- No D3D12/VKD3D runtime stress test or FPS/RAM measurement was run. No performance improvement is claimed.

Commits:
- Staging fence token and exclusive reuse gate: `5e3c03b1e714c6526900703a7956585d84bfe714`
- Submission token threaded into the prelude: `5a69f360be4daf40b2b557bb711f68c7ff9bb692`
- Concurrent lease regression test: `e4f86044147951aa9985ca57094f6a168f8f9e2d`
- Test cleanup: `be6a1fb3c578126600d17f2b11542d3caf01a1c1`

Remaining Stage 1 validation:
- Build and run the Windows-targeted unit tests.
- Exercise two real command lists with overlapping GPU submissions and verify that the second list gets a distinct staging allocation while the first fence is pending.
- Verify the exact list-reset/fence-completion ordering in both normal and `VICTORY_LATE_WAIT=1` paths.
- Add counters for staging bytes in free, list-owned/recording, in-flight, and retired versions.


## Stage 2 — Incremental texture scheduling (continued, partial)

Status: **bounded candidate storage and per-pass upload budgets are present; the CPU timer now includes queue planning; full incremental indexing remains open.**

Workstream counters:
- Rust files audited: **16 / 260** (244 remain).
- Texture scheduling: **partial**. Existing candidate storage is bounded to the requested selection (normally 4,096; bake path may request up to 65,536), and the queue's active entries correspond to descriptor slots rather than duplicate speculative jobs.
- Main queue cardinality: the observed ~35,000 entries are not an unbounded producer queue; they are active descriptor slots in the title heap. The current implementation still traverses the slot map to compute the due census and choose candidates.
- Unsafe blocks added/modified: **0**.

Files/functions changed:
- `crates/victory-gpu/src/draw.rs`
  - Moved the per-pass `began: Instant` timestamp to before `HostHeap::texture_slots_due()`.
  - The configured `VICTORY_TEXTURE_STAGE_MS` time budget now includes the queue census and candidate-selection work, as well as later texture processing. Previously, the timer began only after the full due scan and optional bake-ahead scan, so expensive scheduling work was invisible to the time cap.
  - If planning has already consumed the time allowance, the existing loop's first budget check stops further uploads in that pass.

Source findings:
- `TextureQueue::all_due_and_census()` bounds temporary candidate storage to the selected maximum while still walking the full active-slot BTreeMap to compute exact census values and select newest/oldest candidates.
- `TextureQueue::in_order()` sorts only the bounded selection.
- The draw pass already enforces cumulative per-frame staging-byte limits and a per-pass elapsed-time limit; memory pressure further reduces the prefetch byte allowance.
- Repeatedly holding active slots while the GPU budget is full is intentional: dropping those entries would lose the information needed to retry their currently live descriptor slots. Stale hold metadata is already removed when a slot is rewritten or taken out.
- The remaining CPU hotspot is the O(number of active queued slots) traversal on each scheduling pass, especially when a large fraction are due. A due-frame index plus incremental census is a candidate for a later stage, but its mutation invariants must cover every queue transition (`written`, `changed`, `later`, `hold`, `room`, `partly`, `recheck`, `done`, and removal) before replacing the current exact scan.

Rejected design:
- Blindly discard queued slots under memory pressure: rejected because these are live descriptor slots, not duplicate jobs; dropping them can leave an active texture permanently stale. Continue to defer/hold and reduce prefetch admission until a safe, explicit invalidation condition exists.

Commit:
- Include queue planning in the frame CPU budget: `e2b7377a0b752442c5cdc3559faa9eb5d226dc2b`

Verification:
- No Cargo command was run; the connected GitHub interface has no build execution environment.
- No new tests were added for this timer-boundary change. Existing queue ordering/backlog tests remain present but unexecuted.
- No frame-time or memory improvement is claimed. The change makes the configured cap account for more of the pass; it does not make the O(n) scan itself interruptible.

## Build blocker repair — texture-store comments

Status: **source fix committed; local compilation still required.**

- The diagnostic build at commit `12ed0fe` reported unresolved `receive` and `send` names in `crates/victory-gpu/src/texstore.rs`, plus an unused `job`.
- Root cause: two line comments contained literal backslash-`n` sequences instead of physical newlines. The comments therefore swallowed the `sync_channel` declaration and the `try_send(job)` statement.
- Replaced only those escaped comment separators with real newlines. The bounded `sync_channel::<Job>(2)`, worker receive loop, and non-blocking `try_send(job)` behavior remain unchanged.
- No Rust logic or unsafe code changed. No memory budget changed.
- Verification: source patch committed, but `cargo check`, `cargo test`, `cargo clippy`, and runtime testing remain **not run**. The next required step is the user's local diagnostic build.
- Commit: `b018c7e7f02b93790b1368b56077d3fdf70e5fe0`.

- Launch helper hardening: `scripts/linux/build-run-860m.sh` now invokes both `build-xwin.sh` and `run.sh` through `bash`, so a missing executable bit on either helper cannot block the workflow. Commit: `0ca081732f2d93a387f58035d9d03bef0c1f03a1`.

- Follow-up correction: the first repair commit left one escaped separator immediately before the channel declaration, so the compiler still saw that declaration inside the preceding comment. This was caught by the user's next local build. The remaining separator before `let (send, receive)` is now a real newline; the enqueue comment in `keep` is also confirmed as two physical lines. Source inspection confirms the declaration, receiver loop, sender field, and `try_send(job)` are now separate Rust statements. Commit: `e5f33af1370d5ea8024f9498ab17652187fddbbf`. This correction has not yet been compiled locally.


## Protonida study — Stage 1 (2026-11-30)

Status: **source study recorded; no Protonida code copied; Stage 2 implementation not yet started.**

### Repository discovery and isolation

- Repository: `https://github.com/deynesdev/Protonida`
- Clone URL: `https://github.com/deynesdev/Protonida.git`
- Default branch: `main`
- Inspected source snapshot: GitHub search results identify commit `95762a8560cf57ecc4fb03f3e5513851cd79a717`; the fetched file blob IDs are recorded below.
- The repository is public and readable through the connected GitHub integration. No URL or access token is needed for public read access.
- Local `git remote -v`, sibling-directory checks, local environment/config inspection, and a scratch clone could not be performed: this session has no access to the user's Fedora filesystem or shell. No clone was made in the main release tree. Source was inspected remotely through GitHub file fetches, which are isolated from the target repository.
- The target branch remains `laptop-860m-30fps-memory`. No new branch or Protonida source commit was created.

### Protonida source files reviewed

| Protonida path | Blob SHA | Relevant structures / functions | Findings and port decision |
|---|---|---|---|
| `crates/victory-gpu/src/resource.rs` | `55d03155798668547f5f9d8bbd1ce4c4eb259c72` | `Resource`, `HostTexture`, `KINDS`, `HOST_TEXTURES`, `texture_budget_bytes()`, `texture_floor_bytes()`, `room()`, `targets_room_kept()`, `room_percent()`, `fills()`, `hosted()` | Per-resource `made` mutex prevents duplicate creation for one resource, but the host-copy counters are incremented after `host_texture()` succeeds. There is no global in-progress byte reservation covering concurrent distinct texture creations. The floor and DXGI headroom policy are useful references, but do not close the target's check-then-allocate race. Do not port as a complete reservation solution. |
| `crates/victory-gpu/src/residency.rs` | `1931e0ee8c1a3ddab8c11790c38e036e6d95e05c` | `RETRY_UPLOAD_AT`, `AVAILABLE_COMMIT`, `sample_commit()`, `admit_texture_pass()`, `allow_staging_growth()`, `refresh()`, `critical_commit()`, `prefetch_limit()` | Adds cached OS commit/physical-memory sampling, hysteretic pressure state, an E_OUTOFMEMORY retry cooldown, separate admission for reusing existing staging vs growing a new staging block, and a soft per-frame prefetch limit. Useful concepts for the 16-GiB UMA target, but thresholds and Windows memory counters need calibration. It is not a GPU allocation reservation system. |
| `crates/victory-gpu/src/pool.rs` | `8d32565d8bb32c7b0317c97cb3c686afab54d03b` | `Pool<B>`, `Ranges`, `Piece`, `Block<B>`, `Ripe`, `take_ripe()`, `give()`, `rested()`, `reclaim()`, `StagingPiece::drop()`, `staging()`, `room()` | 64-MiB block pool with BTreeMap free-range splitting/coalescing; returned pieces enter a time-delayed `resting` queue; whole empty blocks are trimmed according to memory pressure. `Ripe` records submission started/finished watermarks and prefers blocks made before older submissions completed. The 2.5-second `REST` delay is not a GPU fence and must not be treated as proof of per-slice safety. Port only the explicit fence-watermark eligibility concept and tested coalescing patterns, not the fixed delay as a synchronization substitute. |
| `crates/victory-gpu/src/texture.rs` | `98aa7338541763bd57375d13e4ab49b59f19b06b` | `STAGING`, `staged()`, `staged_memory()`, `unstage()`, `live_staging_bytes()`, texture staging and detile helpers | Staging bytes are tracked and staging-map ownership is separated from list-held references. `unstage()` removes the map entry while list references can keep the underlying allocation alive. The target's stronger per-allocation fence/ownership gate should remain authoritative; add accounting for retained versions rather than replacing it with age-based reuse. |
| `crates/victory-gpu/src/draw.rs` | Inspected at the source snapshot above | `heap_textures()`, `SPENT`, per-frame and per-pass upload budgets | The current implementation still checks `SPENT.load()` and later adds with `SPENT.fetch_add()`. Concurrent recording threads can pass the same check before either adds bytes. Protonida does **not** provide the requested atomic reservation fix; implement this independently in the target with a bounded CAS reservation and rollback on every non-upload path. |
| `crates/victory-gpu/src/texture/ahead.rs` | Inspected at the source snapshot above | `Job`, `Worker::work()`, `Worker::copy()`, `Job::record()`, `finish()`, queue and byte counters | Dedicated copy workers batch jobs, keep job/resource references through submission, wait on their own fence, then publish completion and release queued-byte accounting. Important failure-path defect to avoid copying: `Worker::work()` calls `finish(jobs)` even when `copy()` returns an error, while `finish()` marks staging uploaded and the job DONE. Completion must only be published after a confirmed fence completion; device loss or uncertain submission must retain/poison the affected state rather than report success. |
| `crates/victory-gpu/src/host.rs` | `e3a89497f23c38c1c329be031bb904132d07a552` | `STARTED`, `FINISHED`, `submissions()`, `retire()`, `retire_resource()`, `bury()`, `sweep()` | Exposes started and contiguous finished submission watermarks, retires COM resources against submission numbers, and periodically sweeps idle resources/pools. The extra `bury_lag` is conservative retention, not a replacement for actual fence completion. Preserve the target's existing retirement model unless a concrete defect is demonstrated. |
| `crates/victory-gpu/src/shadow.rs` | `a663fc03aa831d45042ba61a1b5f6565c237d70a` | `Shadow`, `Card`, `pending`, `flights`, `before`, `merging`, `kept`, card-copy budget helpers | Sophisticated CPU/card mirror and dirty-range tracking. This is a broad, architecture-specific renderer path; no direct port is justified for the present host-texture admission bug. Preserve existing shadow/write-watch behavior. |

### Key conclusions for the Radeon 860M target

1. **No direct Protonida implementation of global texture-copy reservations was found.** Its `hosted()` path serializes creation only per resource and increments `KINDS[1]` after allocation. Concurrent distinct resources can still all observe available room before their allocations are reflected in counters. The requested RAII reservation must be designed and added in the target rather than claimed as a Protonida port.
2. **No direct Protonida fix for the per-frame `SPENT` race was found.** Its draw path has the same load/check then fetch-add pattern. A compare-exchange reservation must be independently implemented and tested in the target.
3. **Useful transferable patterns:** separate host commit pressure from adapter memory pressure; distinguish reuse of committed staging from growth; apply hysteresis and allocation-failure cooldown; track pool blocks and suballocation ranges separately; prefer blocks whose creation predates in-flight submissions; retain resource owners until actual fence completion; expose separate counters for live, reserved, staging, and pooled bytes.
4. **Unsafe / correctness hazards to avoid:** Protonida's upload-ahead worker publishes `DONE` after a failed copy; pool `REST` time is not fence evidence; its staging pool uses raw mapped pointers and COM callback interfaces with unsafe ownership contracts that cannot be copied without auditing the target's corresponding FFI invariants.
5. **Hardware mismatch:** Protonida's README and design are substantially tuned around discrete NVIDIA adapters, WDDM local budgets, and a separate patched Wine server. Its memory-pressure concepts may transfer, but NVIDIA descriptor/renderer ports, in-place heap mapping, DLSS, and card-buffer policies are not assumed suitable for the Radeon 860M UMA path.

### Porting plan recorded for subsequent stages

- **Stage 2A — Filled-texture reservation:** add a process-wide atomic byte reservation for pending filled-texture host allocations. Compute a conservative allocation upper bound before `host_texture()`; reserve against both the explicit texture cap and the available adapter headroom; include active reservations in all admission decisions. Use an RAII guard that releases on every early return/error and converts the reservation into the existing live `KINDS` accounting only after the host texture is successfully created and its actual byte size is known. If actual size is lower, release the difference; if higher than the reservation, perform a safe delta reservation before publishing. Audit tiled/partial-level allocations and host target textures separately so they are not misclassified as title-filled copies.
- **Stage 2B — Atomic frame upload allowance:** replace the `SPENT.load()` admission check plus post-upload `fetch_add()` with a compare-exchange reservation helper. Reserve before staging/recording work, return a guard, commit only the bytes actually uploaded, and release on table-only, refused, failed, unchanged, or other no-upload paths. Preserve the independent bake/early-pass allowances and ensure their accounting semantics remain explicit. Add multithreaded oversubscription, rollback, exact-cap, and frame-reset tests.
- **Stage 3 — Staging and residency:** keep the target's staging-version ownership/fence gate as the source of truth; add per-version byte telemetry; audit every reset, map replacement, list reference, submission fence, and retirement transition. Adapt pool reuse only after a proof that every returned range is fence-complete. Keep texture, buffer-mirror, render-target, and system-commit budgets distinct.
- **Stage 4+ — queue, pool, copies, telemetry, unsafe:** audit pressure backoff and E_OUTOFMEMORY recovery; pool fragmentation and retirement; upload-ahead failure states; duplicate copies; and full unsafe inventory. Do not transplant Protonida's architecture wholesale.

### Stage 1 verification and counters

- Protonida files fetched and reviewed: **8** paths listed above; no files modified in Protonida.
- Target files modified in Stage 1: **none**; this entry is documentation only.
- Rust unsafe audit: **16 / 260 files inspected; 244 remain**. Stage 1 did not claim any additional Rust file as audited. No unsafe blocks added or modified.
- Cargo check: **not run** (GitHub connector has no Cargo execution environment).
- Cargo test: **not run**.
- Cargo clippy: **not run**.
- Local remote/config/sibling directory inspection and scratch clone: **not possible from this session**; no claim made that these were checked.
- No hardware, frame-time, RAM, GTT, or game-run improvement is claimed.
- Rejected: copying Protonida's unchanged `SPENT` check-then-add; treating its `REST` delay as fence completion; copying its failed-upload completion behavior; blindly porting discrete-GPU budget thresholds or NVIDIA-specific renderer code.

Next: implement Stage 2A and 2B on `laptop-860m-30fps-memory`, beginning with a complete call-site audit of `hosted()`, `host_texture()`, `filled_texture_bytes()`, `card_has_room()`, `sweep_for_texture_budget()`, and every `SPENT` read/write/reset path.


## Stage 2 — Target-side admission audit before implementation (2026-11-30)

Status: **call paths inspected; implementation deliberately not committed yet.** The audit exposed two details that make a simplistic counter patch unsafe.

### Exact target paths inspected

- `crates/victory-gpu/src/resource.rs`
  - `Hosted::made` is a per-resource `Mutex<Option<Made>>`. It prevents duplicate host-copy construction for one title resource, but it does not serialize allocations across different resources.
  - `hosted(this, make)` holds that per-resource mutex while it may create a tiled reserved texture with `host_texture_as(..., reserved=true)`, attempt `tiles::Tiled::make()`, fall back to `host_texture(desc.from_level(base), ...)`, optionally create a depth/UAV twin, construct `HostTexture`, and finally increment `KINDS[1]` by `host.bytes` when `fills(desc)`.
  - `host_texture_as()` can create a committed resource, a reserved resource, or a pooled texture via `pool::texture()`. The pooled path is conditional on a fillable texture, single sample, no clear value, supported non-XOR layout, and successful pool allocation.
  - `HostTexture::bytes` is logical host texture bytes. For a tiled reserved texture, this is zero and physical tile backing is tracked separately by `tiles::given_total()`.
  - `filled_texture_bytes()` currently returns live `KINDS[1] + tiles::given_total()`; `room()` and `sweep_for_texture_budget()` use this accounting, with retirement handled separately.
  - `card_has_room()` computes local and shared DXGI headroom using `used - pool_room + buffer_room + target_room`. It is currently a boolean query and does not accept a pending allocation size.
- `crates/victory-gpu/src/draw.rs`
  - `State::heap_textures()` owns a static frame number and `SPENT: AtomicU64`.
  - Frame rollover is currently `FRAME.swap(frame)` followed by `SPENT.store(0)`; a new reservation design must not allow an old-frame rollback to subtract from the new frame's counter.
  - The per-item loop checks `SPENT.load()` before resolving the slot to a resource. The actual upload size is read later from `texture::staged(resource, ...)`, after `readable()` has recorded or queued the work; only then does it call `SPENT.fetch_add(bytes)`.
  - Therefore merely replacing the final `fetch_add` with CAS would repair accounting but would not prevent over-budget work from already being staged/recorded. The reservation must be acquired after the resource and view are known, but before `ahead::take()` / `readable()`, and must be rolled back on every early continue/refusal path.
  - `texture::title_span(resource, first)` provides a pre-upload logical upper bound for the selected mip range. For placed/partially mapped textures, the reservation must be reconciled against mapped bytes and the final `Staging.read` count. Table-only and unchanged cases must not consume upload allowance.
- `crates/victory-gpu/src/texture.rs`
  - `staged()` returns the actual staging read byte count and mapped-state result, but is currently queried after upload work.
  - `title_span()` can provide a preflight estimate when the texture layout is supported. Unsupported layouts and partial-mapping semantics need explicit handling rather than silently undercounting.
- `crates/victory-gpu/src/host.rs`
  - `submissions()` exposes started and contiguous finished watermarks with Acquire loads. Existing retirement and fence-safe staging changes must remain intact.

### Stage 2A design constraints

A correct filled-texture reservation must:
1. Be acquired while `hosted()` still owns the resource's `made` lock and before any committed, pooled, or reserved host texture allocation is attempted.
2. Serialize *global* pending bytes across distinct resources, not just repeated calls for one resource.
3. Include reservations in `room()`, the explicit texture cap, and local/shared DXGI headroom. For a DXGI admission check, pending bytes must be added to the accounted amount, not merely tested against the existing boolean `room()`.
4. Use a conservative upper bound for the host allocation. The console `footprint()` is not automatically identical to the host's allocation size after format/layout conversion, mip truncation, pool placement, and tiled allocation.
5. Keep the reservation live across the optional reserved-resource attempt and its fallback to a normal texture, and across the creation of a depth/UAV twin if that path ever becomes part of filled-texture accounting.
6. Convert to live accounting only after successful creation. For ordinary textures, reconcile to `host.bytes`; for tiled resources, release the initial reservation when the zero-byte reserved resource is published and let tile backing enter `tiles::given_total()` as it is actually allocated. A pool block's 64-MiB physical allocation and its reusable free ranges must remain distinct from the logical bytes held by one texture.
7. Roll back on all failures and early returns with an RAII guard. No `unsafe` is needed for the reservation itself.

The unresolved accounting question is the pool path: `pool::texture_room()` describes free bytes in existing 64-MiB blocks, while a new pool block can be committed in addition to the logical resource bytes. A reservation that accounts only `footprint(desc)` can still under-reserve the actual new block commitment. This must be resolved against the exact pool allocation decision before Stage 2A is coded.

### Stage 2B design constraints

- Do not implement a naked CAS on the existing `SPENT` while retaining `FRAME.swap()/SPENT.store(0)`: an older in-flight RAII guard could release into a newer frame.
- Candidate design: a per-frame budget object held by `Arc`, selected under a short mutex keyed by the monotonically increasing frame number. Each upload reserves bytes with a compare-exchange loop on that frame object's atomic counter. The RAII guard owns the same `Arc`, so rollback affects only its original frame even after the global current-frame object is replaced.
- Acquire the reservation after resolving the resource/view and after the unchanged/table-only checks, but before `ahead::take()` or `readable()`. Use `title_span()` plus mapped-byte information as the conservative preflight amount; reconcile against the actual `Staging.read` value before committing.
- Keep early/bake pass semantics: their allowance is additive to bytes already spent at the moment the pass begins. Multiple concurrent early passes must still share the same aggregate atomic counter.
- Add deterministic tests for concurrent reservations, exact-cap acceptance, one-byte-over rejection, rollback after refusal, partial-upload reconciliation, and frame rollover while an older reservation remains alive.

### Stage 2 verification and unsafe counters

- Target source files read for this audit: `resource.rs`, `draw.rs`, `texture.rs`, `host.rs`; no source code modified in this audit.
- Rust unsafe audit remains **16 / 260**; no unsafe blocks added or modified.
- Cargo check/test/clippy: **not run**; GitHub source access cannot execute Cargo.
- No performance or memory improvement is claimed.
- Rejected: post-upload CAS as a substitute for pre-admission; console footprint treated as exact host commitment; counting pool logical bytes as physical block bytes; a frame counter reset that can race with old reservation rollback.

Next Stage 2 implementation must first expose or derive the pool's exact physical commitment/reservation behavior. Until then, a partial RAII counter would give false confidence and is not being committed.


## Stage 2A — Filled-texture allocation reservations implemented (2026-11-30)

Status: **implemented in the target branch; source-level review completed; build/test verification pending.**

### Files and exact functions changed

- `crates/victory-gpu/src/resource.rs`
  - Added `RESERVED_FILLED_TEXTURE_BYTES` and the RAII `FilledTextureReservation` guard. Drop releases the reservation on every failure/early return.
  - Added `reserve_filled_texture()`: CAS loop reserves pending bytes against live filled bytes plus all other pending reservations.
  - Added `filled_texture_room()`: enforces the explicit texture cap, unconditional floor, conservative no-budget fallback, and DXGI local/shared headroom with pending bytes included.
  - Added `card_has_room_with_pending()`; existing `card_has_room()` retains its old interface and delegates with zero pending bytes.
  - `room()` now includes pending reservations; `sweep_for_texture_budget()` receives live plus pending filled bytes so it can reclaim idle copies before the cap is crossed.
  - `hosted()` carries one reservation across the tiled-reserved attempt and ordinary fallback. Admission refusal is deferred, not latched as a permanent host allocation refusal.
  - `host_texture_as()` queries D3D12 allocation size from the normalized host description and reserves before the pool, reserved-resource, or committed-resource creation path. The host's actual `HostTexture.bytes` must not exceed the reservation. Live `KINDS` accounting is incremented before the RAII reservation is released.
  - Tiled resources publish zero committed host bytes; their backing remains accounted by `tiles::given_total()` as tiles are assigned. Pool free ranges remain accounted by the existing `pool::texture_room()` subtraction.
- Added tests in `resource.rs`:
  - `pending_texture_bytes_respect_local_budget_headroom`
  - `pending_texture_bytes_respect_shared_budget_headroom`
  - `pending_texture_bytes_are_in_addition_to_pool_and_target_accounting`

### Safety and correctness notes

- One new unsafe block was added: `host.device.GetResourceAllocationInfo(0, &[d])` in `host_texture_as()`.
- Its adjacent `// SAFETY:` invariant: `d` is the normalized, single-resource D3D12 description used by the following creation path; `host.device` is the live host device acquired immediately above.
- No pointer arithmetic, raw ownership, or COM lifetime manipulation was added.
- The reservation is not released before the live `KINDS` bytes are incremented, avoiding an admission gap.
- On a reservation failure, `hosted()` returns without setting `r.host.refused`, so a temporary budget shortage does not permanently suppress that texture.
- A publication check was moved ahead of `HostTexture.filled`, held-level counters, and grown-state consumption. This avoids Drop subtracting KINDS bytes that were never published if the reservation invariant is violated.
- Pool growth is still managed by the existing 64-MiB pool. The reservation uses the placed resource's allocation size; free block capacity continues to be excluded by `pool::texture_room()`. No pool growth or retention policy was changed.

### Stage 2A commits

- `7ade6540393132ba336ba8e0ed0594a153c279ee` — reservation accounting and pre-allocation admission.
- `a7c25f3588b0ffc0409580abafbfc77b351fd8e3` — local/shared/pool headroom tests.
- `4ed704bd9f5152e683f381a55ce00e965bd85e2a` — correct exact-boundary test values.
- `344b377a321c5abcd7c6300b443d79f6eb39662f` — fix publication ordering so failed validation cannot underflow KINDS.
- `17da8497ca8e9f5d636667aa38653e2fbb586488` — move held/grown accounting after reservation validation.

## Stage 2B — Atomic per-frame upload reservations implemented (2026-11-30)

Status: **implemented in the target branch; source-level review completed; build/test verification pending.**

### Files and exact functions changed

- `crates/victory-gpu/src/draw.rs`
  - Added `FrameUploadBudget` with a per-frame `AtomicU64` and CAS-based `reserve()`.
  - Added `FrameUploadReservation`: Drop rolls back uncommitted bytes; `commit(actual)` reconciles the preflight estimate with the actual staging read size.
  - Added `frame_upload_budget(frame)`: a short mutex selects a shared `Arc` for the current frame. Older-frame callers cannot roll the global frame backward; outstanding old-frame guards retain their own counter and cannot subtract from the new frame.
  - Replaced the old `FRAME.swap()` plus `SPENT.store(0)` reset and the check-then-add counter with the shared per-frame reservation object.
  - `State::heap_textures()` reserves `texture::title_span(resource, first)` before `ahead::take()` or `readable()`; the reservation is committed against the actual `texture::staged()` read bytes. Table-only and unchanged slots do not reserve. Every break/continue/error path drops an uncommitted guard automatically.
  - The early/bake pass still receives an allowance additive to bytes already spent when that pass begins; concurrent passes share the same CAS counter.
- Added tests in `draw.rs`:
  - `concurrent_reservations_never_exceed_the_frame_limit`
  - `rollback_commit_and_frame_replacement_are_isolated`

### Important estimate correction

The staging source audit confirmed `Staging.read` is the full selected mip span (`layout.bytes_from(first)`) even when some title pages are absent: absent pages are zero-filled. Therefore the preflight reservation uses the full `title_span()`, not merely the mapped-byte count. This avoids under-reserving partially mapped textures.

### Safety and correctness notes

- No unsafe blocks were added in `draw.rs`.
- The reservation guard owns an `Arc<FrameUploadBudget>`; a frame rollover replaces only the global Arc. It cannot reset or corrupt an older frame's counter.
- If the actual staged byte count exceeds the preflight estimate, the code accounts for the full actual count and emits a warning rather than silently undercounting. This should be zero in normal operation; any warning indicates the preflight bound needs correction.
- The frame selector rejects stale older-frame work after a newer frame budget has been installed.
- No pipeline cache, resource retirement, DirectStorage buffer reuse, or D3D12 state filtering code was changed.

### Stage 2B commits

- `cf6611974952431d8a7f6daa19ef3a341cdc2e68` — per-frame CAS reservation and RAII guard.
- `dd5b1acbceb20ecd58a6cb51dc06dbbaad59bcd9` — reserve the full selected staging span for partially mapped textures.

### Stage 2 verification

- Target Rust files modified in Stages 2A/2B: **2** (`resource.rs`, `draw.rs`).
- Added tests: **5** total (3 pending-memory admission tests; 2 per-frame budget tests).
- New unsafe blocks: **1**, with the invariant documented above. No other unsafe blocks modified.
- Rust unsafe audit remains **16 / 260** files inspected; 244 remain. The one new block was reviewed locally but this does not count as a full semantic re-audit of the whole file.
- `cargo check`: **not run**.
- `cargo test`: **not run**.
- `cargo clippy`: **not run**.
- GitHub commit status and commit-associated workflow results were empty for the checked head; no CI validation is available to report.
- No FPS, RAM, GTT, stability, or device-loss improvement is claimed until the local build and game run validate these changes.

Rejected during Stage 2: post-upload-only CAS; counting only mapped bytes for a staging buffer that still reads the full mip span; resetting a shared counter while older RAII guards can still roll back; setting `host.refused` on temporary admission denial; publishing a host texture before its reservation is reconciled.

Next: Stage 3 fence-safe staging, residency/eviction and copy-path audit. Revisit the staging-version fence proof and all tiled-backing admission paths before changing reuse or retirement behavior.


## Stage 3A — Fence completion and staging lifetime audit (2026-11-30)

Status: **fence failure handling hardened; staging reuse policy audited and preserved.**

### Existing staging invariant confirmed

- `crates/victory-gpu/src/texture.rs`
  - `staging_is_exclusive()` requires both `Arc::strong_count(staging) == 1` (the global staging table is the sole owner) and `completed_submission >= last_submission`.
  - `staging()` holds the global `STAGING` map mutex while checking the serial, mip coverage, ownership count, and completed-submission watermark. A non-exclusive old version is replaced in the map but remains alive through outstanding list references.
  - `PreludeUpload::record()` publishes the logical submission token with `last_submission.fetch_max(..., Release)` before recording `CopyTextureRegion`. The list's deferred upload retains the staging Arc through its submission.
  - `HostList::reset()` clears deferred uploads only after the list's last submission has finished. The staging pool's `StagingPiece` is returned only when the final Arc drops; the pool's additional resting delay is extra retention, not the fence proof.
- `crates/victory-gpu/src/host.rs`
  - `submissions().1` is the contiguous logical finished-submission watermark consumed by staging reuse and retirement.
  - Normal submission, non-relay settle, and relay landing are the three paths that can advance `FINISHED`.
  - `retired_ready()` and `bury()` require both fence completion (plus optional submission lag) and the configured N+2 frame grace. This policy was preserved.
- `crates/victory-gpu/src/texture/ahead.rs`
  - The target already avoids Protonida's failed-copy completion bug. `Worker::work()` calls `finish(jobs)` only on `copy()` success. On error it sets `FAILED`, notifies waiters, and retains the worker plus the jobs' `ON_THEIR_WAY` ownership in `FAILED_WORKERS`. No change was needed; preserve this failure quarantine.
- `crates/victory-gpu/src/pool.rs`
  - Staging pieces return to the pool only after their owning `Staging` Arc is destroyed. The pool's time-based resting queue is therefore an additional reuse delay, not the primary GPU synchronization mechanism. Texture heap blocks also use started/finished submission watermarks and aliasing barriers on first use. No pool reuse policy was weakened.

### Concrete defect found and fixed

The audit found that three host-fence paths could advance `FINISHED` without proof of completion:
1. Normal `Host::submit`: a failed queue `Signal` / `SetEventOnCompletion` only logged a warning, then the code still stored `FINISHED = this_submission`.
2. Non-relay `Host::settle`: a failed `SetEventOnCompletion` only logged a warning, then read-back/landing work continued and `FINISHED` could advance.
3. Relay worker: `GetCompletedValue() == u64::MAX` (D3D12's device-removed sentinel) could be treated as every fence being complete by the numeric comparison in `landable()`.

Changes in `crates/victory-gpu/src/host.rs`:
- Added `fence_completed(expected, completed)`, which rejects both an incomplete fence and the `u64::MAX` device-removed sentinel.
- Added `fence_watermark_rejects_incomplete_and_device_removed_values`.
- Normal submission now treats signal/setup failure, failed event wait, or a fence value below the signalled value as fatal through `fail()`. `FINISHED` cannot advance on those paths.
- Non-relay settle now requires a successful event setup, successful wait result, and a completed fence value before it processes read-backs or stores `FINISHED`.
- Relay worker rejects the device-removed sentinel before calling `landable()`; it also fails rather than retrying indefinitely or landing work if event setup/wait fails, and verifies the completed value after the wait.
- No pipeline, resource retirement, DirectStorage, or D3D12 state filtering policy changed.

### Unsafe review

- No new unsafe operation was introduced. Existing queue/fence/event FFI operations were split into smaller unsafe scopes so each call has an adjacent `// SAFETY:` invariant.
- Ten unsafe scopes were re-scoped across relay wait, non-relay settle, and normal submission. Each is documented: host-owned queue/fence/event, closed lists, signalled fence target, or the relay thread's live event.
- No raw pointer, ownership transmute, or COM lifetime rule was changed.
- The existing `PreludeUpload::record()` fence publication ordering was preserved.

### Stage 3A verification

- Target files modified: `crates/victory-gpu/src/host.rs` only.
- Test added: **1** pure fence-watermark test.
- Rust unsafe audit remains **16 / 260** files inspected; 244 remain. No new unsafe operation; 10 existing FFI scopes were isolated and locally reviewed.
- `cargo check`, `cargo test`, `cargo clippy`: **not run**; no Cargo execution environment or successful CI run is available here.
- No game stability or performance improvement is claimed until a local build/run confirms it.

Next Stage 3B: account for tile-heap free capacity and in-progress tile mappings; audit per-level allocation, residency pressure, and copy-path budgets. The tile pool currently reports allocated tile bytes separately from 64-MiB heap capacity, and that distinction is not yet integrated into the global card-headroom calculation.


## Stage 3B — Tile-pool accounting, residency and copy-path review (2026-11-30)

Status: **tile-pool pending accounting implemented; existing residency and copy-failure protections audited and preserved. Stage 3 complete.**

### Files and functions changed

- `crates/victory-gpu/src/tiles.rs`
  - Added `PENDING_BYTES`, `PendingTileBytes`, and `TileAllocation`.
  - `take()` now publishes pending tile bytes before it takes free runs or grows a 64-MiB heap. If allocation exits before mapping is committed, `TileAllocation::drop()` returns the runs and the pending-byte guard rolls back.
  - `TileAllocation::commit()` increments `STATS[2]` before releasing pending bytes, so the accounted total cannot briefly disappear between “pending” and “given”.
  - `give_locked()` holds the allocation guard through `UpdateTileMappings` and commits only after the mapping call has been issued. The existing queue order (mapping before the list's copy) and texture lifetime are unchanged.
  - Added `pending_bytes()`, `pool_room()`, `pool_room_for_pending()`, and the tested `pending_overflow()` / `free_pool_bytes()` accounting helpers.
  - Updated `status()` to report tile heap capacity, given bytes, free bytes, and pending bytes separately.
  - Tile heap `CreateHeap` failures now feed `residency::allocation_error()`, applying the existing 500-ms E_OUTOFMEMORY upload cooldown.
  - Added `free_pool_capacity_excludes_mapped_and_pending_tiles` with boundary and overflow assertions.
- `crates/victory-gpu/src/resource.rs`
  - `texture_room_with_pending()` now includes free capacity from both the ordinary texture pool and the tile pool.
  - It includes pending tile bytes in the explicit filled-texture cap and sweep target. Tile bytes within existing free heap capacity reduce the free-pool term; only pending bytes beyond existing free capacity are added separately while heap growth is pending.
  - The shared-budget check avoids counting already committed tile heap capacity twice; it adds host reservations and only tile pending overflow.
  - Existing host allocation reservations remain included in the same admission path.

### Residency and copy-path audit

- `crates/victory-gpu/src/residency.rs` already contains the useful Protonida-style policies; no duplicate module or new thresholds were added:
  - `GlobalMemoryStatusEx` sampling with a cached commit sample.
  - One-second pressure refresh and hysteresis over physical and commit headroom.
  - Limited-host thresholds for systems with 32 GiB RAM or less; the target laptop therefore uses the limited-host path.
  - 500-ms `E_OUTOFMEMORY` retry cooldown.
  - Separate admission for a new texture pass and growth of a new staging buffer, while allowing reuse of existing staging-pool ranges.
  - Soft per-frame prefetch limits under pressure and critical commit pressure.
- Integration already exists:
  - `host::sweep()` refreshes residency pressure and trims spare scratch chunks when pressured.
  - `draw::State::heap_textures()` checks `admit_texture_pass()`, applies `prefetch_limit()`, and preserves due slots when staging is deferred or upload is refused.
  - `texture::staging()` reuses existing pool ranges first and checks `allow_staging_growth()` before creating a new upload buffer.
  - `resource::host_texture_as()` and upload-buffer creation already call `allocation_error()`; tile heap growth now does too.
- `crates/victory-gpu/src/texture/ahead.rs` was reviewed again. The target's worker does not reproduce Protonida's failure bug: `finish(jobs)` runs only after `copy()` succeeds. On failure, it sets the failure latch and retains the worker, command allocator/list/fence, and in-flight jobs in `FAILED_WORKERS`. Preserved unchanged.
- `crates/victory-gpu/src/pool.rs` remains unchanged. Its 64-MiB texture blocks, free-range accounting, submission-watermark eligibility, and COM resource-reclaim callback were preserved. The staging-piece lifetime remains tied to the final staging Arc; the resting delay is supplementary, not a fence substitute.
- `crates/victory-gpu/src/texture.rs` remains unchanged in Stage 3. Its per-staging-allocation `last_submission` token plus sole-owner Arc test remains the reuse gate. The host fence changes in Stage 3A make the completed watermark trustworthy before a list can reset and release its staging Arc.
- Tile writes initiated by the card itself still use the emergency `card_wrote_on()` path even when normal held-level allocation is denied. This is intentional: dropping backing for an already-issued card write would lose data. Do not apply the normal prefetch gate to those writes.

### Stage 3B verification and counters

- Files modified in Stage 3B: `tiles.rs`, `resource.rs`.
- Test added in Stage 3B: **1** pure pool-accounting test (free capacity, mapped bytes, pending bytes, and overflow).
- Unsafe blocks added: **0**. Existing `UpdateTileMappings` SAFETY comment was updated to name the guarded allocation's exact range arrays.
- The tile pending guard contains no raw pointers or unsafe code.
- Rust unsafe audit remains **16 / 260** files inspected; 244 remain.
- `cargo check`, `cargo test`, `cargo clippy`: **not run**; no Cargo execution environment or successful CI run is available here.
- No measured memory, FPS, or stability improvement is claimed until local build and game logs verify it.

### Stage 3 summary

- Per-staging-allocation fence exclusivity: preserved and audited.
- Submission completion: false-positive completion paths now fail closed.
- Resource retirement and DirectStorage reuse: preserved.
- Upload-ahead failure path: preserved; target already quarantines failed jobs and workers.
- Host RAM pressure and staging growth admission: existing policies audited; tile heap OOM now joins the retry cooldown.
- Texture-pool and tile-pool free/pending accounting: integrated without raising the 768-MiB texture cap or 1,536-MiB target reserve.

Next: Stage 4 queue backpressure, pool fragmentation/retirement, unified telemetry and the full 260-file Rust/unsafe audit. Current audit count remains 16 / 260; continue by fully reading files, not merely counting keyword matches.


## Stage 4A — Queue bounds, copy-queue failure handling and spare-pool retention (2026-11-30)

Status: **targeted queue and retention work implemented; source review complete for the listed paths; build/test verification pending.**

### Queue audit

- `crates/victory-gpu/src/texstore.rs`: cache-only disk writes use `sync_channel(2)`, one worker job may be in progress, and enqueue uses `try_send`. A full queue drops optional cache work rather than stalling the render thread or retaining another full texture copy. Preserved.
- `crates/victory-gpu/src/texture/ahead.rs`: speculative uploads are bounded by **96 MiB** in flight, **16 MiB / 64 textures** per batch, and **512 total queued/in-flight jobs**. Byte and job reservations use CAS loops. Failed copy jobs remain quarantined in `FAILED_WORKERS`; no change.
- `crates/victory-gpu/src/queue/behind.rs`: asynchronous submit depth defaults to **64 runs** (configurable by `VICTORY_SUBMIT_DEPTH`), and presents default to **1 frame** (`VICTORY_SUBMIT_FRAMES`). The line waits for run/present limits. No change: the queue is deliberately allowed about two frames of work, and a tighter limit without frame-time measurements risks starving the GPU.
- `crates/victory-gpu/src/host/upq.rs`: optional `VICTORY_UP_QUEUE` had a failure hole. If copy-list execution succeeded but the subsequent queue `Signal` failed, the old code could return the slot for reuse without a completion fence. The drawing-queue `Wait` fallback also ignored CPU fence-wait failure.

### Changes

- `crates/victory-gpu/src/host/upq.rs`
  - Split copy-list recording from execution and fence signalling. A recording failure before execution may safely return the slot; after `ExecuteCommandLists`, a failed `Signal` now calls `host::fail()` and cannot return the slot.
  - If the drawing queue cannot enqueue its wait, the CPU fallback must successfully block on `SetEventOnCompletion` and verify `GetCompletedValue()`. A failed wait or a device-removed sentinel fails closed.
  - Added the completed-value query with an adjacent `// SAFETY:` invariant; it reads the queue's own host-owned fence.
  - Bounded the optional queue's idle cache to **one free slot**, and retain a bounce buffer only when it is at most **64 MiB**. All return paths use the same `return_slot()` policy.
  - Added per-frame telemetry for dropped free slots and the bounce-buffer bytes released.
  - Added `spare_pool_keeps_one_slot_and_bounds_its_bounce_buffer`.
- `crates/victory-gpu/src/host/send.rs`
  - Reduced retained shadow-send memory from 768 MiB to **256 MiB** on limited-host-RAM systems (the target's 16-GiB laptop qualifies); normal-memory hosts retain the existing 768-MiB limit, and on-card mode retains 256 MiB.
  - Added `limited_host_ram_keeps_a_smaller_shadow_send_pool`.
  - Existing best-fit reuse and largest-first trimming remain unchanged.

### Pool fragmentation review

- `crates/victory-gpu/src/pool.rs` free ranges are ordered and adjacent ranges are coalesced on return. Texture blocks use the started/finished submission watermark, aliasing barriers for permitted unripe first use, and the existing resting delay.
- `Ranges::take()` remains first-fit. No best-fit scan was introduced: there is no measured fragmentation trace showing it is a bottleneck, while scanning all free ranges would add CPU work to a hot allocation path.
- Pool spare count, resting delay, and DirectStorage buffer reuse were preserved.

### Unsafe review and verification

- New unsafe operations in this substage: **1** (`ID3D12Fence::GetCompletedValue` in the upload-queue CPU fallback), with an adjacent SAFETY invariant. Existing queue/list/fence calls were split into narrower documented unsafe scopes.
- The two existing `unsafe impl Send` invariants in `host/upq.rs` were re-read: `Slot` contains free-threaded D3D12 COM objects used by one submission at a time; `Queue` is moved as a value protected by the static queue mutex.
- No unsafe code was added to `host/send.rs`.
- Added tests: **2** (one upload-queue spare policy; one limited-host shadow-send retention policy).
- The 260-file Rust inventory remains **16 / 260** files inspected in the existing ledger. The additional files above received focused queue/lifetime review but are not counted as fully audited until their complete unsafe and ownership paths are signed off.
- `cargo check`, `cargo test`, `cargo clippy`: **not run**; no local Cargo runner or successful CI result is available.
- No performance result is claimed. The upload queue is off by default in the 860M settings, so its changes only affect explicit `VICTORY_UP_QUEUE=1` runs. The shadow-send retention cap applies to the default send path.

Rejected: unbounded retention of large copy-queue bounce buffers; returning a slot after an executed-but-unfenced copy; ignoring CPU fallback wait errors; tightening the async-submit queue depth without frame-time evidence; replacing first-fit with best-fit absent fragmentation measurements.

Next Stage 4B: unified memory/upload/tile telemetry and continue the semantic `unsafe` audit beyond the initial 16-file inventory. Keep the full audit count conservative.


## Stage 1 supplement — Protonida source study (2026-11-30)

**Repository inspected:** [deynesdev/Protonida](https://github.com/deynesdev/Protonida), public `main`, commit `95762a8560cf57ecc4fb03f3e5513851cd79a717`.

The URL was already present in the preceding repository comparison, and the public GitHub API was accessible without a token. I inspected the source remotely through GitHub; no local clone was made and the main release tree was not touched. The local machine's Git remotes, sibling directories, and local environment files are not exposed in this GitHub-only workspace, so those could not be checked.

### Protonida files read and design map

- `crates/victory-gpu/src/residency.rs`
  - `MemoryStatus`, `Pressure`, `limited_host_ram()`, `refresh()`, `admit_texture_pass()`, `allow_staging_growth()`, `prefetch_limit()`, `allocation_error()`, `upload_refused()`, `has_upload_reserve()`, and `has_growth_reserve()`.
  - Uses cached `GlobalMemoryStatusEx` sampling, physical/commit headroom, hysteresis, E_OUTOFMEMORY cooldown, separate pass/staging admission, and pressure-dependent prefetch limits.
  - Target already has the same policy family. Its 860M profile is more conservative at the physical/commit thresholds and upload limits; no threshold relaxation was ported.
- `crates/victory-gpu/src/resource.rs`
  - Read the title-memory allocator path: `AllocRoutine`, `FreeRoutine`, `PageMapper`, `ManyPageMapper`, `Memory`, resource attributes, and the resource/hosted admission paths.
  - This allocator adapts the title's allocator/page-mapping contract. It is not a drop-in replacement for the D3D12 host texture allocator. Target already contains the same allocator family; the useful missing piece was concurrent host-texture admission, addressed in Stage 2A with an RAII byte reservation.
  - Protonida's `hosted()` path does not reserve pending host-copy bytes globally before allocation; the target's reservation is stronger.
- `crates/victory-gpu/src/pool.rs`
  - Read `Ranges::take/give`, `Block`, `Ripe`, `Pool::take_ripe`, pool growth, and retirement.
  - Uses ordered free ranges with adjacent-range coalescing, submission started/finished watermarks, bounded spare blocks, and a 500-ms retry delay after failed block growth.
  - Target already has the same core range/coalescing, retirement, and growth-cooldown design. First-fit was retained; no best-fit scan was introduced without fragmentation evidence.
- `crates/victory-gpu/src/texture.rs`
  - Read `Staging`, the `STAGING` map, `staging()`, staged-memory lookup, and prelude upload recording.
  - Protonida relies on `Arc<Staging>` ownership and list retention to keep a staging piece alive. The target additionally tracks `last_submission` per staging allocation and requires both sole Arc ownership and a completed-submission watermark before reuse. The target's stronger fence gate was preserved, not replaced.
- `crates/victory-gpu/src/draw.rs`
  - Read `heap_textures()`, `SPENT`, `FRAME`, stage-time and byte-budget checks, prefetch selection, and staging deferral.
  - Protonida uses a check-then-add pattern (`SPENT.load()`, work, then `fetch_add()`), so concurrent recording threads can all pass the same budget check. The target's Stage 2B compare-exchange reservation is stronger and was retained.
- `crates/victory-gpu/src/upload.rs`
  - Read `Arena`, `Upload`, block reservation/release, `VirtualAlloc2`, write-watch, and pointer lifetime.
  - The target file is materially identical. The 4-MiB arena / 64-KiB block design and address window are already present. `list.rs` retains each `Upload` until the list's submission has completed and reset; no port needed.
- `crates/victory-gpu/src/fence.rs`
  - Read the title-facing `Fence` shim, value tracking, waiter list, set/signal/completed handling, and event completion.
  - This is the title API fence shim, not the host D3D12 submission-fence completion mechanism. It was not transplanted into host retirement.
- `crates/victory-gpu/src/host.rs`
  - Read submission counters, `Host::submit`, settle/retire paths, and the relay/fence completion paths.
  - Protonida contains fail-open completion paths: failed waits/event registration can still allow the completed watermark to advance. Target Stage 3A was hardened to fail closed and validate the actual completed fence value.
- `crates/victory-gpu/src/host/upq.rs`
  - Read `Queue`, `Slot`, copy-list recording/execution, queue signalling, drawing-queue wait, and slot return.
  - The source has the same executed-but-unfenced and ignored CPU-fallback-wait failure hazards that were fixed in target Stage 4A.
- `crates/victory-gpu/src/texstore.rs`
  - Read `Store`, `Job`, cache worker, detile/write path, and memory retention.
  - Protonida uses an unbounded `mpsc::channel` and copies full texture payloads into queued jobs. Target already had a two-entry `sync_channel`; Stage 4B adds a byte reservation covering queued and in-flight source plus detiled output.
- `crates/victory-gpu/src/tiles.rs`
  - Read tile heap allocation, free-run selection/return, mapping, and status reporting.
  - No pending-tile byte accounting exists in the inspected Protonida path. Target Stage 3B adds pending allocation accounting and exposes free/pending bytes.
- `crates/victory-gpu/src/host/send.rs`
  - Read mapped shadow-send memory, CPU copy ranges, compute pipeline setup, and retirement reuse.
  - The target already had this design; Stage 4A narrows retained memory on limited-host-RAM systems and replaces a COM-pointer transmute with a borrowed interface pointer.
- `crates/victory-gpu/src/texture/ahead.rs`, `crates/victory-gpu/src/host/send.rs`, and the relevant renderer/descriptor call paths were cross-checked against target queue ownership and lifetime rules.

### Porting decisions from the comparison

1. **Already present in target:** memory-pressure sampling/admission, 500-ms failed-growth retry, coalescing pool ranges, 64-KiB/4-MiB upload arenas, upload-ahead byte/job limits, staging pool reuse, and submission-aware pool retirement.
2. **Target is already stronger:** per-staging-allocation submission token plus sole-owner Arc gate; fail-closed host fence completion; atomic per-frame upload reservations.
3. **Ported or strengthened in target during this campaign:** host texture reservation/rollback; tile-pool pending accounting; tile heap OOM cooldown; upload-queue fence fail-closed handling; limited-host spare-pool caps; texture-store queued/in-flight byte reservations.
4. **Rejected:** Protonida's title-memory allocator as a wholesale replacement (different contract); its lower pressure thresholds (unsafe for a 16-GiB shared-memory APU); its staging reuse policy in place of the target's stronger fence token; its unbounded texture-store channel; and its check-then-add upload budget.

## Stage 4B — Unified admission telemetry and byte-bounded texture-store work (2026-11-30)

Status: **implemented; local build/test verification pending.**

### Files and functions changed

- `crates/victory-gpu/src/texstore.rs`
  - Added `JOB_BYTES`, `JOB_BYTES_LIMIT_LIMITED` (256 MiB), `JOB_BYTES_LIMIT_NORMAL` (512 MiB), `try_reserve_bytes()`, and RAII `JobBudget`.
  - The reservation is acquired before `tiled.to_vec()` and accounts for both the queued source copy and detiled worker output. On the target's limited-host path, total queued plus in-flight store work is capped at 256 MiB, so a large texture is skipped rather than creating multiple full-size retained copies.
  - The guard travels with `Job` through `kept()` and remains alive until the worker finishes its cache write. Queue-full, duplicate, detile-error, worker-exit, and early-return paths release it by drop.
  - Added byte/job skip telemetry and current in-flight budget telemetry to `line()`.
  - Added `texture_store_job_byte_reservations_are_atomic_and_bounded` and `job_budget_guard_releases_reserved_bytes_on_drop`.
- `crates/victory-gpu/src/resource.rs`
  - Added `admission_line()`, reporting live filled bytes, pending host reservations, pending tile bytes, combined accounted bytes, explicit cap, texture-pool free bytes, and tile-pool free bytes.
- `crates/victory-gpu/src/draw.rs`
  - Added `upload_budget_line()`; rejected atomic reservations and actual-over-estimate bytes are counted and logged with the current frame's accounted bytes.
- `crates/victory-gpu/src/host.rs`
  - The periodic diagnostics line now emits tile-pool, resource-admission, and frame-upload-budget telemetry together.

### Audit counters

- Repository tree on the target branch confirms **260 Rust files**.
- Initial unsafe keyword inventory remains **16 / 260**; that is an inventory scan, not a semantic sign-off.
- Full file-level semantic unsafe/lifetime reviews completed so far: **4 / 260** (`host/upq.rs`, `host/send.rs`, `texstore.rs`, `upload.rs`). Additional focused reviews of `host.rs`, `resource.rs`, `draw.rs`, `pool.rs`, `tiles.rs`, `texture.rs`, `texture/ahead.rs`, `queue/behind.rs`, `shadow.rs`, and `list.rs` are not counted as complete files yet.
- New unsafe operations in Stage 4B: **0**. The upload-buffer Map path now rejects a null mapping before exposing the pointer; the compute PSO setup uses `Interface::as_raw().cast()` instead of `transmute_copy`.
- Stage 4A's single new unsafe fence query remains documented next to `GetCompletedValue()`.
- Tests added in Stage 4B: **2**. The concurrency test uses a local atomic; the RAII rollback test uses a dedicated static counter to avoid interference with unrelated tests.
- `cargo check`, `cargo test`, and `cargo clippy`: **not run**. No local Cargo execution environment or successful CI result is available here.

Next: continue Stage 4C by auditing the remaining Rust files and unsafe blocks, then review the pool and queue changes against local compile/test output before moving to extra stages.


## Stage 4C — Unsafe-surface reduction and CI-path check (2026-11-30)

Status: **targeted unsafe reduction implemented; broad 260-file audit remains in progress.**

- `crates/victory-gpu/src/texture.rs`
  - Added typed `resource_ptr(&ID3D12Resource)` using `Interface::as_raw().cast()`.
  - Replaced all **10** borrowed `D3D12_TEXTURE_COPY_LOCATION.pResource` `transmute_copy` operations with the typed pointer helper. The COM owner remains alive through command recording (the staging Arc, alias Arc, local resource, or host-list keep).
  - Rewrote the `Staging` and `Through` `unsafe impl Send/Sync` comments to state the actual ownership, exclusive staging-lease, immutable-footprint, and single-drawing-queue invariants.
  - No new unsafe operation was introduced; 10 unnecessary unsafe pointer conversions were removed.
- `crates/victory-gpu/src/host/send.rs`
  - Replaced the compute root-signature `transmute_copy` with a borrowed `Interface::as_raw().cast()` pointer.
  - Clarified the persistent mapped-memory `Send` invariant.
- `crates/victory-gpu/src/host.rs`
  - `upload_buffer()` now rejects a null pointer even if `Map` reports success, before exposing it to raw-pointer writers. The Map safety comment now states the resource/mapping lifetime.
- `crates/victory-gpu/src/pool.rs`
  - Focused review of all unsafe sites: mapped staging pointer arithmetic and zeroing are bounded by the exclusively allocated `Piece`; the custom COM `Reclaim` object uses a static three-entry IUnknown vtable and atomic refcount; the texture's private-data interface holds the reclaim object until resource destruction; on `SetPrivateDataInterface` failure the object is deliberately forgotten so the piece is never reused under a possibly live texture; placed-resource creation uses a live heap and uniquely reserved range.
  - Existing range coalescing, submission watermark, and resting delay remain unchanged.
- Unsafe audit count: **6 / 260** files have completed file-level unsafe/lifetime sign-off (`host/upq.rs`, `host/send.rs`, `texstore.rs`, `upload.rs`, `pool.rs`, `texture.rs`). The initial keyword inventory remains 16 / 260. `resource.rs`, `host.rs`, `draw.rs`, and `shadow.rs` still require full file-level sign-off.
- The target's `.github/workflows/ci.yml` runs Clippy (default and all-features), default tests, and diagnostics tests on pull requests; push triggers are only `main` and `a-publier`. It has no `workflow_dispatch` trigger. I did not open a pull request or push to a release branch just to trigger CI. No build/test result is claimed.

Next: continue the semantic unsafe audit file by file, starting with `resource.rs`, `host.rs`, `draw.rs`, and `shadow.rs`; then review Stage 4 changes against the local Windows cross-build and game logs.


CI follow-up: GitHub Actions currently reports **0 runs** for `laptop-860m-30fps-memory`. The workflow is configured for pull requests and pushes to `main` / `a-publier`, not pushes to this working branch. No pull request was opened. Local Cargo commands remain unexecuted.


Texture unsafe-audit detail: all production and test unsafe sites in `texture.rs` were reviewed against their mapped-buffer, COM-resource, command-list, VirtualQuery/working-set, and test-allocation lifetimes. The ten borrowed COM-pointer `transmute_copy` sites were replaced by the safe typed `resource_ptr()` helper. `Staging` reuse remains gated by sole-Arc ownership plus the completed submission watermark; `Through` metadata is immutable and its shared GPU scratch use is serialized by the drawing queue. Full audit count is now 6 / 260.


## Campaign continuation — Stage 1 revalidation and Stage 2 implementation review (2026-11-30)

### Stage 1 — Protonida discovery and source study: revalidated complete

- GitHub repository search resolved the public source to `deynesdev/Protonida`; its clone URL is `https://github.com/deynesdev/Protonida.git`, default branch `main`.
- Recursive Git tree resolved to source commit `95762a8560cf57ecc4fb03f3e5513851cd79a717`; tree contains 242 Rust files. The target branch tree contains 260 Rust files.
- Read-only GitHub inspection was used instead of cloning. This kept Protonida outside the target repository and did not create any files in the release tree. A local scratch clone was unnecessary for source inspection and is not available through this connected GitHub-only workspace.
- Local `git remote -v`, sibling-directory inspection, and local environment/config inspection remain **not accessible here**. The Protonida URL was already recorded in the prior repository-comparison context, so no URL or access token was required.
- Source paths revalidated against the Protonida recursive tree: `crates/victory-gpu/src/{residency,resource,pool,texture,draw,upload,fence,host,texstore,tiles,descriptor,shadow}.rs`, `crates/victory-gpu/src/texture/ahead.rs`, `crates/victory-gpu/src/host/upq.rs`, and `crates/victory-gpu/src/host/send.rs`. The detailed function/data-structure notes and port/reject decisions remain in the preceding “Stage 1 supplement — Protonida source study” section.
- Additional comparison confirmation: Protonida's renderer-side `draw.rs` still uses load/check followed by a later increment for its per-frame staging budget. The target's `FrameUploadBudget::reserve()` uses a CAS loop and an RAII `FrameUploadReservation`, so the target implementation is the stronger design and should not be replaced with Protonida's version.
- No source code was changed in Protonida. No local clone, build, or test was performed.

### Stage 2 — Two-part admission: implementation review

The target branch already contains both requested mechanisms. This pass re-read their current call paths rather than reapplying duplicate changes.

**2A — Filled-texture host-copy admission**
- File: `crates/victory-gpu/src/resource.rs`.
- `reserve_filled_texture()` atomically adds estimated bytes to `RESERVED_FILLED_TEXTURE_BYTES` with `compare_exchange_weak`, checking the combined live + pending + tile accounting before the reservation succeeds.
- `FilledTextureReservation` is the RAII rollback guard. It is acquired in `host_texture_as()` before the D3D12 resource-creation path, carried through `hosted()`, checked against `HostTexture::bytes`, and dropped only after live `KINDS` accounting is published. All early returns release the pending reservation by Drop.
- The admission path uses the normalized D3D12 resource description and `GetResourceAllocationInfo`; an invalid/zero estimate defers creation. The post-creation actual-byte check rejects and drops an allocation larger than its reservation.
- No budget environment variable was increased. The configured 768 MiB texture-copy cap and 1536 MiB target reserve were left unchanged.

**2B — Per-frame upload admission**
- File: `crates/victory-gpu/src/draw.rs`.
- `FrameUploadBudget::reserve()` uses a CAS loop to reserve the preflight byte estimate before staging or recording copy work. `FrameUploadReservation::drop()` rolls back abandoned work; `commit(actual)` reconciles the actual uploaded byte count and records any estimate overrun.
- `frame_upload_budget()` keeps reservations attached to their frame's Arc, so a late recording thread cannot roll the global frame counter backward or debit a newer frame.
- Tests present in source cover concurrent admission at the byte limit, rollback, commit, and frame replacement isolation.
- Important bound: if actual bytes exceed the preflight estimate, the extra is accounted after recording and can exceed the configured frame limit for that frame. This is explicitly telemetry-visible as an overrun; correctness therefore depends on `title_span()` remaining a conservative upper bound. Keep this as a Stage 5 generated test/review item rather than pretending the post-hoc correction can retroactively prevent work already recorded.

### Stage 2 review counters and verification

- Target branch recursive tree: **260 / 260 Rust files exist**.
- Fully completed file-level unsafe/lifetime sign-offs remain **6 / 260**. Focused inspection of `resource.rs` and `draw.rs` is not counted as full-file sign-off; their remaining raw-pointer, COM lifetime, and FFI boundaries need a complete semantic pass.
- Current source scan found 94 lines containing the token `unsafe` in `resource.rs` and 46 in `draw.rs`. These are line counts, not distinct unsafe-block counts; they include comments, tests, and unsafe trait implementations.
- New unsafe operations in this continuation: **0**. No unsafe block or unsafe trait implementation was added.
- `cargo check --workspace --all-targets`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings`: **not run**. The GitHub connection exposes source and commit operations, not a local Cargo runner. The current branch commit has no reported status checks, and the checked-in workflow only runs on pull requests or pushes to `main` / `a-publier`; it does not run for this branch's ordinary pushes.
- No runtime, FPS, memory, or stability improvement is claimed from this source review.

### Rejected / deferred in this continuation

- Re-cloning Protonida into the target checkout: rejected; the remote read-only inspection already supplies the source and avoids polluting the working tree.
- Copying Protonida's `SPENT.load()` then `fetch_add()` upload-budget pattern: rejected; target CAS admission is stronger.
- Replacing target's fence-token staging lease with Protonida's Arc-only lifetime policy: rejected; target's per-allocation submission watermark is the stricter guard.
- Raising texture or target budgets: rejected; no evidence justifies changing either limit.
- Treating the frame-budget overrun counter as a hard cap: rejected; it is post-record accounting, not an admission barrier.

### Next execution stage

Continue Stage 3/4 review from the current branch state: finish semantic sign-off for `resource.rs` and `draw.rs`, inspect the completed-submission watermark and staging-map lock scope as one combined invariant, then proceed through `host.rs`, `shadow.rs`, and the remaining 254 Rust files. Preserve the conservative audit count until every file's unsafe and ownership paths have been reviewed.


## Stage 3 — Fence-safe staging and submission watermark review (2026-11-30)

Status: **existing target implementation re-reviewed; no new code change in this pass.**

### Files and exact paths reviewed

- `crates/victory-gpu/src/texture.rs`
  - `staging()` holds the global `STAGING` mutex while checking/reusing the map entry. A reuse requires matching resource serial and mip range, `Arc::strong_count() == 1`, and the stored `last_submission` no newer than the completed-submission watermark.
  - `PreludeUpload::record()` publishes the exact submission value with `last_submission.fetch_max(submission, Ordering::Release)` before recording any `CopyTextureRegion` that reads the staging allocation.
  - The list retains the `Staging` Arc through deferred ownership until the list has completed and reset. Thus the Arc lease covers both concurrent CPU recording and GPU in-flight use; the submission token is an independent backstop.
  - `let_go_idle()` only removes map-only staging entries after the idle time/frame policy; any list-held Arc keeps the allocation alive. `unstage()` removes only the map's reference and does not invalidate list-held owners.
- `crates/victory-gpu/src/host.rs`
  - `submissions()` reads the monotonic `STARTED` and `FINISHED` counters with Acquire ordering.
  - Submission completion is published only on the normal waited path or after ordered relay landing; the relay path processes flights in order before publishing the last landed submission. The D3D12 queue is ordered, so the completed value is a contiguous watermark, not merely an arbitrary maximum of independent queues.
  - `fence_completed()` rejects the D3D12 device-removed sentinel `u64::MAX`; the Stage 3A fail-closed handling prevents failed waits/event registration from being treated as completed work.
- `crates/victory-gpu/src/list.rs` and `crates/victory-gpu/src/host.rs`
  - List-owned staging references remain attached until the list's completion/reset lifecycle. No early release or reuse path was found in this focused pass.

### Lock/lifetime reasoning

- `staging()` takes the staging-map lock before cloning or replacing an entry. A concurrent caller cannot acquire a new map-derived Arc between the sole-owner count and the decision while that lock is held.
- An already-existing list/recording owner is reflected in the Arc count and blocks reuse.
- The fence token is stored before the GPU copy is recorded, so a partially recorded or subsequently submitted list cannot expose a staging buffer to a new writer without first publishing its submission value.
- The host completed watermark advances after the relevant queue fence has completed and (with relay) after ordered landing work. A failed wait is not a successful completion.
- The `STAGING` lock is not held while `host_tiled()` is queried; that lookup is intentionally performed first to avoid inversion with resource teardown/sweep lock order.

### Findings and decisions

- No new fence or staging race was established by this review. The target's dual gate (Arc exclusivity + completed submission token) is stronger than Protonida's list-retention-only design.
- Preserve the current staging design. Do not replace it with an Arc-only check, a time-based delay, or a larger staging ring without profiling evidence.
- The tests in `texture.rs` exercise exact fence boundaries, a list-held Arc, and concurrent readers of the exclusivity predicate. They are model tests, not a substitute for a live D3D12 stress run.
- New unsafe blocks or unsafe trait implementations: **0**.
- File-level unsafe/lifetime sign-off count remains **6 / 260**. This was a focused cross-file synchronization review, not a complete semantic audit of every unsafe site in `host.rs`, `texture.rs`, or `list.rs`.
- `cargo check`, `cargo test`, and `cargo clippy`: **not run**; the connected GitHub source interface cannot execute Cargo locally, and the branch has no CI status checks.

Next: complete full-file unsafe/lifetime sign-off for `resource.rs`, `draw.rs`, `host.rs`, and `shadow.rs`, then continue the 260-file inventory. Separately, run the focused staging/fence tests and the full Windows workspace CI from a real checkout before treating the implementation as runtime-validated.


## Windows cross-build follow-up — compile blockers from user run (2026-11-30)

Status: **four targeted source fixes committed; rerun required.**

The user installed/selected the intended `x86_64-pc-windows-gnu` target and supplied a Windows-target build output. The target compiled far enough to expose these source/test issues:

- `victory-shader/src/emit/mod.rs`: one test-only `HostShader` initializer omitted the newly required `half_views` field. Added `half_views: Vec::new()`.
- `victory-gpu/src/host.rs`: a unit test called `video_memory_values()` as a free function, but the helper is an associated function on `Host`. Qualified both test calls as `super::Host::video_memory_values(...)`.
- `victory-gpu/src/resource.rs`: allocation-info tests passed integer zero for the COM `This` pointer. Replaced those test arguments with `std::ptr::null()`; no production ABI or allocation behavior changed.
- `victory-loader/src/crash.rs`: removed an unused `Ordering` import reported by the same build.

Commits on `laptop-860m-30fps-memory` (sequential commits):
- `99bbe31726e57efb09911704db39b4407b8d2f93` — shader test initializer.
- `1b9c117d2b5a71319bd6acf24c480849470765ca` — host helper test calls.
- `ad0cbc3a67713150568f40d7749cb4a3edb82caa` — allocation-info test pointers.
- `80d50681b984c9245154defe0742a472902d5654` — unused import.

Verification: the supplied compiler output is the pre-fix evidence. These commits have **not** been compiled or tested by the GitHub interface. Await a fresh Windows-target `cargo check` / test build before declaring these blockers resolved. No runtime or performance claim is made.


## Windows API compatibility follow-up — second compiler report (2026-11-30)

Status: **source changes pushed; compile verification pending.**

The next Windows-target compiler report exposed API type mismatches against the workspace's `windows = 0.62.2` dependency and stale tile allocator tests. Changes made:

- `host.rs`: compare `WaitForSingleObject` results through the `WAIT_EVENT` newtype's numeric field and format that numeric value at all three fence waits.
- `host/send.rs`: pass a typed `ManuallyDrop<Option<ID3D12RootSignature>>` in the pipeline-state descriptor. The temporary cloned COM reference is explicitly released immediately after the synchronous creation call, including the error-result path.
- `resource.rs`: materialize the custom `repr(C)` resource description as a typed `D3D12_RESOURCE_DESC` for the windows 0.62 slice-based `GetResourceAllocationInfo` API. The existing layout/size assertions and resource-creation representation are the basis for this conversion.
- `texture.rs`: replace raw resource pointers in texture-copy locations with a small RAII wrapper. It stores a cloned COM interface in the generated `ManuallyDrop` union field, borrows the location for `CopyTextureRegion`, and releases the temporary reference on drop.
- `tiles.rs`: update the allocator test to release uncommitted `TileAllocation` values by dropping them, exercising the allocator's existing RAII rollback rather than treating the allocation as an obsolete tuple.

Relevant sequential commits:
- `7cd2ac6556e18d31cea939c57845d87b1a989dd6` — WAIT_EVENT comparisons.
- `97139846b309adc4f87875a4488fdde039153f6d` — pipeline descriptor COM ownership.
- `2251b02cdf23a190010a4f479b9673db9340ab12` — typed resource allocation descriptor.
- `06e4845bdc3959ea3390e4cdbf28cb3562e7587d` — copy-location COM ownership.
- `8b2bc88b69b2e2e07f6fad28737330f9a1106813` — tile allocation test update.
- `54de67100d1f201df9559f25ccf517f6588e98c2` and `8abcd1f4639f361f44f43fed9a8332d85ebe776e` — WAIT_EVENT formatting follow-ups.
- `c17ba8279071da90f3828f2f71d90a55cf2a6de8` — clarify pipeline descriptor lifetime comment.

No Cargo build, test, Clippy run, or game run has been performed by the GitHub interface. These changes are not yet verified to compile. In particular, the COM union wrappers and the descriptor layout conversion require confirmation from the next Windows-target build. No runtime performance claim is made.
