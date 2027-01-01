"""ctrlc.py <command>...: types one Ctrl-C at a prompt of pdb, and says when each text shows."""
import os
import pty
import select
import sys
import time

command = sys.argv[1:]
child, terminal = pty.fork()
if child == 0:
    os.environ["TERM"] = "dumb"
    os.execvp(command[0], command)
began, typed, shown = time.monotonic(), 0.0, b""
while time.monotonic() - began < 6:
    if not typed and b"(Pdb) " in shown:
        time.sleep(0.5)
        typed = time.monotonic()
        os.write(terminal, b"\x03")
        print(f"   {typed - began:5.2f} s one Ctrl-C")
    if not select.select([terminal], [], [], 0.1)[0]:
        continue
    try:
        read = os.read(terminal, 65536)
    except OSError:
        break
    if not read:
        break
    shown += read
    print(f"   {time.monotonic() - began:5.2f} s {read!r}"[:230], flush=True)
time.sleep(0.5)
pid, status = os.waitpid(child, os.WNOHANG)
print("   it still runs" if pid == 0 else f"   exit {os.waitstatus_to_exitcode(status)}")
if pid == 0:
    os.kill(child, 9)
    os.waitpid(child, 0)
