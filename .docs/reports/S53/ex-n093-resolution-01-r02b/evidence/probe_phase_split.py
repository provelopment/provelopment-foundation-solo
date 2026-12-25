#!/usr/bin/env python3
"""Disambiguate the phase of /proc/<pid>/stat teardown errnos.

The earlier probe wrapped `open()` and `read()` in a single try, so an `ESRCH`
raised by `read()` was indistinguishable from one raised by `open()`. This probe
separates the two phases and reports each independently, which decides whether the
kernel ever reports absence at OPEN (a gap in the read-side-only correction) or
only at READ (already corrected).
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
    with open(path, "rb") as handle:
        handle.read()

    open_hist = collections.Counter()
    read_hist = collections.Counter()
    first_open = {"errno": None}
    stop = threading.Event()

    def opener():
        while not stop.is_set():
            handle = None
            try:
                handle = open(path, "rb")
                open_hist[0] += 1
            except OSError as error:
                open_hist[error.errno] += 1
                if first_open["errno"] is None:
                    first_open["errno"] = ("open", error.errno)
                if handle is None:
                    continue
            try:
                handle.read()
                read_hist[0] += 1
            except OSError as error:
                read_hist[error.errno] += 1
                if first_open["errno"] is None:
                    first_open["errno"] = ("read", error.errno)
            finally:
                handle.close()

    worker = threading.Thread(target=opener)
    worker.start()
    os.kill(pid, signal.SIGKILL)
    seen_esrch = 0
    for _ in range(2000):
        if open_hist.get(errno.ENOENT) or read_hist.get(errno.ENOENT):
            break
        threading.Event().wait(0.0002)
        seen_esrch += 1
    child.wait()
    stop.set()
    worker.join()
    return open_hist, read_hist


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    open_total = collections.Counter()
    read_total = collections.Counter()
    for _ in range(rounds):
        oh, rh = round_once()
        open_total.update(oh)
        read_total.update(rh)
    print("KERNEL:", open("/proc/version").read().split()[2])
    print("ROUNDS:", rounds)
    print(
        "OPEN_ONLY:",
        sorted((NAMES.get(k, "errno(%d)" % k), v) for k, v in open_total.items()),
    )
    print(
        "READ_ONLY:",
        sorted((NAMES.get(k, "errno(%d)" % k), v) for k, v in read_total.items()),
    )


if __name__ == "__main__":
    main()
