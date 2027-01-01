"""waits.py: what `waitid` with WEXITED and WNOWAIT gives while a Ctrl-Z holds the child and its parent."""
import os
import signal
import time

read, write = os.pipe()
group = os.fork()
if group == 0:
    os.setpgid(0, 0)
    sleeper = os.fork()
    if sleeper == 0:
        time.sleep(30)
        os._exit(0)
    began = time.monotonic()
    try:
        gave = repr(os.waitid(os.P_PID, sleeper, os.WEXITED | os.WNOWAIT))
    except OSError as error:
        gave = repr(error)
    alive = os.waitpid(sleeper, os.WNOHANG) == (0, 0)
    os.write(write, f"{gave} after {time.monotonic() - began:.1f} s, and the child lives: {alive}".encode())
    os._exit(0)
os.close(write)
time.sleep(0.5)
os.killpg(group, signal.SIGTSTP)
time.sleep(1)
os.killpg(group, signal.SIGCONT)
time.sleep(1)
os.set_blocking(read, False)
try:
    print("   waitid gave", os.read(read, 999).decode())
except BlockingIOError:
    print("   waitid still waits, as it should")
os.killpg(group, signal.SIGKILL)
