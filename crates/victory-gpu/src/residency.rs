//! Host-memory admission for speculative texture work and reusable upload storage.
//!
//! From codec-d/cool_fox (641835a4, fabb872a, c64fc9b4, 08e4574d, e94d277a).
//! Only with `VICTORY_RESIDENCY=1` ([`on`]) is system memory sampled once a
//! second. Larger hosts enter pressure at 3 GiB physical / 4 GiB commit
//! headroom; limited hosts (32 GiB RAM or less, or
//! `VICTORY_RESIDENCY_LIMITED=1`) enter at 4 / 6 GiB and recover above 6 / 8.
//! During pressure, speculative texture prefetch is capped at 64 MiB per frame
//! on larger hosts and 8 MiB on limited hosts; critical limited-host pressure
//! cuts it to 2 MiB. New staging growth also keeps a larger commit reserve.
//! Off, nothing here changes anything, except that for 500 ms after the card
//! refused memory (E_OUTOFMEMORY) the texture pass stops ([`upload_refused`]).
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const MIB: u64 = 1 << 20;

/// `VICTORY_RESIDENCY=1`: the memory budgets of this module (off by default).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RESIDENCY").is_some_and(|v| v == "1"))
}
const GIB: u64 = 1 << 30;
static PRESSURED: AtomicBool = AtomicBool::new(false);
static HEADROOM: AtomicU64 = AtomicU64::new(u64::MAX);

fn memory_status() -> Option<MEMORYSTATUSEX> {
    // SAFETY: the API initializes the fields of a correctly sized structure.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status)
}

// The texture sweep may run for seconds inside a single submitted frame.
static NEXT_COMMIT_SAMPLE: AtomicU64 = AtomicU64::new(0);
static AVAILABLE_COMMIT: AtomicU64 = AtomicU64::new(u64::MAX);
static RETRY_UPLOAD_AT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn allocation_error(error: &windows::core::Error) {
    if error.code() == windows::Win32::Foundation::E_OUTOFMEMORY {
        RETRY_UPLOAD_AT.fetch_max(crate::host::coarse_ms().saturating_add(500), Ordering::Relaxed);
    }
}

thread_local! {
    static STAGING_DEFERRED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) fn note_staging_deferred() {
    STAGING_DEFERRED.set(true);
}

pub(crate) fn take_staging_deferred() -> bool {
    STAGING_DEFERRED.replace(false)
}

pub(crate) fn upload_refused() -> bool {
    crate::host::coarse_ms() < RETRY_UPLOAD_AT.load(Ordering::Relaxed)
}

