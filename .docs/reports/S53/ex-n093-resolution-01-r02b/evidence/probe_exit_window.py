#!/usr/bin/env python3
"""Real-kernel probe: open/read errno on /proc/<pid>/stat DURING task exit.

The production loop does not wait for the task to be fully released before it
re-opens /proc/<descendant_pid>/stat: it signals the group and then polls
immediately. My first probe reaped the task before re-opening, so it only ever
saw the fully-released state (ENOENT). This probe instead races an open() loop
against the SIGKILL, which is the window the production poll actually hits.

Reported per round:
  terminal_open_errno  - the first non-transient open errno, or 0 if the loop
                         only ever saw success/ENOENT
  hist                 - histogram of every errno seen at open()
  read_after_open_errno- errno of a read on a handle opened successfully
"""
import collections
import errno
import os
import signal
import subprocess
import sys
import threading


NAMES = {0: "OK", errno.ENOENT: "ENOENT(2)", errno.ESRCH: "ESRCH(3)"}


def round_once():
    child = subprocess.Popen(["/bin/sleep", "30"])
    pid = child.pid
    path = "/proc/%d/stat" % pid
    # Warm the dentry/inode exactly as the production pre-signal observation does.
    with open(path, "rb") as handle:
        handle.read()

    hist = collections.Counter()
    terminal = {"errno": None}
    stop = threading.Event()

    def opener():
        while not stop.is_set():
            try:
                with open(path, "rb") as handle:
                    handle.read()
                hist[0] += 1
            except OSError as error:
                hist[error.errno] += 1
                if terminal["errno"] is None:
                    terminal["errno"] = error.errno

    worker = threading.Thread(target=opener)
    worker.start()
    os.kill(pid, signal.SIGKILL)
    # Give the opener a bounded window to observe the dying task, then reap.
    deadline = 200
    while deadline > 0 and not hist.get(errno.ENOENT):
        threading.Event().wait(0.0005)
        deadline -= 1
    child.wait()
    stop.set()
    worker.join()
    return terminal["errno"], hist


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    total = collections.Counter()
    terminals = collections.Counter()
    for _ in range(rounds):
        terminal, hist = round_once()
        terminals[terminal] += 1
        total.update(hist)
    print("KERNEL:", open("/proc/version").read().split()[2])
    print("ROUNDS:", rounds)
    print(
        "OPEN_ERRNO_HISTOGRAM:",
        sorted((NAMES.get(code, "errno(%d)" % code), n) for code, n in total.items()),
    )
    print(
        "FIRST_NONOK_OPEN_ERRNO:",
        sorted(
            (NAMES.get(code, "errno(%d)" % code) if code is not None else "none", n)
            for code, n in terminals.items()
        ),
    )


if __name__ == "__main__":
    main()
