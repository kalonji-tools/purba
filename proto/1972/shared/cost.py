"""PROTOTYPE (#1972): cost.py MAIN_PURBA SHARE_PURBA: the time of a run with a server for each case, and with one that the cases share. Median of 5 runs, one at a time.
cost.py --write OUT writes the projects alone, for count.sh."""
import importlib.util, statistics, subprocess, sys, tempfile, time
from pathlib import Path

main, share = sys.argv[1:3]
out = Path(share) if main == "--write" else Path(tempfile.mkdtemp(prefix="cost-1972-"))
sys.argv = [sys.argv[0], tempfile.mkdtemp()]
spec = importlib.util.spec_from_file_location("lines", Path(__file__).resolve().parent / "lines.py")
lines = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lines)
EACH = lines.HEAD.replace("Samples, Shared,", "Samples,").replace("class Web(Shared[str]", "class Web(Samples[str]").replace("def start(self)", "def sample(self)").replace("def stop(self", "def discard(self")
plain = "".join(f"\n\ndef test_{n}() -> None:\n    one = len([{n}])\n    assert one == 1\n" for n in range(100)).lstrip("\n")
served = "".join(lines.test(f"test_{n}") for n in range(40))
PROJECTS = {"100 tests, no stock": plain, "40 tests, a server each": EACH + served, "40 tests, one server": lines.HEAD + served}
RUNS = [(name, wheel, purba) for name in PROJECTS for wheel, purba in (("main", main), ("share", share)) if not (wheel == "main" and "one server" in name)]
took: dict[tuple[str, str], list[float]] = {}
for at, (name, text) in enumerate(PROJECTS.items()):
    (out / name / "tests").mkdir(parents=True)
    (out / name / "pyproject.toml").write_text("[tool.purba]\n")
    (out / name / "tests/test_web.py").write_text(text)
if main == "--write":
    sys.exit()
for _ in range(5):
    for name, wheel, purba in RUNS:
        began = time.perf_counter()
        run = subprocess.run([purba, "--random-seed", "81"], cwd=out / name, capture_output=True, text=True, env={"PATH": "/usr/bin:/bin", "HOME": "/tmp", "PROJECT": str(out / "project")})
        took.setdefault((name, wheel), []).append(time.perf_counter() - began)
        assert run.returncode == 0, run.stdout + run.stderr
for (name, wheel), times in took.items():
    print(f"{name:26} {wheel:6} median {statistics.median(times) * 1000:6.0f} ms  (from {min(times) * 1000:.0f} to {max(times) * 1000:.0f})")
