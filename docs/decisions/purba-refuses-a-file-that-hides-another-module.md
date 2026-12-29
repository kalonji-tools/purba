# purba refuses a file that hides another module

## Context and Problem Statement

Two records put folders on `sys.path`: [purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) and [purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome).
`folder` and `package` name two candidates of the prototype, in [`README.md` L9-L14 at `cc2adeea`](../evidence/purba-refuses-a-file-that-hides-another-module/import-prototype/README.md).

| fact | source |
|---|---|
| under `folder` and `package`, `tests/calendar.py` breaks `http.cookiejar` | [`README.md` L73, L86 at `cc2adeea`](../evidence/purba-refuses-a-file-that-hides-another-module/import-prototype/README.md) |
| on criterion 8, what the line tells, the words B of the line of `tests/calendar.py` scored 5.00 beside 4.00, for each rater; only the words B give an action | [`means.txt` L7 at `11f3dfec`](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/means.txt), [`issuecomment-8117396563.md` L6, L17, L28](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md) |
| under pytest, `calendar` first loads under `importlib.metadata`, through `email.message`, `email.utils` and `email._parseaddr` | [`probe.out` L1-L35 at `f97c3fc4`](../evidence/purba-refuses-a-file-that-hides-another-module/import-line-fixes-rating/probe.out), [`probe.sh` at `f97c3fc4`](../evidence/purba-refuses-a-file-that-hides-another-module/import-line-fixes-rating/probe.sh) |

## Considered Options

- **Allow a file that hides a module, as pytest does.** With the test's folder first on `sys.path`, `tests/calendar.py` breaks `http.cookiejar`.
- **Refuse a file that hides a standard module, and no other.** An installed module stays hidden.
- **The words A of the first rating, which give no action.** They scored lower than the words B on the line of `tests/calendar.py`, for each rater.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion, execution

**purba refuses a file that hides another module.**
With the test's folder first on `sys.path`, `tests/calendar.py` breaks `http.cookiejar`.
No build lands on today's execution.

- **purba refuses a test module when a file or a package hides a standard module or an installed one.** The file or the package is in the base folder, or in a folder of `pythonpath`. A module hides another when Python's finder, with purba's folders first, picks a file other than the one it picks without them. The refusal is a [project error](../../CONTEXT.md#project-error), under `hides-a-module`.

  So a module in an editable install of the same folder hides nothing. A folder with no `__init__.py` hides no package, since Python's finder prefers a module or a package in a later folder, as [PEP 420, L172-L180 at `e003f7d7`](https://github.com/python/peps/blob/e003f7d714e00bf9432f4caffe9b7f8e3a69282d/peps/pep-0420.rst?plain=1#L172-L180) says. No build of the check exists, so its cost is unmeasured.

  `hides-a-module` has no tier, as a project error that no strict check gives, in [a suppression is an outcome and not a switch, L51 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L51). `process-left-alive` sits in the [practice tier](../../CONTEXT.md#practice-tier), where a suppression with a reason turns it into a warning, in [the record of a child left alive, L57 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L57). A hidden module changes what the test imports, so no suppression fits. That is a judgement.
- **The line takes the words below.** It takes the words B of the first rating, which scored higher than the words A on the line of `tests/calendar.py`.

  ```text
  <file> hides the standard module <name>: rename <file>
  ```

**Downside:**

- **pytest 9.2.0 and oxitest 4.0.0 pass a `tests/calendar.py` beside a test that uses `http.cookiejar`,** as [`issuecomment-8117396563.md` L17, L35](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md) say. purba refuses it. pytest passes because its import of `importlib.metadata` loads the standard `calendar` first.
- **purba does not spare the test's own package.** When a dependency installs a top-level `tests`, purba refuses the tester's `tests/`. No probe ran it, so this is a judgement.
- **The line of an installed module that a file hides, `hides the installed module <name>`, had no blind rating.** The first rating scored the line of a standard module alone, on seed 2 in [`issuecomment-8117396563.md` L17](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md).
- **No run printed the line that the first rating scored,** as [`issuecomment-8117396563.md` L8](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md) says.

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives it to assertion.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.
[Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846), [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849) and [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851) measured it.

## Evidence

- **[import-answers](../evidence/purba-refuses-a-file-that-hides-another-module/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/purba-refuses-a-file-that-hides-another-module/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.
- **[import-prototype](../evidence/purba-refuses-a-file-that-hides-another-module/import-prototype/).** A file of the branch `proto/1846-import-names` at `cc2adeea`: its `proto/1846/README.md`.
- **[import-words-rating](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/).** The agent's findings on [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849), as they read on 2026-12-27. It holds `proto/1849/ratings/means.txt` of the branch `proto/1849-import-words` at `11f3dfec`.
- **[import-line-fixes-rating](../evidence/purba-refuses-a-file-that-hides-another-module/import-line-fixes-rating/).** Files of the branch `proto/1851-line-fixes` at `f97c3fc4`: its `proto/1851/probes/probe.sh` and `proto/1851/probes/probe.out` as `probe.sh` and `probe.out`.
