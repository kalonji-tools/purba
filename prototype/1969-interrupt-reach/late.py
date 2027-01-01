"""late.py <purba>: the second SIGINT <delay> after the first one, which lands <at> s after the start. What prints?"""
import collections, os, signal, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import probe
purba = sys.argv[1]
TEST = "".join(f"def test_{i}():\n    got = {i}\n    assert got == {i}\n\n\n" for i in range(3))
root = Path(tempfile.mkdtemp(prefix="late-", dir="/tmp/claude-1969"))
def one(key):
    at, delay, n = key
    folder = root / f"{at}-{delay}-{n}"; folder.mkdir()
    (folder / "pyproject.toml").write_text("[tool.purba]\n"); (folder / "test_a.py").write_text(TEST)
    child = subprocess.Popen([purba, "test_a.py"], cwd=folder, start_new_session=True, preexec_fn=probe.defaults, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if at == "test":
        while not child.stdout.readline(): pass
    else:
        time.sleep(at)
    os.kill(child.pid, signal.SIGINT); child.stderr.readline(); time.sleep(delay)
    try: os.kill(child.pid, signal.SIGINT)
    except ProcessLookupError: pass
    out = child.stdout.read(); child.wait()
    return at, delay, "count" if " cases: " in out else "no count", child.returncode
with ThreadPoolExecutor(8) as pool:
    got = collections.Counter(pool.map(one, [(a, d, n) for a in ("test",) for d in (0, 0.002, 0.005, 0.01, 0.02, 0.04, 0.08) for n in range(12)]))
for key, n in sorted(got.items(), key=str): print(n, *key)
