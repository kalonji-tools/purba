"""PROTOTYPE (#1799), throwaway: the time of five workloads, by where and what purba imports before a case forks.

bench.py <purba of wheel.sh> <rounds>. Runs each way in turns, one at a time, and prints the median in ms.
"""
import os, pathlib, statistics, subprocess, sys, tempfile, time

ALL = "inspect,traceback,textwrap,sysconfig:get_paths,pickle"
NOT_PICKLE = "inspect,traceback,textwrap,sysconfig:get_paths"
WAYS = {
    "off": {},
    "purba inspect": {"PURBA_PROTO_AT": "purba"},
    "purba failure": {"PURBA_PROTO_AT": "purba", "PURBA_PROTO_HOLD": NOT_PICKLE},
    "zygote inspect": {"PURBA_PROTO_AT": "zygote"},
}
passes = lambda i: f"def test_{i}():\n    got = {i}\n    assert got == {i}\n\n\n"
fails = lambda i: f"def test_{i}():\n    got = {i}\n    assert got == -1\n\n\n"
raises = lambda i: f"def test_{i}():\n    raise ValueError({i})\n\n\n"
three = lambda i: f"def test_{i}():\n    got = {i}\n    assert got == {i}\n    assert got < {i + 1}\n    assert got > {i - 1}\n\n\n"
LOADS = {
    "1 test": {"test_a.py": passes(0)},
    "100 tests": {"test_a.py": "".join(map(passes, range(100)))},
    "30 modules": {f"test_{m}.py": passes(m) for m in range(30)},
    "30 raise": {"test_a.py": "".join(map(raises, range(30)))},
    "30 fail": {"test_a.py": "".join(map(fails, range(30)))},
    "10 of 3 asserts": {"test_a.py": "".join(map(three, range(10)))},
}

def main(purba, rounds):
    clean = {k: v for k, v in os.environ.items() if not k.startswith("PURBA")}
    times = {(way, load): [] for way in WAYS for load in LOADS}
    with tempfile.TemporaryDirectory() as home:
        for load, files in LOADS.items():
            folder = pathlib.Path(home, load); folder.mkdir()
            (folder / "pyproject.toml").write_text("[tool.purba]\n")
            for name, text in files.items():
                (folder / name).write_text(text)
        said = {}
        for turn in range(rounds + 1):
            for way, env in WAYS.items():
                for load in LOADS:
                    start = time.perf_counter()
                    ran = subprocess.run([purba, "--random-seed", "81"], cwd=pathlib.Path(home, load), env=clean | env, capture_output=True, text=True)
                    spent = (time.perf_counter() - start) * 1e3
                    if said.setdefault(load, ran.stdout) != ran.stdout:
                        print("DIFFERS", way, load)
                    if turn:
                        times[way, load].append(spent)
    print(f"{'':16}" + "".join(f"{load:>17}" for load in LOADS))
    for way in WAYS:
        print(f"{way:16}" + "".join(f"{statistics.median(times[way, load]):17.1f}" for load in LOADS))

main(sys.argv[1], int(sys.argv[2]))
