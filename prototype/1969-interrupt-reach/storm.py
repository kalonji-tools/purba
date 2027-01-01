"""storm.py <purba> <target: group|purba|any> <signals: 1|2> <runs>: interrupts at random moments of a short run."""
import collections, os, random, re, signal, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import probe

purba, target, count, runs = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
TEST = "".join(
    f"def test_{i}():\n    print('text {i}')\n    got = sum(range(2000))\n    assert got == 1999000\n    assert got != 1\n    assert got > 2\n\n\n"
    for i in range(12)
)
root = Path(tempfile.mkdtemp(prefix="storm-", dir="/tmp/claude-1969"))


def one(seed):
    draw = random.Random(seed)
    folder = root / str(seed)
    folder.mkdir()
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_a.py").write_text(TEST)
    env = dict(os.environ, TMPDIR=str(folder))
    child = subprocess.Popen([purba, "test_a.py"], cwd=folder, env=env, start_new_session=True, preexec_fn=probe.defaults, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    time.sleep(draw.uniform(0.05, 0.55))
    for at in range(count):
        if at:
            time.sleep(draw.choice([0, 0.0005, 0.005, 0.05]))
        try:
            if target == "group":
                os.killpg(child.pid, signal.SIGINT)
            elif target == "purba":
                os.kill(child.pid, signal.SIGINT)
            else:
                pids = subprocess.run(["pgrep", "-g", str(child.pid)], capture_output=True, text=True).stdout.split()
                os.kill(int(draw.choice(pids)), signal.SIGINT)
        except (ProcessLookupError, IndexError):
            pass
    try:
        out, err = child.communicate(timeout=15)
    except subprocess.TimeoutExpired:
        os.killpg(child.pid, signal.SIGKILL)
        out, err = child.communicate()
        return "HUNG 15 s", seed, out + err
    time.sleep(0.2)
    left = subprocess.run(["pgrep", "-g", str(child.pid)], capture_output=True, text=True).stdout.split()
    err = err.replace("purba: interrupt: SIGINT; a second interrupt exits at once\n", "<line> ")
    total = re.search(r"^12 cases: (.*)", out, re.M)
    shape = "no count"
    if total:
        numbers = [int(n) for n in re.findall(r"\d+", total[1])]
        lines = len(re.findall(r"^test_a.py::\w+ (passed|interrupted)", out, re.M))
        unreached = int((re.search(r"(\d+) unreached", total[1]) or [0, 0])[1])
        kinds = ", ".join(re.findall(r"[a-z][a-z ]+", total[1]))
        shape = f"count [{kinds}]" + ("" if sum(numbers) == 12 and lines == 12 - unreached else f" WRONG SUM {total[1]} {lines}")
    return f"exit {child.returncode}, {shape}, stderr {err.strip()[:160]!r}" + (f", {len(left)} LEFT" if left else ""), seed, out + err


with ThreadPoolExecutor(14) as pool:
    got = collections.defaultdict(list)
    for kind, seed, text in pool.map(one, range(runs)):
        got[kind].append(seed)
for kind, seeds in sorted(got.items(), key=lambda item: -len(item[1])):
    print(f"{len(seeds):4} {kind}  e.g. {seeds[:3]}")
