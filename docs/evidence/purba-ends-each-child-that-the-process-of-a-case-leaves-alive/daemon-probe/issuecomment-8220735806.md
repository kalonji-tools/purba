## Probe 10: a mark says which case a daemon comes from

Where one process adopts the daemons of each case, the check of a case needs to know which ones are its own. Cases can run [side by side](https://github.com/kalonji-tools/purba/blob/b8b7ecc9/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md) in a later build. This script holds no purba, since no build runs two cases at once yet. It gives each case a limit of file locks that is the pid of the case. Each daemon forks twice, leaves the session, and closes each descriptor. The second one also starts a program with an empty environment.

On Linux 7.3.9, CPython 3.12.14 and 3.14.4 print the same:

```text
$ python mark.py
the limit before: -1
case 1 has 1 daemon
case 2 has 1 daemon
a wait of each case raised ChildProcessError: True
```

```python
"""One process adopts for two cases that run side by side. A limit that each process
inherits says whose daemon is whose. No purba is in it."""

import ctypes
import os
import resource
import signal
import time

LOCKS = 10  # RLIMIT_LOCKS


def mark(pid):
    with open(f"/proc/{pid}/limits") as limits:
        return next(line.split()[3] for line in limits if line.startswith("Max file locks"))


def daemon(program):
    """Forks twice, leaves the session, closes each descriptor, and may start a program."""
    if os.fork() == 0:
        os.setsid()
        if os.fork() == 0:
            os.closerange(0, 256)
            if program:
                os.execve(program[0], program, {})
            time.sleep(5)
        os._exit(0)
    os.wait()


def case(program):
    pid = os.fork()
    if pid == 0:
        resource.setrlimit(LOCKS, (os.getpid(), resource.getrlimit(LOCKS)[1]))
        daemon(program)
        time.sleep(0.5)
        try:
            os.wait()
        except ChildProcessError:
            os._exit(7)
        os._exit(0)
    return pid


assert ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) == 0  # PR_SET_CHILD_SUBREAPER
print("the limit before:", resource.getrlimit(LOCKS)[0])
cases = [case(None), case(["/bin/sh", "-c", "sleep 5; :"])]
time.sleep(0.3)
with open(f"/proc/self/task/{os.getpid()}/children") as children:
    adopted = [int(pid) for pid in children.read().split() if int(pid) not in cases]
for number, pid in enumerate(cases, 1):
    print(f"case {number} has", sum(mark(one) == str(pid) for one in adopted), "daemon")
for pid in adopted:
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
codes = [os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]) for pid in cases]
print("a wait of each case raised ChildProcessError:", codes == [7, 7])
```

Assisted-by: Claude:claude-opus-5-6
