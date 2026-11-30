#!/usr/bin/env bash
# Summarize Linux syscalls made by the full Proton/Wine process tree.
#
# Usage:
#   bash scripts/linux/profile-wine-syscalls.sh
#   STRACE_SYSCALLS=futex,ioctl,mmap,mprotect,munmap bash scripts/linux/profile-wine-syscalls.sh
#
# This is a diagnostic run: ptrace adds overhead and changes timings. Do not
# use its FPS as a performance benchmark. Use the report to identify syscall
# volume and wall time, then benchmark an untraced run.

set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
command -v strace >/dev/null 2>&1 || {
    echo "strace is required (install the Fedora strace package)." >&2
    exit 1
}
[ -f "$here/run.sh" ] || {
    echo "Missing launcher: $here/run.sh" >&2
    exit 1
}

log_dir="${VICTORY_SYSCALL_LOG_DIR:-$HOME/Games/victory/logs}"
mkdir -p "$log_dir"
stamp="$(date +%Y%m%d-%H%M%S)"
log="${log_dir%/}/wine-syscalls-$stamp.log"

# Include synchronization, virtual-memory, file/streaming, process and GPU
# ioctl paths. The filter can be narrowed with STRACE_SYSCALLS.
syscalls="${STRACE_SYSCALLS:-futex,ioctl,mmap,mprotect,munmap,madvise,read,pread64,preadv2,write,pwrite64,poll,ppoll,epoll_wait,epoll_pwait,eventfd2,memfd_create,openat,close,dup,dup3,clone,clone3,sched_yield,nanosleep,clock_nanosleep}"

export GAMESCOPE="${GAMESCOPE:-0}"
export WINEDEBUG="${WINEDEBUG:--all}"

echo "[syscall-profile] output: $log"
echo "[syscall-profile] syscalls: $syscalls"
echo "[syscall-profile] Gamescope: $GAMESCOPE"
echo "[syscall-profile] NOTE: ptrace overhead invalidates FPS comparisons."
cd "$repo"
exec strace -f -c -w -e "trace=$syscalls" -o "$log" "$here/run.sh" "$@"
