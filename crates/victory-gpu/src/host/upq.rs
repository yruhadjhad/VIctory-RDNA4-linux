//! What changed on the CPU's side of copies in the card's memory goes up on
//! a copy queue of its own (`VICTORY_UP_QUEUE=1`; off by default; A/B-able
//! with `VICTORY_AB=<s>,VICTORY_UP_QUEUE`).
//!
//! Without it the drawing queue copies the changed ranges from the PC's
//! memory to the card's side before a submission's lists: in a replay of
//! capture replay5, 269 copies and 76.6 MB, about 5 ms in which the drawing
//! queue does nothing else (PCIe-bound). With it the copy queue brings the
//! same bytes into a buffer of ours in the card's memory as soon as the
//! submission is prepared, while the drawing queue still runs earlier
//! submissions; the drawing queue waits for that copy (a fence) and then
//! copies from our buffer to the card's side, in the card's memory (about
//! 0.2 ms for those 76 MB), at the same place in its order as before. So
//! every list of the submission and of later ones finds the new bytes, and
//! no earlier one does: the card's side is still written only by the
//! drawing queue.
//!
//! With the sends of `send` (`VICTORY_SEND_OWN`, on by default) the bytes are
//! in the submission's own memory in the PC's: that comes up whole, in one
//! copy, and the sends (copies and pairs of offset and word) read it from our
//! buffer instead.
//!
//! The copy queue reads the CPU's side when the drawing queue would have,
//! or earlier, and never before the bytes were put there (it is sent after
//! that). Our buffer and lists belong to the submission's plan
//! (`CardPlan::up`) and come back with it when its submission has run
//! (`Host::card_done`), so they are not written again while in use.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

/// Whether it is on now (`VICTORY_UP_QUEUE=1`, or its phase of `VICTORY_AB`).
pub(super) fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_UP_QUEUE") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_UP_QUEUE").is_some_and(|v| v == "1"))
}

/// The most bytes one submission sends this way; more go as before.
const MOST: u64 = 512 << 20;

/// Our buffers are made in sizes of powers of two from this on.
const LEAST: u64 = 4 << 20;

/// One submission's: a copy list and our buffer in the card's memory.
pub(super) struct Slot {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    bounce: Option<(ID3D12Resource, u64)>,
}

// SAFETY: free-threaded D3D12 objects, used by one submission at a time.
unsafe impl Send for Slot {}

impl Slot {
    /// Our buffer, which holds what went up.
    pub(super) fn bounce(&self) -> Option<&ID3D12Resource> {
        self.bounce.as_ref().map(|b| &b.0)
    }
}

struct Queue {
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    sent: u64,
    free: Vec<Slot>,
}

// SAFETY: the queue and fence are free-threaded COM interfaces. Queue is
// moved only as the value protected by QUEUE's mutex; send holds that mutex
// while issuing work and the slot is returned only after its draw plan retires.
unsafe impl Send for Queue {}

/// `None` inside: none could be made (then nothing goes this way).
static QUEUE: Mutex<Option<Option<Queue>>> = Mutex::new(None);

/// Since the last frame-rate line: submissions, bytes, copies sent this
/// way; submissions that went as before because they were too big or
/// something could not be made.
pub(super) static STATS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// Keep one small reusable slot; a large one-off upload buffer must not become
/// an unbounded permanent host/GTT cache.
const FREE_SLOTS: usize = 1;
const KEEP_BOUNCE_BYTES: u64 = 64 << 20;

fn keep_spare(free_slots: usize, bounce_bytes: Option<u64>) -> bool {
    free_slots < FREE_SLOTS && bounce_bytes.is_none_or(|bytes| bytes <= KEEP_BOUNCE_BYTES)
}

#[cfg(test)]
mod spare_tests {
    use super::keep_spare;

    #[test]
    fn spare_pool_keeps_one_slot_and_bounds_its_bounce_buffer() {
        assert!(keep_spare(0, None));
        assert!(keep_spare(0, Some(64 << 20)));
        assert!(!keep_spare(0, Some((64 << 20) + 1)));
        assert!(!keep_spare(1, Some(4 << 20)));
    }
}

