## Spec

**Side by side, purba charges no case with a changed file.** A line of the run names the file and the cases that ran at its last change, and sends the tester to a run with one case at a time, where the walk names the case. The person decided it in six rounds, on 2026-12-27 and 2026-12-28. Each purba line below is at `c565c0bb`. No line of `crates/` changes. [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds the walk.

### 1. A new record

[The record of a stock's undo, L156](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L156) leaves this question open by its link to this issue, and no title on `main` answers it. The title: **Side by side, purba charges no case with a changed file**. The area is execution, and the reach is `crates/**` and `tests/**`.

Its Decision Outcome:

> **Side by side, purba charges no case with a changed file.**
> The time of a file's last change names the cases that ran then, and cannot tell which of them wrote the file.
> With one case at a time, the walk names the case, so the line sends the tester there.
> No build lands on today's execution.
>
> - **purba walks the tree before the first of the cases that run side by side starts, and after the last of them ends.** Each file that was made, changed or removed between the two walks is a project error of the module.
> - **The line names the file, and the cases that ran at its last change, in the order of the tests:**
>
>   ```text
>   test_append.py project error: [file-changed-in-tree] written.txt changed while test_quiet_4, test_quiet_5, test_quiet_6, test_writer ran: put it back, then run with --cases-at-once 1 to see which test changed it
>   test_make.py project error: [file-changed-in-tree] prices.json was made while test_quiet_4, test_quiet_5, test_quiet_6, test_price ran: delete it, then run with --cases-at-once 1 to see which test made it
>   test_remove.py project error: [file-changed-in-tree] kept.txt was removed: put it back, then run with --cases-at-once 1 to see which test removed it
>   ```
>
>   The person picked these words after two blind ratings.
> - **The line keeps this form when it names one case.** A case that ran alone only by chance is not charged.
> - **A removed file has no time of a last change, so its line names no case.**
> - **purba reads the start of a case from the clock that stamps the files, and compares it with the `ctime` of the file.** A start from another clock can come after the time of a file that the case then wrote. `shutil.copy2` and `os.utime` set the `mtime`, and not the `ctime`. A case ends when its last replay ends.
> - **purba walks before and after a case that it runs alone, and charges that case as when cases run one at a time.**
> - **A test that a suppression of `file-changed-in-tree` sits above runs alone,** so its suppression applies as when cases run one at a time.
>
> **Downside:**
>
> - **The tester runs a second time to learn which test changed the file.**
> - **A file that one case made and a later one removed gives no line.**
> - **The line can name cases when a process outside the run wrote the file.**
> - **A module whose tests each suppress the check saves nothing when the count rises.**
> - **The names of the cases carry no module of their own.** The line starts with the module.

Its Considered Options, each weighed in this issue or in the prototypes and ratings that it filed:

- **purba charges each case that ran while the file changed.** At 4 cases at once, it charged the writer and 3 tests that wrote nothing. For a write by a child process, the count of charged tests changed from run to run.
- **purba runs each charged case again, alone, between two walks.** On the prototype, the second run wrote the row again. The file held 2 rows at N=4 and 1 row at N=1.
- **purba charges the case that ran alone at the file's last change.** With the clocks of the prototype, that was the wrong case in 59 of 88 runs.
- **An audit hook names the cases that opened the file.** It names a case that opened the file and wrote nothing, and sees no write by `sqlite3` or by a child process.
- **A walk after each case.** It made a run of 40 trivial tests in a tree of 59,816 files 46 times as long, and still charges no single case.
- **The line says `run with --cases-at-once 1` and no more.** It reads as the cure.
- **The line does not say to put the file back.** The second run then names nobody when a test makes a file only if it is missing.
- **The line of a removed file names each case between the two walks.** It can name each case of a module.

### 2. The check gets another name

`file-changed-in-tree` replaces `file-left-in-tree`. A file that a case removed is not left. Each rater scored the new name 4 and the old one 3 ([the findings](https://github.com/kalonji-tools/purba/issues/1939#issuecomment-8163997920)). No line of `crates/` or `tests/` holds the old name.

| record | the change |
|---|---|
| [a stock's undo, L192](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L192) and [L213](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L213) | the name |
| [a replay runs to the end of its test, L88](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L88) | the name, twice |
| [a suppression is an outcome, L56](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L56) | the name |
| [a case's temporary directory, L65](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md?plain=1#L65) | the name |

### 3. Other lines of records that change

| record | today | with this decision |
|---|---|---|
| [a stock's undo, L156](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L156) | [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806) decides about cases side by side | The new record says what purba does with cases side by side. |
| [the same, L159](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L159) | purba names a file that a case left, and keeps the file | the item gains the words for a removed file, `[file-changed-in-tree] the case removed kept.txt`, which the person picked after a blind rating |
| the same, after [L213](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L213) | | a new Downside: **The line of a removed file says how to suppress the check, and not how to change the test.** |
| [cases of a module side by side, L55](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L55) | a link to this issue | a link to the new record |
| [a case that takes a stock runs alone, L25](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L25) | a file that changes while a case runs is the question of this issue | the new record holds it |

### 4. The facts that the person weighed

| fact | source |
|---|---|
| at N=4, the rule of each case that ran charged the writer and 3 quiet tests; for a write by a child process it named 4, 4 and 2 cases in three runs | [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1859#issuecomment-8126278775) |
| the audit hook named a test that opened the file and wrote nothing, and nobody for a write by `sqlite3` or by a child process | the same |
| in a tree of 59,816 files, 40 trivial tests at N=4 took 179 ms with no walk, 572 ms with one walk around the module and 8,224 ms with a walk after each case | the same |
| a run again of the charged cases wrote the row a second time: 2 rows at N=4, 1 row at N=1 | [the findings on cases side by side](https://github.com/kalonji-tools/purba/issues/1812#issuecomment-8089245929) |
| in 1,437 runs at N=4, with a start from the wall clock, a file's last change named the writer among the cases in 937, only other cases in 413 and nobody in 87; it named one case in 88, which was the wrong one in 59 | `beside.py`, below |
| in the same runs, with each start one tick earlier, it named the writer in 1,424 and only other cases in 13; it named one case in 6, each time the writer | `beside.py` |
| of 215,118 writes, none got a time from before a start that the file's clock gave; 151,476 got one from before the wall clock's start | `clock.py`, below |
| the line with the first step scored 4.00, 4.00, 3.33 and 4.00 on four seeds, "says why" 3.67, 3.67, 2.33 and 2.00, and pytest and oxitest 1.00 | [the second rating](https://github.com/kalonji-tools/purba/issues/1939#issuecomment-8164083665) |
| a second run, one case at a time, named the test in 2 of 6 cases, and in 6 of 6 once the folder was as before | the same |

### 5. After the merge

- [purba walks the tree once between two cases](https://github.com/kalonji-tools/purba/issues/1789) loses the first of its two open things, and gets the new name.
- This issue closes with a line on [the map](https://github.com/kalonji-tools/purba/issues/1776). [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) then waits for nothing.

**Disclosed:**

- **Round 4 changed two answers of round 2.** They charged the only case that ran at the last change, and named the cases that opened the file. The probe and the first rating are why. Round 2 also compared the `mtime`, and round 4 took the `ctime`.
- **A start from the file's clock is not built.** `clock.py` tried it in plain Python, on Linux 7.3.9 and ext4. Nothing ran on macOS. The record names no system call.
- **purba prints one line for each file.** A test that makes 500 files gives 500 lines. No round asked about it.
- **A `suppress-module[file-changed-in-tree]` makes each test of its module run alone.** It follows from the rule of a suppression above a test.
- **[A line of a breach starts with its test, L15](https://github.com/kalonji-tools/purba/blob/c565c0bb/docs/decisions/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md?plain=1#L15) keeps the old name.** The row cites a line at `59d7169b`, where the name was the old one.
- **No issue builds cases side by side yet,** so none builds this line.
- **The change adds no term to `CONTEXT.md`.**

<details><summary>The answers, round by round</summary>

| round | question | answer |
|---|---|---|
| 1, 2026-12-27 | Who gets the breach when several cases ran? | a prototype first, [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859) |
| 2, 2026-12-27 | the same, after the prototype | no case; a line of the run |
| 2 | How does purba see the change? | one walk around the cases, and the time of the file's last change |
| 3, 2026-12-27 | What is the line? | a project error |
| 3 | What of a test that suppresses the check? | it runs alone |
| 4, 2026-12-28 | Is the only case that ran at the last change charged? | no |
| 4 | What does the line tell? | the cases that ran, and the run that names the test; not the cases that opened the file |
| 4 | What of a removed file? | its line names no case |
| 5 and 6, 2026-12-28 | Which words, and which name? | those of [the rating](https://github.com/kalonji-tools/purba/issues/1939#issuecomment-8164083665) |

</details>

<details><summary><code>beside.py</code>: whom a file's last change names at N=4</summary>

```python
"""beside.py PURBA SECONDS: N=4. One test of 16 appends to a file. Whom does the file's last change name?

"wall clock" compares it with each case's start and end. "one tick earlier" moves each start back by one tick
of the file clock, the earliest time that a write in that case can get. PURBA is the prototype of #1859 at cb90301e.
"""
import collections, os, pathlib, random, shutil, subprocess, sys, tempfile, threading, time

purba, seconds = sys.argv[1], float(sys.argv[2])
TICK = int(time.clock_getres(5) * 1e9)
SHAPES = {"trivial": lambda r: 0, "0 to 10 ms": lambda r: r.uniform(0, 0.010), "one long, the rest trivial": None}
count, lock = collections.defaultdict(collections.Counter), threading.Lock()


def once(shape, seed):
    r = random.Random(seed)
    writer = r.randrange(16)
    naps = [0.03 if i == 0 else 0 for i in range(16)] if SHAPES[shape] is None else [SHAPES[shape](r) for _ in range(16)]
    work = pathlib.Path(tempfile.mkdtemp(dir="/tmp/claude-1806-e96c82"))
    times = work.with_suffix(".tsv")
    try:
        (work / "pyproject.toml").write_text("[tool.purba]\n")
        (work / "f").write_text("x")
        os.utime(work / "f", (10**9, 10**9))
        (work / "test_a.py").write_text("import time\n\n" + "\n\n".join(
            f"def test_{i}():\n" + ('    with open("f", "a") as file:\n        file.write("y")\n' if i == writer else "")
            + f"    time.sleep({naps[i]})\n    got = 1\n    assert got == 1\n" for i in range(16)))
        env = os.environ | {"PURBA_PROTO_CASES": "4", "PURBA_PROTO_TIMES": str(times)}
        done = subprocess.run([purba, "test_a.py"], cwd=work, env=env, capture_output=True, text=True, timeout=20)
        at, cases = (work / "f").stat().st_mtime_ns, {}
        for line in times.read_text().splitlines():
            pid, what, ns, *label = line.split("\t")
            if what == "start":
                cases[pid] = [label[0].split("::")[-1], int(ns), None]
            else:
                cases[pid][2] = int(ns)
        good = "16 passed" in done.stdout and len(cases) == 16 and all(c[2] for c in cases.values())
        with lock:
            count[shape]["runs" if good else "BAD RUN"] += 1
            for how, back in (("wall clock", 0), ("one tick earlier", TICK)) if good else ():
                who = [n for n, s, e in cases.values() if s - back <= at <= e]
                right = f"test_{writer}" in who
                kind = "nobody" if not who else ("one case, " if len(who) == 1 else "several, ") + ("the writer" if right and len(who) == 1 else "with the writer" if right else "WITHOUT the writer")
                count[shape][f"{how}: {kind}"] += 1
                count[shape][f"{how}: named in all"] += len(who)
    finally:
        shutil.rmtree(work, ignore_errors=True)
        times.unlink(missing_ok=True)


end = time.monotonic() + seconds
def loop(k):
    i = 0
    while time.monotonic() < end:
        once(list(SHAPES)[i % 3], k * 100_000 + i)
        i += 1
threads = [threading.Thread(target=loop, args=(k,)) for k in range(3)]
[t.start() for t in threads]; [t.join() for t in threads]
print(f"N=4, 16 tests, 1 writer, file clock moves every {TICK / 1e6:.0f} ms, load {os.getloadavg()[0]:.1f}")
for shape in SHAPES:
    print(f"{shape}: {count[shape]['runs']} runs, {count[shape]['BAD RUN']} bad")
    for k in sorted(count[shape]):
        if ":" in k: print(f"   {k}: {count[shape][k]}")
```

</details>

<details><summary>Its output, 2026-12-28, on the wheel of <code>cb90301e</code>, CPython 3.13.13, Linux 7.3.9, 22 cores</summary>

```text
N=4, 16 tests, 1 writer, file clock moves every 1 ms, load 7.1
trivial: 480 runs, 0 bad
   one tick earlier: named in all: 1869
   one tick earlier: one case, the writer: 5
   one tick earlier: several, WITHOUT the writer: 5
   one tick earlier: several, with the writer: 470
   wall clock: named in all: 1245
   wall clock: nobody: 39
   wall clock: one case, WITHOUT the writer: 36
   wall clock: one case, the writer: 16
   wall clock: several, WITHOUT the writer: 103
   wall clock: several, with the writer: 286
0 to 10 ms: 479 runs, 0 bad
   one tick earlier: named in all: 1868
   one tick earlier: one case, the writer: 1
   one tick earlier: several, WITHOUT the writer: 4
   one tick earlier: several, with the writer: 474
   wall clock: named in all: 1481
   wall clock: nobody: 27
   wall clock: one case, WITHOUT the writer: 7
   wall clock: one case, the writer: 7
   wall clock: several, WITHOUT the writer: 126
   wall clock: several, with the writer: 312
one long, the rest trivial: 478 runs, 0 bad
   one tick earlier: named in all: 1903
   one tick earlier: several, WITHOUT the writer: 4
   one tick earlier: several, with the writer: 474
   wall clock: named in all: 1403
   wall clock: nobody: 21
   wall clock: one case, WITHOUT the writer: 16
   wall clock: one case, the writer: 6
   wall clock: several, WITHOUT the writer: 125
   wall clock: several, with the writer: 310
```

</details>

<details><summary><code>clock.py</code>: is a file's time ever before the start of the writer?</summary>

```python
"""clock.py SECONDS: four processes append to one file, as four cases at once. Is a file's time ever before the writer's start?

The start is read three ways just before the write: the wall clock, the wall clock less one tick, the file clock (clock 5 of Linux).
"""
import os, sys, tempfile, time

tick, stop = int(time.clock_getres(5) * 1e9), time.monotonic() + float(sys.argv[1])
folder = tempfile.mkdtemp(dir="/tmp/claude-1806-e96c82")
pipes = []
for k in range(4):
    r, w = os.pipe()
    if os.fork() == 0:
        n = wall = back = file = late = end = 0
        path = f"{folder}/f{k}"
        while time.monotonic() < stop:
            coarse, start = time.clock_gettime_ns(5), time.time_ns()
            with open(path, "a") as f:
                f.write("y")
            if n % 3 == 0: os.stat(path)
            done, st = time.time_ns(), os.stat(path)
            n += 1
            wall += st.st_mtime_ns < start; back += st.st_mtime_ns < start - tick; file += min(st.st_mtime_ns, st.st_ctime_ns) < coarse
            end += max(st.st_mtime_ns, st.st_ctime_ns) > done; late = max(late, start - st.st_mtime_ns)
            time.sleep(0.0003)
        os.write(w, f"{n} {wall} {back} {file} {end} {late}".encode()); os._exit(0)
    os.close(w); pipes.append(r)
rows = [list(map(int, os.read(r, 200).split())) for r in pipes]
for _ in pipes: os.wait()
n, wall, back, file, end = (sum(r[i] for r in rows) for i in range(5))
print(f"{n} writes, load {os.getloadavg()[0]:.1f}; the file's time is before the start by: wall clock {wall}, less one tick {back}, file clock {file}; after the end {end}; the farthest before {max(r[5] for r in rows) / 1e6:.2f} ms")
for k in range(4): os.unlink(f"{folder}/f{k}")
os.rmdir(folder)
```

</details>

<details><summary>Its output, 2026-12-28, CPython 3.13.13</summary>

```text
215118 writes, load 2.9; the file's time is before the start by: wall clock 151476, less one tick 4, file clock 0; after the end 0; the farthest before 1.52 ms
```

</details>

Assisted-by: Claude:claude-opus-5-6
