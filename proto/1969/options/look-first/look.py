"""look.py <files> <repeats> <venv>...: what two Ctrl-C give in a tree of <files> files, by wheel

The test makes one file in the tree, and then hangs. The second Ctrl-C comes 0.4 s after the first.
"""
import collections
import os
import signal
import statistics
import subprocess
import sys
import time
from pathlib import Path

files, repeats, venvs = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3:]
base = Path(f"/tmp/claude-1969/pred/tree-{files}")
if not (base / "made").exists():
    for folder in range(files // 500):
        path = base / "data" / f"{folder // 100}" / f"{folder}"
        path.mkdir(parents=True)
        for name in range(500):
            (path / f"f{name}.txt").touch()
    (base / "pyproject.toml").write_text("[tool.purba]\n")
    (base / "test_hangs.py").write_text(
        "import signal, time\nfrom pathlib import Path\n\n\ndef test_hangs():\n"
        "    signal.signal(signal.SIGINT, signal.SIG_IGN)\n"
        "    Path('made-by-the-test.txt').touch()\n"
        f"    Path('/tmp/claude-1969/pred/marker-{files}').touch()\n"
        "    time.sleep(60)\n"
    )
    (base / "made").touch()
marker = Path(f"/tmp/claude-1969/pred/marker-{files}")
if sys.argv[2] == "0":
    sys.exit(0)
start = time.perf_counter()
seen = sum(len([e.stat() for e in os.scandir(d)]) for d, _, _ in os.walk(base / "data"))
print(f"== {files} files (a walk in Python takes {time.perf_counter() - start:.2f} s, {seen} entries)")
for venv in venvs:
    took, texts = [], collections.Counter()
    for _ in range(repeats):
        for path in (marker, base / "made-by-the-test.txt"):
            path.unlink(missing_ok=True)
        run = subprocess.Popen(
            [f"/tmp/claude-1969/venv-{venv}-3.14/bin/purba", "test_hangs.py", "--random-seed", "7"],
            cwd=base, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
            start_new_session=True,
            preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL),
        )
        while not marker.exists():
            time.sleep(0.005)
        time.sleep(0.1)
        os.killpg(run.pid, signal.SIGINT)
        time.sleep(0.4)
        second = time.perf_counter()
        os.killpg(run.pid, signal.SIGINT)
        text = run.communicate(timeout=60)[0]
        took.append(time.perf_counter() - second)
        texts[(run.returncode, text)] += 1
    print(f"-- {venv}: {statistics.median(took):.2f} s to the end, from {min(took):.2f} to {max(took):.2f}")
    for (code, text), times in texts.items():
        print(f"   {times} of {repeats}, exit {code}")
        print("".join(f"     | {line}\n" for line in text.splitlines()) or "     | (nothing)\n", end="")
