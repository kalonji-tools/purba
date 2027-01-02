"""bench.py NAME=PURBA...: the least and the middle wall time of 12 runs of each, in turn, in ms. It stops at a run where a test does not pass."""
import pathlib, shutil, statistics, subprocess, sys, tempfile, time

builds = dict(build.split("=", 1) for build in sys.argv[1:])
TESTS = {
    "300 tests that change no file, at 4": ("".join(f"def test_{i}():\n    assert {i} + 1 == {i + 1}\n\n" for i in range(300)), 4, 0),
    "the same in a tree of 20,000 files, at 4": ("".join(f"def test_{i}():\n    assert {i} + 1 == {i + 1}\n\n" for i in range(300)), 4, 20_000),
    "8 tests that make 500 files each, at 4": ("from pathlib import Path\n\n" + "".join(f"def test_{i}():\n    for n in range(500):\n        Path(f'made-{i}-{{n}}').write_text('x')\n    assert {i} + 1 == {i + 1}\n\n" for i in range(8)), 4, 0),
}
for name, (text, count, files) in TESTS.items():
    took = {build: [] for build in builds}
    root = pathlib.Path(tempfile.mkdtemp(prefix="p1974-bench-"))
    (root / "test_it.py").write_text(text)
    (root / "pyproject.toml").write_text("[tool.purba]\n")
    for n in range(files):
        (root / f"d{n // 200}").mkdir(exist_ok=True)
        (root / f"d{n // 200}" / f"f{n}").write_text("x")
    for _ in range(12):
        for build, purba in builds.items():
            start = time.perf_counter()
            done = subprocess.run([purba, "--cases-at-once", str(count), "test_it.py"], cwd=root, capture_output=True, text=True)
            took[build].append((time.perf_counter() - start) * 1000)
            tests = text.count("def test_")
            assert f"\n{tests} cases: {tests} passed" in done.stdout, done.stdout + done.stderr
            for path in root.glob("made-*"):
                path.unlink()
    shutil.rmtree(root)
    print(name + ": " + ", ".join(f"{b} {min(t):.0f} least {statistics.median(t):.0f} middle" for b, t in took.items()), flush=True)
