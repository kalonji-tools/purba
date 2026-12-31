"""terminal.py <seconds> <typed> <command>...: runs a command in a terminal of its own.

It types one item of <typed>, split at `,`, at each `(Pdb) ` prompt, and `^C` sends an
interrupt 0.7 s after the last output. Prints what the terminal shows, and the exit.
"""

import os
import pty
import select
import signal
import sys
import time

limit, typed, *command = sys.argv[1:]
items = [item for item in typed.split(",") if item]
pid, terminal = pty.fork()
if pid == 0:
    # A shell ignores the interrupt in what it starts in the background.
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    os.execvp(command[0], command)
shown = b""
answered = 0
ends = time.monotonic() + float(limit)
state = "ended"
while True:
    wait = 0.7 if items and items[0] == "^C" else max(0.0, ends - time.monotonic())
    ready, _, _ = select.select([terminal], [], [], wait)
    if ready:
        try:
            chunk = os.read(terminal, 65536)
        except OSError:
            break
        if not chunk:
            break
        shown += chunk
    elif items and items[0] == "^C":
        items.pop(0)
        os.write(terminal, b"\x03")
    if b"name? " in shown and not answered:
        answered = 1
        os.write(terminal, b"Ada\n")
    if shown.count(b"(Pdb) ") > answered and items and items[0] != "^C":
        answered += 1
        os.write(terminal, items.pop(0).encode() + b"\n")
    if time.monotonic() > ends:
        state = "TIMED OUT"
        os.kill(pid, signal.SIGKILL)
        break
_, status = os.waitpid(pid, 0)
print(shown.decode(errors="replace").replace("\r\n", "\n"), end="")
print(f"[{state}: {os.waitstatus_to_exitcode(status)}; prompts: {shown.count(b'(Pdb) ')}]")