fn return_slot(q: &mut Queue, slot: Slot) {
    let bounce_bytes = slot.bounce.as_ref().map(|b| b.1);
    if keep_spare(q.free.len(), bounce_bytes) {
        q.free.push(slot);
    } else {
        STATS[4].fetch_add(1, Relaxed);
        STATS[5].fetch_add(bounce_bytes.unwrap_or(0), Relaxed);
    }
}

fn make_queue(device: &ID3D12Device) -> Option<Queue> {
    // SAFETY: device is the live host D3D12 device; the API initializes each
    // returned COM interface before it is stored in Queue.
    let made = unsafe {
        (|| -> windows::core::Result<Queue> {
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_COPY,
                Priority: D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0,
                ..Default::default()
            })?;
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            Ok(Queue { queue, fence, sent: 0, free: Vec::new() })
        })()
    };
    match made {
        Ok(q) => {
            super::name(&q.queue, || "copies in the card's memory: up queue".into());
            Some(q)
        }
        Err(e) => {
            tracing::warn!(error = %e, "no copy queue for what goes up to copies in the card's memory: it goes on the drawing queue");
            None
        }
    }
}

fn make_slot(device: &ID3D12Device) -> Option<Slot> {
    // SAFETY: device is the live host D3D12 device; the allocator and list are
    // created as a matched pair and the list is closed before it is returned.
    unsafe {
        (|| -> windows::core::Result<Slot> {
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, &allocator, None)?;
            list.Close()?;
            Ok(Slot { allocator, list, bounce: None })
        })()
        .ok()
    }
}

/// One range: the card side, its offset, the CPU side, the bytes.
pub(super) type Range<'a> = (&'a ID3D12Resource, u64, &'a ID3D12Resource, u64);

