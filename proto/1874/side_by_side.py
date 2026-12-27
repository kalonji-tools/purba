"""PROTOTYPE (#1874): SIGKILL to purba alone while 4 cases of a module of 64 run side by side.

python side_by_side.py <purba> <new work folder>
"""
import os, signal, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

PURBA, WORK = os.path.abspath(sys.argv[1]), Path(sys.argv[2]).resolve()
HEAD = '''import os, signal, time
from pathlib import Path
def act(i, seconds, masked=False, undo=0):
    if masked: signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGTERM, signal.SIGINT})
    Path(f"started-{i}").touch()
    try: time.sleep(seconds)
    finally: time.sleep(undo); Path(f"finally-{i}").touch()
    return 1
'''
TEST = "\ndef test_{i}() -> None:\n    n = act({i}, {s}, {m}, {u})\n    assert n == 1\n"
KINDS = {
    "each test takes 0.2 s": lambda i: (0.2, False, 0),
    "each test hangs": lambda i: (3600, False, 0),
    "each test hangs, and each second one blocks SIGTERM": lambda i: (3600, i % 2 == 1, 0),
    "each test hangs, and their undos take 0, 0.15, 0.3 and 0.45 s": lambda i: (3600, False, i * 0.15),
}

def group(pids):
    if not pids: return []
    out = subprocess.run(["ps", "-o", "pid=,stat=", "-p", ",".join(map(str, pids))], capture_output=True, text=True).stdout
    return [int(p) for p, stat in (line.split()[:2] for line in out.splitlines()) if "Z" not in stat]

def tree(pid):
    kids = [int(k) for k in subprocess.run(["pgrep", "-P", str(pid)], capture_output=True, text=True).stdout.split()]
    return [p for k in kids for p in (k, *tree(k))]

def one(job):
    kind, mode = job
    d = WORK / f"{list(KINDS).index(kind)}-{mode}"; d.mkdir(parents=True)
    (d / "pyproject.toml").write_text("[tool.purba]\n")
    (d / "test_s.py").write_text(HEAD + "".join(TEST.format(i=i, s=KINDS[kind](i)[0], m=KINDS[kind](i)[1], u=KINDS[kind](i)[2]) for i in range(64)))
    env = {**os.environ, "PURBA_PROTO_CASES": "4", "PURBA_PROTO_GRACE_MS": "700"}
    if mode != "off": env["PURBA_PROTO_DEATH"] = mode.split("-")[0]
    if mode.endswith("-alone"): env["PURBA_PROTO_NO_KERNEL"] = "1"
    p = subprocess.Popen([PURBA, "test_s.py"], cwd=d, env=env, stdout=open(d / "out.txt", "w"), stderr=subprocess.STDOUT, start_new_session=True)
    while len(list(d.glob("started-*"))) < 4: time.sleep(0.01)
    time.sleep(0.3)
    pids = tree(p.pid); before = len(list(d.glob("started-*")))
    t = time.monotonic(); p.kill(); p.wait()
    # A case that starts after the kill is no process of this list, so read the zygote's tree each time.
    left = pids
    while left and time.monotonic() - t < 6:
        for k in list(left): left += [n for n in tree(k) if n not in left]
        left = group(left); time.sleep(0.02)
    took = time.monotonic() - t
    after = len(list(d.glob("started-*"))) - before
    for k in left:
        try: os.kill(k, signal.SIGKILL)
        except ProcessLookupError: pass
    end = f"{len(left)} processes LEFT after 6 s" if left else f"all gone after {took * 1000:4.0f} ms"
    return kind, f"  {mode:11} {len(pids)} processes; {end}; tests started before the kill {before}, after it {after}; finally ran in {len(list(d.glob('finally-*')))}"

jobs = [(kind, mode) for kind in KINDS for mode in ("off", "poll", "guard", "poll-alone", "guard-alone")]
with ThreadPoolExecutor(5) as pool: done = list(pool.map(one, jobs))
print("N=4, 64 tests in one module, grace 700 ms; -alone: the kernel does not kill a case as its zygote ends")
for kind in KINDS:
    print(kind); print("\n".join(line for k, line in done if k == kind))
