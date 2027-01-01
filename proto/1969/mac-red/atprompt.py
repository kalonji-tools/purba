"""atprompt.py <purba>: types `strike()` at the prompt of pdb, and says when each text shows.

The second SIGTERM comes 6 seconds after the first. It runs in a copy of tests/debugger.
"""
import os
import pty
import select
import sys
import time

from look import look

purba = sys.argv[1]
module = open("test_struck_at_the_prompt.py").read()
assert module.count("sleep 1; kill -TERM $0; sleep 1") == 1
module = module.replace("sleep 1; kill -TERM $0; sleep 1", "sleep 1; kill -TERM $0; sleep 6")
open("test_struck_at_the_prompt.py", "w").write(module)
child, terminal = pty.fork()
if child == 0:
    os.environ["TERM"] = "dumb"
    os.execvp(purba, [purba, "test_struck_at_the_prompt.py"])
began, typed, looked, shown, struck = time.monotonic(), False, False, b"", 0.0
while time.monotonic() - began < 20:
    if struck and not looked and time.monotonic() - struck > 2:
        looked = True
        look(child, "2 s after the first SIGTERM", True)
    if not select.select([terminal], [], [], 0.1)[0]:
        continue
    try:
        read = os.read(terminal, 65536)
    except OSError:
        break
    if not read:
        break
    shown += read
    print(f"   {time.monotonic() - began:5.2f} s {read!r}", flush=True)
    if not typed and b"(Pdb) " in shown:
        typed = True
        os.write(terminal, b"strike()\n")
    if not struck and b"interrupt: SIGTERM" in shown:
        struck = time.monotonic()
print("   exit", os.waitstatus_to_exitcode(os.waitpid(child, 0)[1]))
