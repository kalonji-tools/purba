## The answers of the grilling

The person answered five rounds on 2026-12-26 and 2026-12-27, with "agree" or "yes" to each. Round 0 set no expectations, and asked for research first. [How do test runners put a test module and the modules beside it on `sys.path`, what name do they give a module in a package, and what has each rule cost them?](https://github.com/kalonji-tools/purba/issues/1844#issuecomment-8109544821) answered it. Round 1 decided D1 and the dial of D2, and asked for a prototype. [Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846#issuecomment-8110154523) built it. Round 2 decided D3 and D4, and round 3 decided D5 and asked for a rating of the words. [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849#issuecomment-8117399052) rated them. Round 4 picked the key, corrected D4, decided D7, and asked for a rating of three fixes to the words. [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851#issuecomment-8118811422) rated them, and round 5 took the fixed words.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | A test module in a folder with no `__init__.py` is named after its file, and its folder goes first on `sys.path`. A test module in a folder with `__init__.py` gets its dotted name from the base folder down, and the base folder goes first. The base folder is the first folder above the module that holds no `__init__.py`. | the file's name, and nothing on `sys.path`, as `main` does: S1, S3, S5, S6p, S7, S10, S11 and S14 fail; the file's name, and its own folder first: S3 and S6p fail; the dotted name from the root, and the root first: S1, S5, S11 and S14 fail | the record of this issue, and the record of a loaded module |
| D2 | `pythonpath` under `[tool.purba]` lists folders of the root, which go on `sys.path` after the folder of D1. It holds none by default. | the key `import-roots`: 3.33 beside 4.33 on "what the key tells"; no setting: a `src/` layout and code at the root that is not installed then fail | the record, and the record of configuration |
| D3 | purba refuses a test module when a file or a package in the folder of D1, or in a folder of `pythonpath`, hides a standard module or an installed one. A module hides another when Python's finder, with purba's folders first, picks a file other than the one it picks without them. The refusal is a project error, under `hides-a-module`. | allow it, as pytest does: under D1, `tests/calendar.py` breaks `http.cookiejar`; refuse the standard modules only: an installed module stays hidden | the record |
| D4 | A folder of `pythonpath` that does not exist is a project error of `pyproject.toml`, and purba exits 4 before any module runs. | an invocation error with exit 3, which round 2 picked on a false premise: a key in a file gives a project error; a project error for each module, as the prototype printed: the same line for each module | the record |
| D5 | When the import of a test module fails because a module is missing, purba looks for that module in the root and in each folder of the root. Where it finds the module, the line says where, and what to add to `pythonpath`. Where it finds none, the line is Python's line alone. | Python's line alone, as each candidate printed: it names neither a folder nor a change | the record |
| D6 | The words are those of B in the second rating: `found <module> in <folder>: add "<folder>" to pythonpath under [tool.purba] of pyproject.toml`, and `pythonpath under [tool.purba] names <folder>, which is no folder of the root; the nearest is <name>`. A file that hides a module takes the words of B in the first rating: `<file> hides the standard module <name>: rename <file>`. | the words A of the first rating, which name only the value and the key: one point lower on each seed and for each rater; the words of the second rating's A, which name no near folder: 4.00 beside 5.00 | the record |
| D7 | A test names what it imports from beside it with its `import` line, and nowhere else. | a second list of the modules beside a test, in `pyproject.toml`: it breaks D1, and names one module in two places | the record |
| D8 | This issue closes through a pull request of its records, as [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693) does. | | this issue |

### What each candidate gave

From [the prototype's `README.md` L62-L82](https://github.com/kalonji-tools/purba/blob/cc2adeea/proto/1846/README.md?plain=1#L62-L82), on a wheel of `47a65b2c`, on CPython 3.12.14 and 3.14.4, which gave the same summary. ✓ is each case passed, ✗ none passed, and ½ some passed. `package` is D1.

| scenario | `main` | `folder` | `package` | `root` |
|---|---|---|---|---|
| S1 a helper beside a test | ✗ blocked | ✓ | ✓ | ✗ blocked |
| S3 `from . import helper` in a package | ✗ blocked | ✗ blocked | ✓ | ✓ |
| S5 two folders, each with `helper.py` | ✗ blocked | ✓ | ✓ | ✗ blocked |
| S6p two test modules of one name in two packages | ✗ failed | ✗ failed | ✓ | ✓ |
| S7 a `multiprocessing` child under `spawn` and `forkserver` | ✗ raised | ✓ | ✓ | ✓ |
| S8 `tests/calendar.py` beside a test that calls `http.cookiejar` | ✓ | ✗ raised | ✗ raised | ✓ |
| S10 a decoy of the test module on `PYTHONPATH` | ✗ failed | ✓ | ✓ | ✓ |
| S11 a helper that the test imports in its body | ✗ raised | ✓ | ✓ | ✗ raised |
| S14 a stock in `tests/stocks.py` | ✗ blocked | ✓ | ✓ | ✗ blocked |
| S4 a `src/` layout, with `src` as a folder of the dial | ✓ | ✓ | ✓ | ✓ |

`test:wheel` passes 557 of 557 tests under `package` ([L94](https://github.com/kalonji-tools/purba/blob/cc2adeea/proto/1846/README.md?plain=1#L94)). A run of one trivial test in a package takes 37 to 39 ms under each mode ([L100](https://github.com/kalonji-tools/purba/blob/cc2adeea/proto/1846/README.md?plain=1#L100)).

### What the raters scored

Criterion 8, "what the line tells", and criterion 9, "what the key tells", the mean of three raters.

[The first rating](https://github.com/kalonji-tools/purba/issues/1849#issuecomment-8117396563), where A names the value and the key `import-roots`, and B also names the table and the file, with the key `pythonpath`:

| seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| criterion 8, 1. `src/mypkg`, not installed | 2.00 | 2.00 | 4.00 | 5.00 |
| criterion 8, 2. `tests/calendar.py` beside a test that uses `http.cookiejar` | no fault | no fault | 4.00 | 5.00 |
| criterion 8, 3. the setting names `scr`, a typo for `src` | 1.00 | no counterpart | 3.00 | 4.00 |
| criterion 8, 5. loguru in a flat layout, not installed | 2.00 | no fault | 4.00 | 5.00 |
| criterion 9, 4. the key | 4.33 | no counterpart | 3.33 | 4.33 |

[The second rating](https://github.com/kalonji-tools/purba/issues/1851#issuecomment-8118808795), where A is the first rating's B, and B adds `found <module> in <folder>`, `under [tool.purba]` and the nearest folder:

| seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. `src/mypkg`, not installed | 2.00 | 2.00 | 5.00 | 5.00 |
| 3. `pythonpath = ["scr"]`, a typo for `src` | 1.00 | no counterpart | 4.00 | 5.00 |
| 5. loguru in a flat layout, not installed | 2.00 | no fault | 5.00 | 5.00 |
