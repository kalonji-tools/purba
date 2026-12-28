import os, sys
def fds():
    out = {}
    for f in os.listdir("/proc/self/fd"):
        try: out[f] = os.readlink("/proc/self/fd/" + f)
        except OSError: pass
    return out
a = fds()
import _ctypes; b = fds()
import ctypes; c = fds()
print(sys.version.split()[0], sys.executable, "| _ctypes:", [x for k, x in b.items() if k not in a], "| ctypes:", [x for k, x in c.items() if k not in b])
