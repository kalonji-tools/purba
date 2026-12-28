> **One claim below is too wide.** "One walk around the module, with the time of the file's last change, names the cases that a walk after each case names" holds for this probe, whose tests sleep 50 ms or 100 ms. In shorter tests, one case at a time, the time of the last change fell in no test in 10 to 55 of 150 runs, and once in a test that wrote nothing ([the answers](https://github.com/kalonji-tools/purba/issues/1860#issuecomment-8161783424)).

## Findings of the prototype

The branch is [`proto/1859-walk-side-by-side` at `017c19cb`](https://github.com/kalonji-tools/purba/tree/017c19cb/proto/1859). Its [README](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/README.md) lists each commit, the knobs and how to run each probe.

The prototype builds on [the joint prototype](https://github.com/kalonji-tools/purba/issues/1812#issuecomment-8089245929) at `e169c440`, in one timebox of one hour, and drops its run-again candidate. Each case logs when it starts and ends, an audit hook in the zygote logs each path that a case opens to write, and each walk prints whom each candidate charges. It turns no charge into a project error, so the outcomes stay those of the tests. Each probe ran on the wheel of `cb90301e`, with CPython 3.13.13, on Linux with 22 cores.

### Whom each candidate charges

[`scenarios.txt`](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt) holds 3 runs of each scenario at N=1, N=4 and N=16, with a walk after each case that purba reads. At N=4:

| scenario | each case then | the line of the run | the line, with a hint | the line, with a charge |
|---|---|---|---|---|
| ① a test appends a row with `open(…, "a")` ([L28-L36](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L28-L36)) | the writer and 3 quiet tests | names those 4, charges nobody | names the writer | the writer |
| ② a test opens the file with `"a"` and writes nothing; another appends from a child process ([L109-L117](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L109-L117)) | both, and 2 quiet tests | names those 4, charges nobody | names the opener | the opener, who wrote nothing |
| ③ a test writes a SQLite file ([L190-L198](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L190-L198)) | the writer and 3 quiet tests | names those 4, charges nobody | names nobody | nobody |
| ④ a test appends from a child process ([L271-L297](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L271-L297)) | the writer and 3, 3 and 1 quiet tests | names the same, charges nobody | names nobody | nobody |
| ⑤ two tests append to one file ([L373-L381](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L373-L381)) | both, and 2 quiet tests | names those 4, charges nobody | names both | both |
| ⑦ a process outside purba writes a file ([L454-L480](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L454-L480)) | 4, 4 and 3 quiet tests | names the same, charges nobody | names nobody | nobody |

- **No candidate changes the state that a run leaves.** The file of ① holds 1 row and that of ⑤ 2 rows at each N, as at N=1.
- **The line, with a charge, charges a test that wrote nothing in ②, at each N, N=1 too** ([L82-L90](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L82-L90)). The hook sees when a case opens a file, and not when the file changes. At N=1, the opener ran before the change.
- **Counting only the openers whose case ran at the file's last change fixes ② and ⑤ at N=1, and not ② at N>1.** At N=1, ② then charges nobody, and the second change of ⑤ charges only the second writer ([L325-L340](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L325-L340)). At N=4 and N=16, the opener of ② still ran at that time.
- **Each case then names other cases from run to run.** For ④ at N=4, it named 4, 4 and 2 cases. For ⑦, it charged quiet tests at each N, also 1 at N=1 ([L427-L453](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L427-L453)), as [the record of a stock's undo, L182](https://github.com/kalonji-tools/purba/blob/3876f8b2/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L182) says.
- ⑥, a test that a suppression of `file-left-in-tree` sits above, is not built: the base has no check of that name, so no suppression of it parses.

### Which cases the line names

- **One walk around the module, with the time of the file's last change, names the cases that a walk after each case names.** For ① at N=4, both name the writer and 3 quiet tests ([L28-L36](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L28-L36), [L517-L525](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L517-L525)).
- Without that time, one walk around the module names each of the 8 cases ([L517-L525](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/scenarios.txt#L517-L525)).

### What the hook sees

[`events.txt`](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/events.txt) at N=1 and N=4:

- `open` for `open(…, "a")`, `os.open` with `O_WRONLY`, the copy of `shutil.copy` and `pathlib.Path.write_text`; `os.rename` for `os.rename` and `os.replace`; `shutil.copyfile` and `os.chmod` for `shutil.copy`; `os.remove`.
- It sees the write of an `async def` case.
- It sees the write of a replay. The replay ran the test's write again, so the file held 2 rows at N=1 and N=4 ([L24-L26](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/events.txt#L24-L26)).
- A write by `sqlite3` or by a child process gives no line of the hook (③ and ④ above).

### What each costs

[`cost.txt`](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/cost.txt) gives the median of runs that alternate, with the load of the machine at 5.72 at the start and 3.69 at the end ([L1](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/cost.txt#L1), [L11](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/cost.txt#L11)).

- **The hook costs little on trivial tests.** 960 trivial tests took 2,083 ms without the hook and 2,118 ms with it at N=1, and 587 ms and 596 ms at N=4 ([L2-L6](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/cost.txt#L2-L6)). The five runs of each pair overlap.
- **A walk after each case costs most of a run on a large tree.** In a tree of 59,816 files, two hard-linked copies of a purba checkout with its build, 40 trivial tests at N=4 took 179 ms with no walk, 572 ms with one walk around the module, and 8,224 ms with a walk after each case ([L7-L10](https://github.com/kalonji-tools/purba/blob/017c19cb/proto/1859/raw/cost.txt#L7-L10)). Each walk took about 200 ms, and a walk after each case made the run 46 times as long.
- A first run of this probe, with the load at 30 from another build, gave 12 s to 14 s for a run that takes about 2 s, and is not kept.

### What the prototype does not show

- A walk at a case's start and at its end, as the record of a stock's undo says; this walk runs once after each case that purba reads.
- macOS, and a write by C code other than `sqlite3`.
- The words of each line, which a blind rating picks.