/// Sends `ranges` (card side, offset, CPU side, bytes; the same offset on
/// both sides) up on the copy queue into our buffer and makes the drawing
/// queue wait for that; then `record` gets, for each range, our buffer and
/// the range's offset in it, to copy from there on the drawing queue.
/// `None`: nothing was sent (too many bytes, or nothing could be made); the
/// caller copies as before.
///
/// # Safety
/// Live buffers, the ranges lie in them; the CPU's sides hold the bytes to
/// send; `drawing` is the queue the lists that read the card sides go to.
pub(super) unsafe fn send(
    host: &super::Host,
    drawing: &ID3D12CommandQueue,
    ranges: &[Range<'_>],
    mut record: impl FnMut(usize, &ID3D12Resource, u64),
) -> Option<Slot> {
    let total: u64 = ranges.iter().map(|r| r.3.next_multiple_of(256)).sum();
    if total == 0 || total > MOST {
        STATS[3].fetch_add(1, Relaxed);
        return None;
    }
    let mut guard = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(q) = guard.get_or_insert_with(|| make_queue(&host.device)).as_mut() else {
        STATS[3].fetch_add(1, Relaxed);
        return None;
    };
    let Some(mut slot) = q.free.pop().or_else(|| make_slot(&host.device)) else {
        STATS[3].fetch_add(1, Relaxed);
        return None;
    };
    if slot.bounce.as_ref().is_none_or(|b| b.1 < total) {
        let size = total.next_power_of_two().max(LEAST);
        slot.bounce = None;
        let Some(made) = host.uav_buffer(size) else {
            return_slot(q, slot);
            STATS[3].fetch_add(1, Relaxed);
            return None;
        };
        super::name(&made, || format!("copies in the card's memory: what goes up, {} MB", size >> 20));
        slot.bounce = Some((made, size));
    }
    let (bounce, _) = slot.bounce.clone()?;
    // SAFETY: the slot's previous drawing submission has completed (the
    // slot returned to q.free with that plan), and the caller's buffers live.
    let command_list = unsafe {
        (|| -> windows::core::Result<windows::Win32::Graphics::Direct3D12::ID3D12CommandList> {
            slot.allocator.Reset()?;
            slot.list.Reset(&slot.allocator, None)?;
            let mut at = 0u64;
            for &(_, offset, cpu, bytes) in ranges {
                slot.list.CopyBufferRegion(&bounce, at, cpu, offset, bytes);
                at += bytes.next_multiple_of(256);
            }
            slot.list.Close()?;
            windows::core::Interface::cast(&slot.list)
        })()
    };
    let command_list = match command_list {
        Ok(list) => list,
        Err(e) => {
            // No command list was submitted, so returning this slot is safe.
            tracing::warn!(error = %e, "what goes up to copies in the card's memory could not be recorded: as before");
            return_slot(q, slot);
            STATS[3].fetch_add(1, Relaxed);
            return None;
        }
    };
    // SAFETY: the command list is closed, belongs to this slot, and is
    // submitted to the copy queue that owns the fence below.
    unsafe { q.queue.ExecuteCommandLists(&[Some(command_list)]) };
    let Some(next_fence) = q.sent.checked_add(1) else {
        super::fail(format_args!("copy-queue fence counter overflow"));
    };
    q.sent = next_fence;
    // SAFETY: q.queue and q.fence are the queue/fence pair created together.
    if let Err(e) = unsafe { q.queue.Signal(&q.fence, q.sent) } {
        // The list was already submitted. Without a successful signal there
        // is no completion proof, so the slot must never return to q.free.
        super::fail(format_args!("copy-queue submission {} could not be fenced ({e})", q.sent));
    }
    // SAFETY: drawing and the copy queue/fence are live host-owned queues.
    if let Err(e) = unsafe { drawing.Wait(&q.fence, q.sent) } {
        // The drawing queue cannot be made to wait: wait on the CPU before
        // recording any draw-side read of the bounce buffer.
        tracing::warn!(error = %e, "the drawing queue could not wait for the up queue: waited on the CPU");
        // SAFETY: a null event makes SetEventOnCompletion block until q.sent.
        if let Err(wait_error) = unsafe {
            q.fence.SetEventOnCompletion(
                q.sent,
                windows::Win32::Foundation::HANDLE::default(),
            )
        } {
            super::fail(format_args!("CPU fallback could not wait for copy-queue fence {} ({wait_error})", q.sent));
        }
        // SAFETY: a plain query of the queue's own fence.
        let completed = unsafe { q.fence.GetCompletedValue() };
        if !super::fence_completed(q.sent, completed) {
            super::fail(format_args!(
                "copy-queue CPU fallback returned before fence {} completed (completed {completed})",
                q.sent
            ));
        }
    }
    let mut at = 0u64;
    for (i, r) in ranges.iter().enumerate() {
        record(i, &bounce, at);
        at += r.3.next_multiple_of(256);
    }
    STATS[0].fetch_add(1, Relaxed);
    STATS[1].fetch_add(ranges.iter().map(|r| r.3).sum::<u64>(), Relaxed);
    STATS[2].fetch_add(ranges.len() as u64, Relaxed);
    Some(slot)
}

/// A plan's slot, back once its submission has run.
pub(super) fn give_back(slot: Slot) {
    let mut guard = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(Some(q)) = guard.as_mut() {
        return_slot(q, slot);
    }
}

/// For the frame-rate line.
pub(super) fn line(frames: f64) {
    let [subs, bytes, copies, before, dropped, dropped_bytes] =
        [0, 1, 2, 3, 4, 5].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames);
    if subs + before + dropped > 0.0 {
        tracing::info!(
            "copies in the card's memory brought up on a copy queue per frame (VICTORY_UP_QUEUE): {subs:.1} submissions, \
             {copies:.0} ranges, {:.1} MB; {before:.1} submissions sent up on the drawing queue (too big, or nothing to send with); \
             {dropped:.1} free slots dropped, {:.1} MB of bounce buffers released",
            bytes / 1048576.0,
            dropped_bytes / 1048576.0
        );
    }
}
