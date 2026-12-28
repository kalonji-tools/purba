> **One claim below is too wide.** The tests of the prototype's probe do not all sleep 100 ms, because its writer sleeps 50 ms. [Post pass 1, breach 2](https://github.com/kalonji-tools/purba/pull/1937#issuecomment-8162332318) holds the correction.

## The answers of the grilling

The person answered on 2026-12-28 with "agree" to the four recommendations of the round, and to the choices D5 to D7 that the round disclosed.

| | the decision | weighed and not chosen |
|---|---|---|
| D1 | At N=1, purba walks the tree after each case, and charges the case between two walks. | one walk around the module, which charges the case that ran at a file's last change: it misses a change, or names another case, as the probes below show |
| D2 | A file that a case removed is a breach of the case between the two walks. It needs no time. | the last change of its folder, for one walk around the module |
| D3 | The walk passes by a virtual environment: a folder that holds `pyvenv.cfg`. | walk it: an environment can hold most files of the tree, 19,911 of 20,017 in one probe below |
| D4 | The walk passes by each `__pycache__` folder. | charge the test that first imports a module: the first run then has a breach that the second run has not |
| D5 | The walk passes by `.purba/`, which purba writes. | |
| D6 | The walk reads `.git/`. | |
| D7 | The walk after a case is also the walk before the next case, so purba walks once between two cases, and not twice. | |

The probe at N=1 came first, as the third item under Decide asks.

### Whom each way names

