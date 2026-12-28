"""lost_ctrl_c.py <purba> <module> <N> <gap>: at the first (Pdb): types `p to`, waits <gap> s, Ctrl-C; does a new prompt come in 1.5 s, or after one more key?"""
import os, pathlib, pty, select, signal, sys, tempfile, time
purba, module, n, gap = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
src = pathlib.Path(__file__).parent
d = pathlib.Path(tempfile.mkdtemp(prefix="purba-1808-")); (d/"pyproject.toml").write_text("[tool.purba]\n"); (d/f"test_{module}.py").write_text((src/f"test_{module}.py").read_text())
pid, fd = pty.fork()
if pid == 0:
    try:
        os.chdir(d); signal.signal(signal.SIGINT, signal.SIG_DFL); os.environ.update(TERM="dumb", PURBA_PROTO_CASES=n, PYTHONDONTWRITEBYTECODE="1")
        os.execv(purba, [purba, f"test_{module}.py"])
    finally: os._exit(127)
t = b""
def until(word, count, limit):
    global t
    end = time.monotonic() + limit
    while time.monotonic() < end and t.count(word) < count:
        if select.select([fd], [], [], .01)[0]:
            try: t += os.read(fd, 65536)
            except OSError: return False
    return t.count(word) >= count
until(b"(Pdb) ", 1, 5); time.sleep(.7)
if gap >= 0: os.write(fd, b"p to")
time.sleep(max(gap, 0)); os.write(fd, b"\x03")
first = until(b"(Pdb) ", 2, 1.5)
key = first or (os.write(fd, b"x") and until(b"(Pdb) ", 2, 1.5))
print("prompt at once" if first else "prompt after one more key" if key else "no prompt")
os.killpg(pid, 9)
