# purba says where it finds a module that a test fails to import

## Context and Problem Statement

[purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome) lets a tester add folders of the root to `sys.path`.
A tester whose import fails needs to know which folder to add.

| fact | source |
|---|---|
| the line of an import that fails is the same under each candidate of the prototype, and names neither a folder nor a change | [`README.md` L90 at `cc2adeea`](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-prototype/README.md) |
| on criterion 8, what the line tells, on seeds 1 and 5, the words that also name the table and the file scored 5.00 beside 4.00, for each rater | [`means.txt` L4-L6, L9 at `11f3dfec`](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-words-rating/means.txt), [`issuecomment-8117396563.md` L5-L6, L16, L19](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-words-rating/issuecomment-8117396563.md) |
| in the form that the second rating scored, the words follow Python's type and message on the line of the project error, after `; ` | [`OUTPUT.txt` L1 at `f97c3fc4`](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-line-fixes-rating/OUTPUT.txt) |
| in the second rating, both versions of the line scored 5.00 on seeds 1 and 5, for each rater | [`means.txt` L1, L4-L5 at `f97c3fc4`](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-line-fixes-rating/means.txt), [`issuecomment-8118808795.md` L16, L18, L20](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-line-fixes-rating/issuecomment-8118808795.md) |
| in a tree of 2000 folders, a run whose test module lacks a module takes 39.7 ms on `main`, and 50.5 ms with the search | [`cost.txt` L1-L2](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/missing-module-probe/cost.txt) |

## Considered Options

- **Python's line alone, as each candidate printed.** It names neither a folder nor a change.
- **The words A of the first rating, which name only the value and the key.** They scored lower than the words B on seeds 1 and 5, for each rater.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion

**purba says where it finds a module that a test fails to import.**
Python's line names neither a folder nor a change.

- **When Python finds no module that a test module imports, purba looks for that module in the root and in each folder of the root.** The import can sit in the test module, in a helper or in an `__init__.py`. Where purba finds no such module, the line holds Python's words alone.
- **The folder nearest to the root wins, and then the first by name.** So `src` wins over `build/lib`, and `lib` wins over `src`. The root shows as `.`.
- **purba looks for a file or a package with the name of the missing module.** A folder with no `__init__.py` is no match for the first part of the name, though Python would take it as a namespace package. The search does not enter:
  - a package, since `src/shop/yaml.py` is `shop.yaml` and not `yaml`;
  - a virtual environment, `node_modules`, and each folder whose name starts with a dot.
- **purba looks for a missing submodule only when Python found its top-level package as a folder with no `__init__.py`.** The package `shop` in `src` holds `cart.py`, and the folder `tests/shop/` holds no `__init__.py`. An `import shop.cart` in `tests/test_a.py` finds the folder `tests/shop/`. The line then says `found shop.cart in src`.
- **Where it finds the module, the words below follow Python's type and message, after `; `.** They say where, and what to add to `pythonpath`. They take the words B of the second rating. The first rating scored the words that also name the table and the file above those that name only the value and the key. [A load that raised names the top-level line where it stopped, and the frame that raised](a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md#decision-outcome) keeps the type and the message.

  ```text
  found <module> in <folder>: add "<folder>" to pythonpath under [tool.purba] of pyproject.toml
  ```

**Downside:**

- **The second rating did not tell `found mypkg in src` from `src/mypkg is in the root`.** Both versions got the top score for `src/mypkg` and for loguru, as [`issuecomment-8118808795.md` L16, L18, L36](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-line-fixes-rating/issuecomment-8118808795.md) say.
- **A module that a package lacks gets Python's words alone.** Where Python found a package `shop`, purba looks for no other `shop`.
- **An import that fails in the body of a test gets Python's line alone.** The test module loaded, so the test raised.
- **The search follows no symbolic link to a folder.** When `src` is a link to a folder outside the root, the tester reads Python's words alone.
- **The search reads each folder of the root until it finds the module.** It runs once for each test module that lacks one.
- **Of real projects, the ratings scored the line only on a port of loguru,** as [`issuecomment-8117396563.md` L43](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-words-rating/issuecomment-8117396563.md) and [`issuecomment-8118808795.md` L35](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-line-fixes-rating/issuecomment-8118808795.md) say.

## Confirmation

`mise run test:wheel` runs `tests/imports.bats`, which checks the line, and when Python's words stay alone.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives the search to assertion.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.
[Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846), [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849) and [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851) measured it.

## Evidence

- **[missing-module-probe](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/missing-module-probe/).** A script and what it printed: `cost.sh`, on a wheel of `4f00dbe8baec261e697e35a903ea5ebff9bed89c` and on one of `c47e2b56`. It ran on Linux with CPython 3.12.15, on 2026-12-31.
- **[import-answers](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.
- **[import-prototype](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-prototype/).** A file of the branch `proto/1846-import-names` at `cc2adeea`: its `proto/1846/README.md`.
- **[import-words-rating](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-words-rating/).** The agent's findings on [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849), as they read on 2026-12-27. It holds `proto/1849/ratings/means.txt` of the branch `proto/1849-import-words` at `11f3dfec`.
- **[import-line-fixes-rating](../evidence/purba-says-where-it-finds-a-module-that-a-test-fails-to-import/import-line-fixes-rating/).** The agent's findings on [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851), as they read on 2026-12-27. It holds `proto/1851/ratings/means.txt` of the branch `proto/1851-line-fixes` at `f97c3fc4`, and its `proto/1851/forms/B/s1/OUTPUT.txt` as `OUTPUT.txt`.
