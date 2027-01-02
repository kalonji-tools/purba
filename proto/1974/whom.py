"""whom.py PURBA SECONDS: whom does a file's last change name at 4 cases at once, for each way to read the start of a case?

One test of 16 writes one file, in one of five ways. Each run draws which test writes, and how long each test sleeps.
"""
import collections, concurrent.futures, os, pathlib, random, shutil, subprocess, sys, tempfile, time

purba, seconds = sys.argv[1], float(sys.argv[2])
WRITES = {
    "append": "with open('f', 'a') as f: f.write('y')",
    "make": "Path('new').write_text('y')",
    "replace": "Path('f.tmp').write_text('y'); os.replace('f.tmp', 'f')",
    "utime": "os.utime('f', (5, 5))",
    "copy2": "shutil.copy2('f', 'new')",
}
NAPS = {"trivial": lambda r: 0, "0 to 10 ms": lambda r: r.uniform(0, 0.010)}
base = tempfile.mkdtemp(prefix="whom-", dir="/tmp/claude-1974" if os.path.isdir("/tmp/claude-1974") else None)


def once(seed):
    r = random.Random(seed)
    how, shape = list(WRITES)[seed % 5], list(NAPS)[seed // 5 % 2]
    writer = r.randrange(16)
    work = pathlib.Path(tempfile.mkdtemp(dir=base))
    (work / "pyproject.toml").write_text("[tool.purba]\n")
    (work / "f").write_text("x")
    os.utime(work / "f", (10**9, 10**9))
    (work / "test_a.py").write_text("import os, shutil, time\nfrom pathlib import Path\n\n" + "\n\n".join(
        f"def test_{i}():\n" + (f"    {WRITES[how]}\n" if i == writer else "")
        + f"    time.sleep({NAPS[shape](r)})\n    assert 1 == 1\n" for i in range(16)))
    run = subprocess.run([purba, "--cases-at-once", "4", "test_a.py"], cwd=work, env=os.environ | {"PROTO_1974_CLOCKS": "1"}, capture_output=True, text=True, timeout=50)
    shutil.rmtree(work)
    found = [line.split("\t") for line in run.stderr.splitlines() if line.startswith("PROBE")]
    if "16 passed" not in run.stdout or len(found) != 1:
        return [(how, "BAD RUN " + run.stdout[-300:])]
    gave = []
    for field in found[0][4:]:
        clock, _, names = field.partition("=")
        names = names.split(",") if names else []
        right = f"test_{writer}" in names
        kind = "nobody" if not names else "the writer alone" if right and len(names) == 1 else "the writer and others" if right else "ONLY OTHERS"
        gave.append((how, f"{clock}: {kind}"))
    return gave


count, seed, end = collections.Counter(), 0, time.monotonic() + seconds
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    while time.monotonic() < end:
        for gave in pool.map(once, range(seed, seed + 40)):
            count.update(gave)
        seed += 40
print(f"{seed} runs, {sys.platform}, load {os.getloadavg()[0]:.1f}")
for how in WRITES:
    for (name, kind), n in sorted(count.items()):
        if name == how:
            print(f"  {how:8} {kind}: {n}")
shutil.rmtree(base, ignore_errors=True)
