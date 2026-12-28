## Spec

**When cases run one at a time, purba walks the tree after each case, and charges the case between two walks. The walk passes by a virtual environment, each `__pycache__` folder and `.purba/`.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1860#issuecomment-8161783424). Each purba line below is at `b1f01221`. No line of `crates/` changes. [purba walks the tree of the folder where the run starts, before and after each case](https://github.com/kalonji-tools/purba/issues/1789) builds the walk, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides when.

### 1. No new record

[A new question gets a new record](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/a-new-question-gets-a-new-record.md) only when no title on `main` answers it. The title of [the record of a stock's undo](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md) says that purba watches the tree, and its body says when purba walks.

### 2. Lines of records that change

| record | today | with this decision |
|---|---|---|
| [a stock's undo, L146](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L146) | purba walks the whole tree before and after each case; a file that a case made or changed is a breach | **When cases run one at a time, purba walks the tree of the folder where the run starts, before and after each case.** The walk records the path, the size and the time of the last change of each file. A file that the case made, changed or removed is a breach of the case. [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806) decides about cases side by side. |
| the same, after L146 | | a new item: **The walk after a case is also the walk before the next case, unless code of the tester ran between them.** Such code is the load of a module, the start or the stop of a `Shared` stock, or a run of an earlier case again. purba then walks once more, just before the next case. |
| the same, after that item | | a new item: **The walk passes by a virtual environment, each `__pycache__` folder and `.purba/`.** A virtual environment is a folder that holds `pyvenv.cfg`. The walk reads `.git/`. |
| [the same, L157](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L157) and [L168](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L168), the figure | walk, and record; a file made or changed | walk, unless the walk after the case before still holds; a file made, changed or removed |
| [the same, L180](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L180) | the case made or changed a file in the tree | the case made, changed or removed a file in the tree |
| [the same, L196](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L196) | purba walks the whole tree twice for each case, and once more after its last replay | **purba walks the tree after each case, and once more after its last replay.** A walk took 1.5 ms of a case in a tree of 773 files, and 213 ms in one of 59,814. The rest of the item stays, without its sentence on a built checkout. |
| the same, after [L197](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L197) | | two new items: **Nothing sees a file that a case writes in a virtual environment or in a `__pycache__` folder.** · **The walk charges a case with a file of `.git/` that a tool beside the run writes.** That is a judgement. |
| [the same, L30](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L30) | the last of the Considered Options | three new options after it: one walk around the module, with the time of each file's last change; a walk that enters a virtual environment; a charge for a file in `__pycache__` |
| [the same, L19](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L19) | the row ends with "purba walks the tree twice for each case" | those words go, and the facts of section 3 follow the table |
| [a replay runs to the end of its test, L88](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L88) | purba walks before the case, after the case's process, and after the last replay | **purba walks the tree after the case's process, and after the last replay.** The record of a stock's undo says which walk is the one before the case. The rest of the item stays, with "made, changed or removed". |
| [the same, L60](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L60), [L66](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L66) and [L77](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L77), the figure | walk 1; a file made or changed | walk 1, unless the walk after the case before still holds; a file made, changed or removed |
| [the same, L108](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L108) | purba walks the tree three times for a case with replays, and not twice | **purba walks the tree twice for a case with replays, and not once.** |

### 3. The facts that the person weighed

Each source is a part of [the answers](https://github.com/kalonji-tools/purba/issues/1860#issuecomment-8161783424).

| fact | source |
|---|---|
| in three batches of 150 runs, a file's last change named the test that wrote it 94, 140 and 120 times, nobody 55, 10 and 30 times, and the test before it once; the case between two walks was right each time | `second.py` |
| one walk around the module saw no change where one test made a file and a later one removed it; a walk after each case named both | `charge.py` |
| 40 trivial tests took 120 ms with no walk and 180 ms with a walk after each case in a tree of 773 files, and 243 ms and 8,769 ms in one of 59,814 | `cost.sh` |
| the same tests took 168 ms and 2,569 ms in a tree of 20,017 files, where a virtual environment holds 19,911 | `cost.sh` |
| a test that is the first to import a helper left a file in `__pycache__` in the first run, and nothing in the second | the probe of `__pycache__` |

### 4. What changes on the issues, after the merge

- [purba walks the tree of the folder where the run starts, before and after each case](https://github.com/kalonji-tools/purba/issues/1789) has no type, so its title and its body are rewritten to this decision.
- [The findings](https://github.com/kalonji-tools/purba/issues/1859#issuecomment-8126278775) and [the answer](https://github.com/kalonji-tools/purba/issues/1859#issuecomment-8126281873) of the prototype each get a line at the top. It says that "names the same cases" holds only for tests that sleep 100 ms, and links the answers. The line of that prototype on [the map](https://github.com/kalonji-tools/purba/issues/1776) gets the same correction.

**Disclosed:**

- **D7 of the answers is narrower here.** It says that purba walks once between two cases. A module's load can write a file between them, and one walk would charge the next case with it. So purba walks again where code of the tester ran.
- **So no case gets the files that the start of a `Shared` stock leaves in the tree.** [The record of that stock, L63-L64](https://github.com/kalonji-tools/purba/blob/b1f01221/docs/decisions/the-cases-of-a-run-can-share-one-stock.md?plain=1#L63-L64) says that `start` can build files, and names no tree. A file that its server writes while a case runs is still charged to that case.
- **The line of a removed file has no words yet.** `file-left-in-tree` names a file that stays. A blind rating picks the words before the build.
- **The record names no field of `stat` for the time of the last change.** The build picks `mtime` or `ctime`.
- **No build passes by a virtual environment.** The answers time the same checkout without one instead.
- **A tree with a large build in it stays slow.** The 213 ms of a case is such a tree.
- **The change adds no term to `CONTEXT.md`.**

Assisted-by: Claude:claude-opus-5-6
