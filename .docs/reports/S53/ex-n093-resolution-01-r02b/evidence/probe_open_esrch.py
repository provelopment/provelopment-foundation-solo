#!/usr/bin/env python3
"""Real-kernel probe: what errno does /proc/<pid>/stat report after the task is gone?

Two orderings are compared, because they are not the same kernel path:

  WARM  - the stat path is opened successfully while the task is live (dentry and
          proc inode cached), the task is then SIGKILLed and reaped, and only then
          is the path opened again. This is exactly the production ordering of
          probe_group_after_readiness: a pre-signal observation of the descendant
          caches the dentry, then the post-SIGKILL loop re-opens the same path.
  COLD  - the task is killed and reaped before the path is ever opened, so the
          lookup cannot reuse a cached dentry.

Read-side errno is captured as well, by holding a handle opened while live and
reading it only after the reap.

No kernel state is mutated beyond spawning and reaping our own children.
"""
import errno
import os
import signal
import subprocess
import sys
import time


def kernel():
    return open("/proc/version").read().strip()


def warm_case(prior_opens=1):
    """Open while live, kill+reap, then re-open: report per-attempt open errno."""
    child = subprocess.Popen(["/bin/sleep", "30"])
    pid = child.pid
    path = "/proc/%d/stat" % pid
    handles = []
    for _ in range(prior_opens):
        with open(path, "rb") as handle:
            handle.read()
    held = open(path, "rb")
    handles.append(held)
    os.kill(pid, signal.SIGKILL)
    child.wait()
    open_errnos = []
    for _ in range(8):
        try:
            with open(path, "rb") as handle:
                handle.read()
            open_errnos.append(0)
        except OSError as error:
            open_errnos.append(error.errno)
    read_errno = None
    try:
        handles[0].read()
        read_errno = 0
    except OSError as error:
        read_errno = error.errno
    handles[0].close()
    return open_errnos, read_errno


def cold_case():
    child = subprocess.Popen(["/bin/sleep", "30"])
    pid = child.pid
    os.kill(pid, signal.SIGKILL)
    child.wait()
    path = "/proc/%d/stat" % pid
    open_errnos = []
    for _ in range(8):
        try:
            with open(path, "rb") as handle:
                handle.read()
            open_errnos.append(0)
        except OSError as error:
            open_errnos.append(error.errno)
    return open_errnos


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 25
    names = {0: "OK", errno.ENOENT: "ENOENT(2)", errno.ESRCH: "ESRCH(3)"}
    print("KERNEL:", kernel())
    print("PYTHON:", sys.version.split()[0])
    warm_seen = {}
    cold_seen = {}
    warm_read = {}
    for _ in range(rounds):
        open_errnos, read_errno = warm_case()
        for code in open_errnos:
            warm_seen[code] = warm_seen.get(code, 0) + 1
        warm_read[read_errno] = warm_read.get(read_errno, 0) + 1
        for code in cold_case():
            cold_seen[code] = cold_seen.get(code, 0) + 1
    def render(table):
        return sorted(
            (names.get(code, "errno(%d)" % code), count)
            for code, count in table.items()
        )
    print("WARM_OPEN_ERRNOS:", render(warm_seen))
    print("WARM_READ_ERRNOS:", render(warm_read))
    print("COLD_OPEN_ERRNOS:", render(cold_seen))


if __name__ == "__main__":
    main()