Each probe ran on the prototype of [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859), a wheel of [`cb90301e`](https://github.com/kalonji-tools/purba/blob/cb90301e/crates/execution/src/hand.rs), with CPython 3.13.13, on Linux 7.3.9 and ext4, at N=1.

| what the tests do | a walk after each case names | one walk around the module names |
|---|---|---|
| one makes a file | that test | that test |
| two write one file | both | the last one |
| one makes a file, and a later one removes it | both | nobody |
| one removes a file | that test | that test, by the last change of the folder |
| one copies a file with `shutil.copy2`, or sets its time with `os.utime` | that test | nobody by `mtime`, that test by `ctime` |

### A file's time can come before the case that wrote it

One walk around the module compares the time of a file with the start and the end of each case. Linux stamps a file from [a clock that moves once per tick, and gives a finer time only to a file whose time something read recently](https://github.com/torvalds/linux/blob/v7.3/Documentation/filesystems/multigrain-ts.rst?plain=1#L9-L31). A tick takes 1 ms on the kernel of the probe. So a file can get a time from before the start of the case that wrote it.

One test makes a file, a second does nothing, and a third appends to the file. For the third write:

| 150 runs of each | the load | the third test | nobody | the second test, which wrote nothing |
|---|--:|--:|--:|--:|
| the case between two walks, in each of three batches | 1, 5 and 11 | 150 | 0 | 0 |
| the case that ran at the file's last change, batch 1 | 1 | 94 | 55 | 1 |
| the same, batch 2 | 11 | 140 | 10 | 0 |
| the same, batch 3 | 5 | 120 | 30 | 0 |

[The findings of the prototype](https://github.com/kalonji-tools/purba/issues/1859#issuecomment-8126278775) say that one walk around the module names the cases that a walk after each case names. That holds for its probes, whose tests [sleep 100 ms](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/probes/s1_python/test_s1.py#L5-L8). It does not hold for the short tests above.

### What each costs

40 trivial tests at N=1, with a load of about 1. Each number is the median of 5 runs, and of 3 for the third tree:

| the tree | files | no walk | one walk around the module | a walk after each case |
|---|--:|--:|--:|--:|
| flask | 106 | 122 ms | 120 ms | 131 ms |
| flask, and its virtual environment | 773 | 120 ms | 120 ms | 180 ms |
| flask, and a virtual environment with 19,911 files | 20,017 | 168 ms | 276 ms | 2,569 ms |
| two copies of a purba checkout with its build | 59,814 | 243 ms | 652 ms | 8,769 ms |

The walk of the prototype enters a virtual environment. So the first row stands in for D3, as the third tree without its environment. No build passes one by.

### Python's own files

A test that is the first to import a helper left `./__pycache__/helper.cpython-313.pyc` in the first run, and nothing in the second. Python [caches the compiled version of each module there](https://github.com/python/cpython/blob/v3.13.13/Doc/tutorial/modules.rst?plain=1#L223-L227).

### What no probe shows

- Nothing ran on macOS, on another file system, or on a kernel with a longer tick.
- The prototype walks once after each case that purba reads. It passes by `.git/`, `.purba/` and `__pycache__`, so no probe times a walk of `.git/`.
- Nobody checked whether an environment of conda holds a `pyvenv.cfg`. Where it holds none, the walk reads it.

<details><summary><code>charge.py</code></summary>

```python
"""charge.py PURBA: N=1. Whom a walk after each case names, and whom one walk around the module names.

"between" is the case between two walks. "mtime", "ctime" and "folder" are the cases that ran at that time,
from two lists of the folder around a run with no walk. PURBA is the prototype of #1859 at cb90301e.
"""
import os, pathlib, re, shutil, subprocess, sys, tempfile

TEST = "def test_{}():\n    {}\n    got = 1\n    assert got == 1\n"
MAKE, WAIT = 'pathlib.Path("f").write_text("x")', "pass"
SCENARIOS = {
    "one test makes f": [WAIT, MAKE, WAIT],
    "two tests write f": [MAKE, WAIT, 'open("f", "a").write("y")'],
    "one makes f, one removes it": [MAKE, WAIT, 'os.remove("f")'],
    "one removes a file": [WAIT, 'os.remove("kept")', WAIT],
    "one copies with copy2": [WAIT, 'shutil.copy2("kept", "f")', WAIT],
    "one sets the time with utime": [WAIT, MAKE + '; os.utime("f", (0, 0))', WAIT],
}


def run(acts, walk):
    work = pathlib.Path(tempfile.mkdtemp())
    (work / "pyproject.toml").write_text("[tool.purba]\n")
    (work / "kept").write_text("kept\n")
    os.utime(work / "kept", (10**9, 10**9))
    body = "\n\n".join(TEST.format(i + 1, act) for i, act in enumerate(acts))
    (work / "test_a.py").write_text("import os\nimport pathlib\nimport shutil\n\n" + body)
    times = work.with_suffix(".tsv")
    env = os.environ | {"PURBA_PROTO_CASES": "1", "PURBA_PROTO_TIMES": str(times)} | ({"PURBA_PROTO_WALK": "case"} if walk else {})
    was = {f: (work / f).stat() for f in ("kept", "f") if (work / f).exists()}
    done = subprocess.run([sys.argv[1], "test_a.py"], cwd=work, env=env, capture_output=True, text=True)
    now = {f: (work / f).stat() for f in ("kept", "f") if (work / f).exists()}
    now["."] = work.stat()
    cases = {}
    for line in times.read_text().splitlines():
        pid, what, ns, *label = line.split("\t")
        if what == "start":
            cases[pid] = [label[0].split("::")[-1], int(ns), None]
        else:
            cases[pid][2] = int(ns)
    shutil.rmtree(work)
    times.unlink()
    return was, now, list(cases.values()), done.stdout + done.stderr


for name, acts in SCENARIOS.items():
    *_, out = run(acts, walk=True)
    between = re.findall(r"between the walks: (.*)\)", out)
    was, now, cases, out = run(acts, walk=False)
    at = lambda ns: ", ".join(n for n, s, e in cases if s <= ns <= (e or ns)) or "nobody"
    once = []
    for f in sorted((was.keys() | now.keys()) - {"."}):
        if f not in now:
            once.append(f"no time; folder: {at(now['.'].st_mtime_ns)}")
        elif f not in was or was[f].st_mtime_ns != now[f].st_mtime_ns:
            once.append(f"mtime: {at(now[f].st_mtime_ns)}; ctime: {at(now[f].st_ctime_ns)}")
    print(f"{name}\n   after each case: {' | '.join(between)}\n   once around    : {' | '.join(once) or 'sees no change'}")
```

</details>

<details><summary>Its output</summary>

```text
2026-12-28T19:23:59Z load 11.46
one test makes f
   after each case: test_2
   once around    : mtime: test_2; ctime: test_2
two tests write f
   after each case: test_1 | test_3
   once around    : mtime: test_3; ctime: test_3
one makes f, one removes it
   after each case: test_1 | test_3
   once around    : sees no change
one removes a file
   after each case: test_2
   once around    : no time; folder: test_2
one copies with copy2
   after each case: test_2
   once around    : mtime: nobody; ctime: test_2
one sets the time with utime
   after each case: test_2
   once around    : mtime: nobody; ctime: test_2
```

</details>

<details><summary><code>second.py</code></summary>

```python
"""second.py PURBA RUNS: N=1. test_1 makes a file, test_3 writes it again. Which case does each way name for the second write?

The file clock's start is not logged, so a start one tick earlier stands in: it is the earliest the file clock can read.
"""
import os, pathlib, shutil, subprocess, sys, tempfile, time

purba, runs = sys.argv[1], int(sys.argv[2])
K = pathlib.Path(tempfile.mkdtemp())
work, times = K / "work-fix", K / "fix.tsv"
TESTS = """import pathlib


def test_1_makes():
    pathlib.Path("made.txt").write_text("x")
    got = 1
    assert got == 1


def test_2_quiet():
    got = 1
    assert got == 1


def test_3_writes_again():
    with pathlib.Path("made.txt").open("a") as file:
        file.write("y")
    got = 1
    assert got == 1
"""
count = {"between two walks": {}, "wall clock": {}, "one tick earlier": {}}
for _ in range(runs):
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir()
    (work / "pyproject.toml").write_text("[tool.purba]\n")
    (work / "test_twice.py").write_text(TESTS)
    times.unlink(missing_ok=True)
    env = os.environ | {"PURBA_PROTO_CASES": "1", "PURBA_PROTO_TIMES": str(times), "PURBA_PROTO_WALK": "case"}
    done = subprocess.run([purba, "test_twice.py"], cwd=work, env=env, capture_output=True, text=True)
    cases = {}
    for line in times.read_text().splitlines():
        pid, what, ns, *label = line.split("\t")
        if what == "start":
            cases[pid] = [label[0].split("::")[-1], int(ns), None]
        elif pid in cases:
            cases[pid][2] = int(ns)
    at = (work / "made.txt").stat().st_mtime_ns
    between = [l.split("walks: ")[1].rstrip(")") for l in (done.stdout + done.stderr).splitlines() if "between the walks" in l]
    got = {"between two walks": between[-1] if between else "no walk line"}
    for how, back in (("wall clock", 0), ("one tick earlier", 1_000_000)):
        got[how] = ", ".join(n for n, s, e in cases.values() if s - back <= at <= (e or at)) or "nobody"
    for how, who in got.items():
        count[how][who] = count[how].get(who, 0) + 1
print(f"{runs} runs; the file clock, CLOCK_REALTIME_COARSE, moves every {time.clock_getres(5) * 1000:.0f} ms")
for how, who in count.items():
    print(f"{how}: {who}")
```

</details>

<details><summary>Its output, batches 1 to 3. Batch 1 ran an earlier form of the script, with the same tests and the same comparison</summary>

```text
batch 1, 2026-12-28T19:19Z load 1.13
between two walks: {'test_3_writes_again': 150}
wall clock: {'nobody': 55, 'test_3_writes_again': 94, 'test_2_quiet': 1}
one tick earlier: {'test_3_writes_again': 149, 'test_2_quiet, test_3_writes_again': 1}

batch 2, 2026-12-28T19:24:01Z load 11.46
between two walks: {'test_3_writes_again': 150}
wall clock: {'test_3_writes_again': 140, 'nobody': 10}
one tick earlier: {'test_3_writes_again': 150}

batch 3, 2026-12-28T19:26:08Z load 5.07
150 runs; the file clock, CLOCK_REALTIME_COARSE, moves every 1 ms
between two walks: {'test_3_writes_again': 150}
wall clock: {'nobody': 30, 'test_3_writes_again': 120}
one tick earlier: {'test_3_writes_again': 150}
2026-12-28T19:26:38Z load 13.38
```

</details>

<details><summary><code>cost.sh</code></summary>

```bash
#!/usr/bin/env bash
# N=1: 40 trivial tests in three trees. No walk, one walk around the module, a walk after each case. Median of 5, alternating.
set -uo pipefail
B=/tmp/claude-1859/venv/bin/purba
K=/tmp/claude-1860-e96c82
med() { sort -n | awk '{a[NR]=$1} END {print a[int((NR+1)/2)]}'; }
ms() { local s; s=$(date +%s%N); env "$@" > /dev/null 2>&1; echo $((($(date +%s%N) - s) / 1000000)); }
make() { # name, sources...
  local t=$K/trees/$1; shift
  [[ -d $t ]] && return
  mkdir -p "$t"
  local i=0
  for s in "$@"; do i=$((i + 1)); cp -al "$s" "$t/t$i"; done
  printf '[tool.purba]\n' > "$t/pyproject.toml"
  { for i in $(seq -w 0 39); do printf 'def test_%s() -> None:\n    got = 1\n    assert got == 1\n\n\n' "$i"; done; } > "$t/test_t.py"
}
F=/tmp/claude-probe-type-gate-68dc11
make small "$F/src/flask"
make venv "$F/src/flask" "$F/venvs/flask"
make big /tmp/claude-1859/big/a /tmp/claude-1859/big/b
echo "load at start: $(cut -d' ' -f1-3 /proc/loadavg), $(nproc) cores, kernel $(uname -r)"
for t in small venv big; do
  cd "$K/trees/$t" || exit 1
  env PURBA_PROTO_CASES=1 "$B" test_t.py > /tmp/claude-1860-e96c82/raw/first-$t.txt 2>&1
  echo "$t: $(find . -type f | grep -v -e '/\.purba/' -e __pycache__ -e '/\.git/' | wc -l) files, 40 trivial tests, N=1 ($(tail -1 $K/raw/first-$t.txt))"
  off=() module=() each=()
  for i in 1 2 3 4 5; do
    off+=("$(ms PURBA_PROTO_CASES=1 "$B" test_t.py)")
    module+=("$(ms PURBA_PROTO_CASES=1 PURBA_PROTO_WALK=module "$B" test_t.py)")
    each+=("$(ms PURBA_PROTO_CASES=1 PURBA_PROTO_WALK=case "$B" test_t.py)")
  done
  printf '  no walk      %6s ms   (%s)\n' "$(printf '%s\n' "${off[@]}" | med)" "${off[*]}"
  printf '  walk module  %6s ms   (%s)\n' "$(printf '%s\n' "${module[@]}" | med)" "${module[*]}"
  printf '  walk case    %6s ms   (%s)\n' "$(printf '%s\n' "${each[@]}" | med)" "${each[*]}"
done
echo "load at end: $(cut -d' ' -f1-3 /proc/loadavg)"
```

</details>

<details><summary>Its output, 2026-12-28T19:17Z</summary>

```text
load at start: 0.90 4.48 4.66, 22 cores, kernel 7.3.9
small: 106 files, 40 trivial tests, N=1 (40 cases: 40 passed)
  no walk         122 ms   (130 124 122 118 116)
  walk module     120 ms   (123 115 120 123 112)
  walk case       131 ms   (123 120 135 131 137)
venv: 773 files, 40 trivial tests, N=1 (40 cases: 40 passed)
  no walk         120 ms   (124 119 123 120 113)
  walk module     120 ms   (120 118 125 123 120)
  walk case       180 ms   (172 189 169 181 180)
big: 59814 files, 40 trivial tests, N=1 (40 cases: 40 passed)
  no walk         243 ms   (247 248 240 243 243)
  walk module     652 ms   (663 645 648 652 657)
  walk case      8769 ms   (8668 8769 8810 8752 8814)
load at end: 1.24 4.02 4.49
```

</details>

<details><summary>The third tree, with the loop of <code>cost.sh</code> and 3 runs, 2026-12-28T19:19Z</summary>

```text
20017 files, 40 trivial tests, N=1, load 1.13
off 170 module 276 case 2569
off 159 module 284 case 2561
off 168 module 275 case 2608
```

</details>

<details><summary>The probe of <code>__pycache__</code>, and its output</summary>

```text
printf '[tool.purba]\n' > pyproject.toml; echo 'VALUE = 1' > helper.py
printf 'def test_a() -> None:\n    import helper\n\n    got = helper.VALUE\n    assert got == 1\n' > test_a.py
for i in 1 2; do find . -type f | sort > ../b; env -u PYTHONDONTWRITEBYTECODE PYTHONPATH=. purba test_a.py | tail -1
  find . -type f | sort | comm -13 ../b - | sed "s/^/   run $i left: /"; done

1 case: 1 passed
   run 1 left: ./__pycache__/helper.cpython-313.pyc
1 case: 1 passed
```

</details>

Assisted-by: Claude:claude-opus-5-6
