"""How long the short waits take that purba and its tests count."""

import ctypes, platform, sys, time

libc = ctypes.CDLL(None, use_errno=True)


class Spec(ctypes.Structure):
    _fields_ = [("sec", ctypes.c_long), ("nsec", ctypes.c_long)]


def nanosleep(ms):
    libc.nanosleep(ctypes.byref(Spec(0, ms * 1_000_000)), None)


def poll(ms):
    libc.poll(None, 0, ms)


print(platform.platform(), sys.version.split()[0])
for name, wait, ms, count in [
    ("nanosleep", nanosleep, 10, 100),
    ("nanosleep", nanosleep, 100, 20),
    ("poll", poll, 10, 100),
    ("poll", poll, 100, 20),
    ("time.sleep", lambda ms: time.sleep(ms / 1000), 10, 100),
    ("time.sleep", lambda ms: time.sleep(ms / 1000), 100, 20),
]:
    for _ in range(3):
        start = time.monotonic()
        for _ in range(count):
            wait(ms)
        took = (time.monotonic() - start) * 1000
        print(f"{name}({ms} ms) x {count}: {took / count:.1f} ms each")
