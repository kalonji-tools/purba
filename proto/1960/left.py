"""Two SIGINTs to the group of a run whose test computes in C; then: which process of the group lives, and how long."""
import os, pathlib, signal, subprocess, sys, tempfile, time
purba, *arguments = sys.argv[1:]
for _ in range(5):
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1960-")).resolve()
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_it.py").write_text('import itertools\nimport os\nimport pathlib\n\n\ndef test_c() -> None:\n    pathlib.Path(os.environ["KEPT"]).write_text("")\n    got = sum(itertools.repeat(1, 10**13))\n    assert got == 1\n')
    kept = tempfile.mktemp(prefix="purba-1960-kept-")
    ran = subprocess.Popen([purba, *arguments], cwd=folder, env={**os.environ, "KEPT": kept}, start_new_session=True, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    while not os.path.exists(kept):
        time.sleep(0.01)
    time.sleep(1.5)
    os.killpg(ran.pid, signal.SIGINT); time.sleep(0.2); os.killpg(ran.pid, signal.SIGINT)
    code = ran.wait(); began = time.monotonic(); first = None
    while True:
        listed = subprocess.run(["ps", "-A", "-o", "pgid=,stat=,args="], capture_output=True, text=True).stdout.splitlines()
        left = [row for row in listed if row.split()[0] == str(ran.pid) and row.split()[1][0] != "Z"]
        first = left if first is None else first
        if not left or time.monotonic() - began > 5:
            break
        time.sleep(0.005)
    print(code, f"{len(first)} left at once; none after {1000 * (time.monotonic() - began):.0f} ms" if not left else f"still {left}")
