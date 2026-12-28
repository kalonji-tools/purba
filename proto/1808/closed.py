"""closed.py <purba>: the terminal closes under purba, after a Ctrl-C or after a SIGTERM. Reads how purba ends, and what is left."""
import os, pathlib, pty, select, shutil, signal, subprocess, sys, tempfile, time
HERE = pathlib.Path(__file__).resolve().parent
def run(purba, module, cases, first, to_file):
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1808-closed-"))
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    for s in (f"test_{module}.py", "own.py"):
        (folder / s).write_text((HERE / s).read_text())
    pid, t = pty.fork()
    if pid == 0:
        os.chdir(folder)
        for s in (signal.SIGINT, signal.SIGHUP): signal.signal(s, signal.SIG_DFL)
        if to_file: os.dup2(os.open("shown.txt", os.O_CREAT | os.O_WRONLY), 1)
        os.environ.update(PURBA_PROTO_CASES=str(cases), PYTHONPATH=str(folder), PYTHONDONTWRITEBYTECODE="1", TERM="dumb")
        os.execv(purba, [purba])
    seen, end, sent = b"", time.time() + 8, False
    while time.time() < end and b"exits at once" not in seen:
        if not sent and time.time() > end - 7:
            os.write(t, b"\x03") if first == "ctrl-c" else os.kill(pid, signal.SIGTERM); sent = True
        if select.select([t], [], [], 0.05)[0]: seen += os.read(t, 4096)
    time.sleep(0.4); os.close(t); began = time.time(); status = None
    while time.time() - began < 12:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done: break
        time.sleep(0.005)
    else: os.kill(pid, signal.SIGKILL); print("HANGS"); os.waitpid(pid, 0)
    took = time.time() - began; time.sleep(0.2)
    left = [l for l in subprocess.run(["ps", "-s", str(pid), "-o", "pid=,stat="], capture_output=True, text=True).stdout.splitlines() if l.split()[1][0] != "Z"]
    print(f"{module} N={cases}, {first}, then the terminal closes, stdout {'a file' if to_file else 'the terminal'}: exit {os.waitstatus_to_exitcode(status)}, {took:.2f} s, {len(left)} left")
    if to_file: print("".join("    | " + l + "\n" for l in (folder / "shown.txt").read_text().splitlines()), end="")
    shutil.rmtree(folder)
for module in ("hangs", "prompt"):
    for cases in (1, 4):
        for first in ("ctrl-c", "sigterm"):
            for to_file in (False, True):
                run(sys.argv[1], module, cases, first, to_file)