fn sample_commit(now: u64) -> u64 {
    let next = NEXT_COMMIT_SAMPLE.load(Ordering::Relaxed);
    if now >= next
        && NEXT_COMMIT_SAMPLE
            .compare_exchange(next, now.saturating_add(32), Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        && let Some(status) = memory_status()
    {
        AVAILABLE_COMMIT.store(status.ullAvailPageFile, Ordering::Relaxed);
    }
    AVAILABLE_COMMIT.load(Ordering::Relaxed)
}

fn has_upload_reserve(commit: u64, bake: bool, limited: bool) -> bool {
    // Keep commit available for the title's own allocations and submissions
    // in flight. Small hosts need a larger reserve during world-load bursts.
    let reserve = if bake {
        512 * MIB
    } else if limited {
        2 * GIB
    } else {
        512 * MIB
    };
    commit >= reserve
}

fn has_growth_reserve(commit: u64, bake: bool, limited: bool) -> bool {
    // Growing a fresh 64 MiB upload block needs more headroom than reusing
    // slices already committed in the staging pool.
    let reserve = if bake {
        512 * MIB
    } else if limited {
        3 * GIB
    } else {
        1024 * MIB
    };
    commit >= reserve
}

/// Leave commit for game allocations and submissions already in flight while
/// still letting bindless textures and one-shot material bakes upload.
pub(crate) fn admit_texture_pass(bake: bool) -> bool {
    let now = crate::host::coarse_ms();
    if now < RETRY_UPLOAD_AT.load(Ordering::Relaxed) {
        return false;
    }
    if !on() {
        return true;
    }
    has_upload_reserve(sample_commit(now), bake, limited_host_ram())
}

/// Whether the staging allocator may commit a brand-new OS upload buffer
/// (reusing existing free ranges in already-committed pool blocks stays open
/// whenever `admit_texture_pass` is true).
pub(crate) fn allow_staging_growth(bake: bool) -> bool {
    if !on() {
        return true;
    }
    let now = crate::host::coarse_ms();
    if now < RETRY_UPLOAD_AT.load(Ordering::Relaxed) {
        return false;
    }
    has_growth_reserve(sample_commit(now), bake, limited_host_ram())
}

pub(crate) fn limited_host_ram() -> bool {
    static LIMITED: OnceLock<bool> = OnceLock::new();
    *LIMITED.get_or_init(|| {
        on() && (std::env::var_os("VICTORY_RESIDENCY_LIMITED").is_some_and(|v| v == "1")
            || memory_status().is_some_and(|s| s.ullTotalPhys <= 32 * GIB))
    })
}

fn next_pressure(was: bool, physical: u64, commit: u64, limited: bool) -> bool {
    // On <=32 GiB systems the original 3/4 GiB entry thresholds react too
    // late for a title that can allocate several GiB during world loading.
    let (physical_enter, physical_exit, commit_enter, commit_exit) = if limited {
        (4 * GIB, 6 * GIB, 6 * GIB, 8 * GIB)
    } else {
        (3 * GIB, 5 * GIB, 4 * GIB, 6 * GIB)
    };
    if was {
        physical < physical_exit || commit < commit_exit
    } else {
        physical <= physical_enter || commit <= commit_enter
    }
}

/// Called by the once-per-second submission sweep. A failed sample keeps the last good state.
pub(crate) fn refresh() {
    if !on() {
        return;
    }
    let Some(status) = memory_status() else { return };
    let (physical, commit) = (status.ullAvailPhys, status.ullAvailPageFile);
    HEADROOM.store(physical.min(commit), Ordering::Relaxed);
    let was = pressured();
    let pressure = next_pressure(was, physical, commit, limited_host_ram());
    if pressure != was {
        PRESSURED.store(pressure, Ordering::Relaxed);
        if pressure {
            tracing::warn!(
                pid = std::process::id(),
                frame = crate::frame::current(),
                physical_free_mib = physical >> 20,
                available_commit_mib = commit >> 20,
                buffer_mirror_span_mib = crate::shadow::live_span_bytes() >> 20,
                texture_staging_mib = crate::texture::live_staging_bytes() >> 20,
                spare_scratch_mib = crate::host::ALIVE[4].load(Ordering::Relaxed) >> 20,
                game_filled_gpu_texture_mib = crate::resource::KINDS[1].load(Ordering::Relaxed) >> 20,
                "host memory pressure: limiting texture prefetch and idle upload storage"
            );
        } else {
            tracing::info!(physical_free_mib = physical >> 20, available_commit_mib = commit >> 20, "host memory pressure cleared");
        }
    }
}

pub(crate) fn headroom() -> Option<u64> {
    let bytes = HEADROOM.load(Ordering::Relaxed);
    (bytes != u64::MAX).then_some(bytes)
}

pub(crate) fn pressured() -> bool {
    PRESSURED.load(Ordering::Relaxed)
}

/// True when OS commit headroom is critically low (<1.5 GiB normally,
/// <2.5 GiB on limited hosts) or an allocation just failed with
/// `E_OUTOFMEMORY`, requiring emergency throttling.
pub(crate) fn critical_commit() -> bool {
    if !on() {
        return false;
    }
    let now = crate::host::coarse_ms();
    let reserve = if limited_host_ram() { 2560 * MIB } else { 1536 * MIB };
    now < RETRY_UPLOAD_AT.load(Ordering::Relaxed) || sample_commit(now) < reserve
}

/// A soft per-frame admission limit. A single texture can cross it. The
/// queue retains unserved slots so they can be retried on later frames.
/// Limited hosts use a smaller ceiling because 64 MiB per frame can still
/// permit nearly 2 GiB per second of speculative uploads at 30 FPS.
pub(crate) fn prefetch_limit(bytes: u64, pressure: bool, critical: bool, limited: bool, staging: u64) -> u64 {
    if critical {
        bytes.min(if limited { 2 << 20 } else { 16 << 20 })
    } else if pressure {
        bytes.min(if limited { 8 << 20 } else { 64 << 20 })
    } else if limited && staging >= GIB {
        bytes.min(16 << 20)
    } else {
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bake_and_lookahead_leave_room_for_live_game_allocations() {
        for (commit, bake, limited, bake_allowed, lookahead, growth) in [
            (256 * MIB, true, false, false, false, false),
            (512 * MIB, true, false, true, true, true),
            (1024 * MIB, false, false, true, true, true),
            (1536 * MIB, false, true, true, false, false),
            (2 * GIB, false, true, true, true, false),
            (3 * GIB, false, true, true, true, true),
            (512 * MIB, true, true, true, false, true),
        ] {
            assert_eq!(has_upload_reserve(commit, true, limited), bake_allowed);
            assert_eq!(has_upload_reserve(commit, false, limited), lookahead);
            assert_eq!(has_growth_reserve(commit, bake, limited), growth);
        }
    }

    #[test]
    fn either_constraint_enters_pressure_and_both_must_recover() {
        assert!(next_pressure(false, 12 * GIB, 4 * GIB, false));
        assert!(next_pressure(false, 3 * GIB, 16 * GIB, false));
        assert!(next_pressure(true, 4 * GIB, 7 * GIB, false));
        assert!(next_pressure(true, 6 * GIB, 5 * GIB, false));
        assert!(!next_pressure(true, 5 * GIB, 6 * GIB, false));
        assert!(!next_pressure(false, 4 * GIB, 5 * GIB, false));

        // Limited hosts enter pressure sooner and recover only when both
        // physical and commit headroom have comfortable margins.
        assert!(next_pressure(false, 4 * GIB, 12 * GIB, true));
        assert!(next_pressure(false, 12 * GIB, 6 * GIB, true));
        assert!(next_pressure(true, 5 * GIB, 12 * GIB, true));
        assert!(next_pressure(true, 12 * GIB, 7 * GIB, true));
        assert!(!next_pressure(true, 6 * GIB, 8 * GIB, true));
    }

    #[test]
    fn prefetch_respects_existing_budgets_and_resumes_after_recovery() {
        assert_eq!(prefetch_limit(512 << 20, false, false, true, GIB), 16 << 20);
        assert_eq!(prefetch_limit(512 << 20, false, false, true, GIB - 1), 512 << 20);
        assert_eq!(prefetch_limit(512 << 20, false, false, false, 2 * GIB), 512 << 20);
        assert_eq!(prefetch_limit(0, true, true, false, 0), 0);
        assert_eq!(prefetch_limit(8 << 20, true, true, false, 0), 8 << 20);
        assert_eq!(prefetch_limit(512 << 20, true, false, false, 0), 64 << 20);
        assert_eq!(prefetch_limit(512 << 20, true, true, false, 0), 16 << 20);
        assert_eq!(prefetch_limit(512 << 20, true, false, true, 0), 8 << 20);
        assert_eq!(prefetch_limit(512 << 20, true, true, true, 0), 2 << 20);
        assert_eq!(prefetch_limit(192 << 20, false, false, false, 0), 192 << 20);
    }
}
