"""prompt.py <how> <command>...: types `strike()` at a prompt of pdb, and says when each text shows.

Each kill writes its time in `../kills`. <how> is the number of SIGTERMs, 6 seconds apart.
"""
import os
import pty
import select
import sys
import time

how, *command = sys.argv[1:]
open("struck.py", "w").write(f"""import os, subprocess
def strike(pid):
    kill = "echo kill $(date +%T) >>../kills; kill -TERM $0; "
    subprocess.Popen(["sh", "-c", "sleep 1; " + "{"sleep 6; ".join(["@"] * int(how))}".replace("@", kill), str(pid)])
""")
child, terminal = pty.fork()
if child == 0:
    os.environ["TERM"] = "dumb"
    os.execvp(command[0], command)
began, typed, shown = time.monotonic(), 0, b""
while time.monotonic() - began < 11:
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
    if not typed and b"(Pdb) " in shown:
        typed = 1
        os.write(terminal, b"strike()\n")
pid, status = os.waitpid(child, os.WNOHANG)
if pid == 0:
    print("   it still runs after 11 s")
    os.kill(child, 9)
    os.waitpid(child, 0)
else:
    print("   exit", os.waitstatus_to_exitcode(status))
print("  ", open("../kills").read().split("\n") if os.path.exists("../kills") else "no kill")
