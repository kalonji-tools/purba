"""screen.py <seconds> <command ...>: runs the command in a terminal of its own, 120 columns wide, and prints what the terminal shows at the end. After <seconds> it kills the command. Linux only."""

import fcntl
import os
import pty
import select
import signal
import struct
import sys
import termios
import time

import pyte

ROWS = 400  # tall, so that nothing scrolls away
most, command = float(sys.argv[1]), sys.argv[2:]
pid, terminal = pty.fork()
if pid == 0:
    try:
        os.environ["TERM"] = "xterm-256color"
        os.execv(command[0], command)
    finally:
        os._exit(127)
fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, 120, 0, 0))
text, start, ended = b"", time.monotonic(), None


def read(seconds: float) -> bool:
    global text
    if not select.select([terminal], [], [], seconds)[0]:
        return False
    try:
        text += os.read(terminal, 65536)
    except OSError:
        return False
    return True


while ended is None and time.monotonic() < start + most:
    read(0.02)
    done, status = os.waitpid(pid, os.WNOHANG)
    if done:
        ended = os.waitstatus_to_exitcode(status)
while read(0.05):
    pass
screen = pyte.Screen(120, ROWS)
pyte.ByteStream(screen).feed(text)
print("\n".join(row.rstrip() for row in screen.display).rstrip("\n"))
if ended is None:
    os.killpg(pid, signal.SIGKILL)
    print(f"[still running after {most:.0f} s, so the reviewer's script killed it]")
elif ended < 0:
    print(f"[ended by {signal.Signals(-ended).name}]")
else:
    print(f"[exit {ended}]")
