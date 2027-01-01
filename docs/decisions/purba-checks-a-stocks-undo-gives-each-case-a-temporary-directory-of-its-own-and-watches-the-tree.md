# purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree

## Context and Problem Statement

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), so a case gets a copy of each value in memory.
A file, a database or a socket is no copy, so each case reaches the same one.
No record says what the fixture of a [stock](../../CONTEXT.md#stock) owes purba, or what purba checks of a stock after a case.

| fact | source |
|---|---|
| a fork copies each value in memory for each case, and copies no file, database server or socket, so each case reaches the same one | [issue-692.md L22, L24](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-input-decision/issue-692.md) |
| no surveyed tool checks that an undo restored the content of a shared state; Go and JUnit fail the test that owned a temporary directory when they cannot delete it | [shared-state.md L21-L22 at 833a5b44](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/shared-state.md#answer) |
| by default, every surveyed runner names the test that read a leaked state, and not the test that wrote it | [shared-state.md L38 at 833a5b44](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/shared-state.md#answer) |
| two tools that hunt the test that leaks named an innocent test when the leak was a file that an earlier test left | [shared-state.md L41-L43 at 833a5b44](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/shared-state.md#answer) |
| no record on `main`, and no word of `CONTEXT.md`, names `Samples`, `Checkpoints`, `Fingerprints` or a fingerprint | [issuecomment-7599809382.md L67](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fingerprint-probe/issuecomment-7599809382.md) |
| after a case, the runner of the form prototype fails the case over a stock only when `restore` or `discard` raises | [run.py L2598-L2612 at a112c624](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/prototype-runner/run.py#L2598-L2612) |
| the patched runner of the form prototype refuses a `Checkpoints` stock with no `Fingerprints`, fails a case whose `restore` leaves the stock changed, blocks a later case on that stock, gives each case a `TMPDIR` of its own, fails a case whose `TMPDIR` it cannot remove, and fails a case that leaves a file in the tree | [issuecomment-7431417199.md L7, L9-L11, L13-L15](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/runner-cost-prototype/issuecomment-7431417199.md) |
| the runner at `a112c624` leaves four database files and a locked folder in the `TMPDIR` of the run | [README.md L66 at 88626b73](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/undo-tmpdir-tree-probes/README.md) |
| a walk of a tree of 1,214 files takes 6.5 ms; a walk of a purba checkout with its build, 60,848 files, takes 269 ms to 387 ms in two measures | [README.md L55-L60 at 88626b73](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/undo-tmpdir-tree-probes/README.md) |
| a fingerprint of the bytes of a SQLite file differs after a `restore` that put back each row; a fingerprint of the rows holds, and costs 16 to 32 times more | [issuecomment-7431417199.md L27](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/runner-cost-prototype/issuecomment-7431417199.md) |
| with 5 as best, raters scored the lines of the prototype 5.00 on a shared file with an undo and 4.33 on two leaks, the lines of pytest 4.00 and 3.00, and the lines of oxitest 2.00 and 2.00 | [issuecomment-7436457590.md L3, L7-L10](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-input-lines-rating/issuecomment-7436457590.md), and [README.md L11 at b003f0d2](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/leak-lines-blind-rating/README.md#the-two-rows-that-rate-the-change) |
| each rater asked what changed in the stock, and which fixture wrote the file that a case left | [README.md L26-L29 at b003f0d2](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/leak-lines-blind-rating/README.md#the-two-rows-that-rate-the-change) |
| of the 13 fingerprints of the prototype, 9 return a sha256 hash, 1 returns the bytes of a file, 2 return a sorted list and 1 returns a dict; only the dict can name the key that changed | [issuecomment-7599809382.md L56-L63](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fingerprint-probe/issuecomment-7599809382.md), and [issuecomment-7437032417.md L1, L20](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-input-decision/issuecomment-7437032417.md) |
| purba's stub, `purba.pyi`, declares `skip_if` alone | [`purba.pyi` at `a8e13661`](https://github.com/kalonji-tools/purba/blob/a8e13661/purba.pyi) |
| no rating scored the rule that a raise of `inspect` ends the faults | [issuecomment-7772822250.md L34-L35](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-fault-post-pass/issuecomment-7772822250.md) |
| in three batches of 150 runs on Linux, the time of a file's last change fell in the test that wrote it 94, 140 and 120 times, in no test 55, 10 and 30 times, and in the test before it once; the case between two walks was the writer each time | [issuecomment-8161783424.md L37-L40](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-answers/issuecomment-8161783424.md) |
| a walk only before and after the cases of a module saw a file that one test made, and saw no change where a later test removed it; a walk after each case named both tests | [issuecomment-8162203209.md L43-L54](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/single-walk-probe/issuecomment-8162203209.md) |
| one case at a time, 40 trivial tests took 120 ms with no walk and 180 ms with a walk after each case in a tree of 773 files, and 243 ms and 8,769 ms in one of 59,814 files | [issuecomment-8161783424.md L51, L53](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-answers/issuecomment-8161783424.md) |
| in a tree of 20,017 files, where a virtual environment holds 19,911, the same tests took 168 ms with no walk, 276 ms with a walk only before and after the cases of the module, and 2,569 ms with a walk after each case | [issuecomment-8161783424.md L52](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-answers/issuecomment-8161783424.md) |
| the walk of these probes enters a virtual environment, and passes by `.git/`, `.purba/` and `__pycache__` | [issuecomment-8161783424.md L55, L64](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-answers/issuecomment-8161783424.md) |
| a test that is the first to import a helper left a file in `__pycache__` in the first run, and nothing in the second | [issuecomment-8161783424.md L59, L325](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-answers/issuecomment-8161783424.md) |
| `python -m venv` places a `pyvenv.cfg` in the virtual environment that it makes | [`Doc/library/venv.rst` L71-L72 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Doc/library/venv.rst?plain=1#L71-L72) |
| of the three lines of a directory that stays, the raters gave `way-out` 3.50, `the-case-left` 3.00 and `cannot-remove` 2.00, as the mean of four files | [means.txt L2-L21, from `means.sh` at `b8d944e9`](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/directory-lines-rating/means.txt#L2-L21), criterion 8 |
| the raters then gave `fix-in-the-act` 3.75 and `way-out` 2.92, as the mean of four files | [means-round-2.txt L2-L17, from `means.sh` at `b8d944e9`](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/directory-lines-rating/means-round-2.txt#L2-L17), criterion 8 |
| a write of the same bytes changes the `mtime` and the `ctime` of a file; a mode changed and put back, a hard link made and removed, a rename and back, and a `shutil.copy2` of the old file change its `ctime` alone | [fields.txt L3, L8-L11](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/file-times-probe/fields.txt) |
| with 5 as best, raters scored a line that says to put the folder right and then to use a temporary directory 4.00 to 4.67 on each of six files, and a line that names only the temporary directory 3.00 to 3.33 | [README.md L82-L83](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/README.md#the-scores-of-round-2) |
| a line that also offers to undo the change in the act got 2.33 to 3.33 on the five files where it made that offer | [README.md L70, L84](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/README.md#the-scores-of-round-2) |
| in the first round, each rater wrote the same bytes back in the act, and the same line came again | [README.md L55](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/README.md#the-scores-of-round-1) |

## Considered Options

- **purba trusts the undo of a stock, and a `Checkpoints` stock needs no `Fingerprints`.** A later case that reads the change fails. The line of that case names that case alone.
- **Nothing sees a file that a fixture with no stock leaves.** The file of `temp_db` stays in the shared `TMPDIR`. No line names the file.
- **purba walks the tree only before and after the cases of a module, and charges the case that ran at a file's last change.** In the tree of 20,017 files, the two walks took 3 ms for each case, where a walk after each case took 60 ms. Such a charge sometimes names no case, and sometimes a case that wrote nothing. It misses a file that one case makes and a later case removes.
- **The walk enters a virtual environment.** It sees a file that a case writes there. An environment can hold most files of the tree.
- **purba charges a case with a file in `__pycache__`.** The first run then has a breach that the second run has not.
- **`[temporary-directory-left] purba cannot remove the temporary directory of the case, <directory>: <path>: <why>`.** The line does not say that the case left the file.
- **`[temporary-directory-left] the case left <path> in its temporary directory <directory>, and purba cannot remove it: <why>; let the test make it removable before it ends`.** A line after the last assert is `[assert-before-expectation]`, so the change must come before the asserts.
- **The walk records the `ctime` of each file.** It sees each write, also one whose time the case sets back. It then charges a case that left the file as it was, such as one that made and removed a hard link to it.
- **The line offers to put the file back in the act of the test.** Each of three raters did so. The same line came again, because a write of the same bytes changes the `mtime`.
- **The line names only the temporary directory, as `the case made sales.csv: write it in a temporary directory`.** It does not say that the file stays, so the next run meets it.
- **For a file that the case removed, the line says `the case removed kept.txt`, and nothing of how to change the test.** Each of three raters missed it, in [issuecomment-8164083665.md L39](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/removed-file-line-rating/issuecomment-8164083665.md).

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/LANDSCAPE.md`

**Area:** fixtures

**purba checks the undo of a [stock](../../CONTEXT.md#stock), gives each [case](../../CONTEXT.md#case) a temporary directory of its own, and watches the tree where the run starts.**
Each breach after a case names that case, and not a later case.
No surveyed runner checks what an undo put back.
By default, each surveyed runner names the test that read the change.

```python
class UsersDb(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path: ...
    def checkpoint(self, value: Path, /) -> int: ...
    def restore(self, value: Path, mark: int, /) -> None: ...
    def fingerprint(self, value: Path, /) -> object: ...

def temp_db() -> Path:
    return Path(tempfile.mkstemp(suffix=".db")[1])  # in the case's own TMPDIR

def test_insert(db: Path = use(UsersDb)) -> None: ...
```

The stub of the bases:

```python
class Samples[T]:
    @abstractmethod
    def sample(self) -> T | Coroutine[Any, Any, T]: ...
    @abstractmethod
    def discard(self, value: T, /) -> None | Coroutine[Any, Any, None]: ...

class Checkpoints[T, M]:
    @abstractmethod
    def open(self) -> T | Coroutine[Any, Any, T]: ...
    @abstractmethod
    def checkpoint(self, value: T, /) -> M | Coroutine[Any, Any, M]: ...
    @abstractmethod
    def restore(self, value: T, mark: M, /) -> None | Coroutine[Any, Any, None]: ...

class Shared[T]:
    @abstractmethod
    def start(self) -> T: ...
    @abstractmethod
    def stop(self, value: T, /) -> None: ...

class Fingerprints[T]:
    @abstractmethod
    def fingerprint(self, value: T, /) -> object: ...
```

- **The kit builds each base in Rust, as `#[pyclass(subclass, generic, frozen)]` with no field.** A base that is not frozen holds a field, and Python refuses a class with two such bases: `multiple bases have instance lay-out conflict`. Each `#[new]` takes `*args` and `**kwargs`, so that a stock's `__init__` gets its inputs. One `abi3` wheel holds the bases for 3.12, 3.13 and 3.14. A free-threaded Python needs a wheel of its own, as for each piece. The probe of the bases shows each of these, in [issuecomment-7693185066.md L5, L48, L83, L85, L88, L90, L93, L95](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-bases-decision/issuecomment-7693185066.md), but ran the `#[new]` that takes `*args` only on 3.12.15 and 3.14.4.
- **The stub declares no `ABC`,** since no base holds one at run time.
- **A stock that lacks a method of its base is a [project error](../../CONTEXT.md#project-error) with no name and no bracket.** Execution refuses it before fixtures builds the first input of the case. PyO3 has no abstract method, so the kit checks each method by hand. Outside a run, the class of a stock is a plain class. The kit refuses to build a stock that lacks a method.
- **A stock may name another stock, or a fixture, through a `use(…)` in a parameter of its `__init__`.** Fixtures builds that input before the stock, and undoes the stock before that input. Execution refuses such a parameter with no default, and a cycle, as for the parameter of a fixture.
- **A value that a case sets for a parameter of a stock's `__init__`, also through a nested `use(…)`, is `stock-parameter-set`.** A key or a value by position in a stock's `use(…)` is `stock-parameter-set` wherever that `use(…)` sits. It sets the parameter for the whole case. Its line ends with `give each value a stock of its own, as a subclass of <stock>`, words that the person picked after a blind rating, in [issuecomment-7751349626.md L5, L15](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-parameter-set-rating/issuecomment-7751349626.md).
- **Execution refuses a `Checkpoints` or a `Shared` stock whose class its own name does not give in its file.** Such is a class that a function makes, and one that `type(…)` makes under another name. Another is one whose name the file later binds to another class. purba knows a stock by its file and by the name of its class. So a change to one of two such classes would block the cases of the other. Execution refuses no `Samples` stock for this, since a change to one blocks no later case.
- **Execution refuses a stock with a method that yields, and in a sync test one with an `async` method.** It refuses the stock before fixtures builds the first input of the case. It also refuses the case when a method gives a coroutine or an async generator in place of its value, as fixtures builds the stock. Where `discard`, `restore` or the fingerprint after `restore` gives one, its line is a project error beside the outcome. A fingerprint after `restore` that gives one leaves its stock unchecked, as one that raises does. Where a fingerprint before or after a reading gives one, its line takes the place of the outcome.

  In an async test, purba awaits an `async` method, as it awaits an async fixture. A sync test has no loop of purba's, as [the refusal of an async fixture](execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md#decision-outcome) says. The refusal of a method that yields holds in each test, since `discard` and `restore` undo the stock. [The cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) refuses an `async` method of a `Shared` stock in each test too.
- **Each refusal of a broken stock names each of its faults, where each sits, and what to change.** A stock that subclasses more than one, or none, of `Samples`, `Checkpoints` and `Shared` has that fault alone. Each other stock has its faults in this order: no `Fingerprints`, then a class that its name does not give. Then come each lacked method of its bases, and each method that yields or is `async`. A raise of `inspect` as it reads a method ends the faults. No rating scored that judgement.

  The faults join by `; `, as the faults of a case do. An `async` method is a fault in a sync test. One change of the test mends each such method, so the line names the first alone. For a `Shared` stock it is a fault in each test, and the line names each one.

  The line names the line of the stock's `class`, of an `async` method's `def`, or of a method's first `yield`. A rename names the line of the `def` that it renames. So a stock that spells `discard` as `discad` gives `App at tests/test_blog.py:22 lacks discard of Samples: rename discad at tests/test_blog.py:39 to discard`.

  A stock of two bases with a method of one base alone gets `drop <base>, as <stock> has no method of it`. Any other stock of two bases gets `drop one of them`. A stock of all three gets `drop two of them`, which no rater saw. A stock of none of the three gets `add Samples, Checkpoints or Shared`. A stock with no `Fingerprints` gets `add Fingerprints`, and also `and def fingerprint(self, value, /)` when the class has no `fingerprint`.

  A lacked method gets `rename <name> at <line> to <method>`. `<name>` is each function near the method among the functions of the class's own body, as [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) finds it. The search skips each function that has the name of a method of a base. Where it finds none, the way out is `add def` with the parameters of the lacked method.

  A method that yields and is no `sample`, `open` or `start` gets `make <method> a plain def`. The line tells a `sample` that yields to `return the value, and undo it in discard`. It tells an `open` that yields to `return the value, and undo it in restore`. The person picked these words, and each fault and its exact way out, after two blind ratings, in [issuecomment-7734639349.md L3, L17-L19](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-lines-rating/issuecomment-7734639349.md) and [issuecomment-7766127049.md L3, L34](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-fault-rating/issuecomment-7766127049.md).

  The line tells a `start` that yields to `return the value, and end it in stop`. A class that a function makes gets `is made by a function: write its class at the top of the file`. Any other class that its name does not give gets `is not what the name <stock> gives in its file: write its class at the top of the file, under a name of its own`. No rater saw these three.
- **The line of a method that gives a coroutine or an async generator names the line of its `def`, and what to change.** An `async` method gets this line too, and [the record of an async case](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) holds its rating. So in a sync test, purba prints `App.sample at tests/flaskr/test_blog.py:34 gave a coroutine, and test_blog is not async: make test_blog async`. In an async test, the line of a plain method ends with `gave a coroutine: make sample async, and await the coroutine`. The line of an `async def` ends with `gave a coroutine: await the coroutine in sample`. The fingerprint after `restore` says `gave a coroutine after restore`.

  The person picked the words of `sample` and `discard` after a blind rating, in [issuecomment-7751349626.md L5, L12-L13](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-parameter-set-rating/issuecomment-7751349626.md). No seed of that rating made another method give a coroutine. The words of `open`, `checkpoint`, `restore` and each fingerprint follow the words of those two.
- **A case that passes shows no stock.** A known failure, a tag and a suppression fit beside a stock. The bases add no kind of outcome, take no name that the tester invents, give a query no term, and reach no dial.

The first figure shows the bases of a stock, and when purba calls each method.

```mermaid
classDiagram
  direction LR
  class Stock["the fixture of a stock"]
  class Fingerprints {
    fingerprint(value) object
  }
  class Samples {
    sample() value
    discard(value)
  }
  class Checkpoints {
    open() value
    checkpoint(value) mark
    restore(value, mark)
  }
  class Shared {
    start() value
    stop(value)
  }
  Fingerprints <|-- Stock : always
  Samples <|-- Stock : one of the three
  Checkpoints <|-- Stock : one of the three
  Shared <|-- Stock : one of the three
  note for Fingerprints "taken as a Checkpoints stock opens, before and after each reading, and after restore, and before and after each case of a Shared stock"
  note for Samples "a new value for each case, discarded after it, not compared after it"
  note for Checkpoints "opened and marked before the case, restored after it, then compared"
  note for Shared "started once, compared after each case, stopped at the end of the run"
```

- **The fixture of a stock is a class that subclasses `Fingerprints`, and one of `Samples`, `Checkpoints` and `Shared`.** `Samples` gives a new value for each case, and discards the value after the case. `Checkpoints` marks the value before the case, and restores the value after the case. `Shared` starts one value for the cases of the run, and stops it at the end. `Fingerprints` reads what the stock holds.
- **purba takes the fingerprint of a `Checkpoints` stock as the case opens the stock, and again after `restore`.** Two fingerprints that differ are a breach of the case.
- **The breach names the case, where `restore` sits in the source, and the two fingerprints, as a failed `==` shows its two values.** Only the fingerprint can say what changed. The fingerprints sit under the line of the breach, each on a line of its own. `expected` is the fingerprint as the case opened the stock, and `reading` is the fingerprint after `restore`. The person picked this layout after a blind rating, in [issuecomment-7734639349.md L3, L8-L10](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-lines-rating/issuecomment-7734639349.md).
- **purba blocks a later case that takes the changed stock, directly, through the default of a fixture, or through another stock.** The line of the blocked case names the case that changed the stock, as [a blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) asks. A case that does not take that stock runs.
- **After the case, purba compares no fingerprint of a `Samples` stock, so a `Samples` stock blocks no case.** Each case gets a value of its own.
- **A case that changed a `Shared` stock blocks no later case, unless a new start gives another fingerprint.** [The cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says when purba takes its fingerprint, and whom the line of a late change names.
- **purba takes the fingerprint of each `Samples` and each `Checkpoints` stock before and after each reading.** The process that reads the expectation takes both. A reading in which a stock changed is a breach of its case, as two readings that differ are. After a reading that raises, purba takes none.

  The line is `<file>::<name> project error: [stock-changed-in-reading] the stock <stock> changed while purba read <expectation>; change it in the act, and assert the result`. The rows `before` and `after` under it show the two fingerprints. When two stocks changed in one reading, the line names the one that the case built first. The person picked these words after a blind rating, in [README.md L55 at 0c5cdd08](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/reading-lines-rating/README.md).

  After the first such breach, purba takes no fingerprint around a later reading of the case. It starts no later fork and no replay of the case. Each undo still runs, and each error of an undo still gets its own line.
- **Each case gets a temporary directory of its own.** `TMPDIR` and `tempfile` point to the directory. purba's own process makes it before the case, and removes it once the test's process ended. [purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) says which children end before that. A directory that purba cannot remove stays, and is a breach of its case.

  The line is `<file>::<name> project error: [temporary-directory-left] the case left <path> in its temporary directory <directory>, and purba cannot remove it: <why>; remove it in the act, or unlock its folder there`. When what stays is a folder that purba cannot list, the line ends in `unlock it there`.

  purba makes the directory in the first folder that takes one, of `TMPDIR`, `TEMP`, `TMP`, `/tmp` and `/var/tmp`. When none does, the case gets the project error `purba cannot make a temporary directory in <folder>: <why>`, which names the last one.
- **When cases run one at a time, purba walks the tree of the folder where the run starts, before and after each case.** The walk records the path, the size and the `mtime` of each file. A file that the case made, changed or removed is a breach of the case. [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) holds for cases side by side. After a second interrupt, purba does not walk the tree, as [an interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says.
- **The last walk after a case is also the walk before the next case, unless code of the tester ran between them.** Such code is the load of a module, or the start or the stop of a `Shared` stock. purba then walks once more, just before the next case. The `fingerprint` of a `Shared` stock does not count, because its purpose is to read. When a `fingerprint` writes a file, purba charges a case with that file.
- **What a load does charges no case, also where the process of the case loads the module.** That process waits for a walk after its load, before it goes on. purba then charges the case with no file that the load touched, because the end of the process can undo what the load did. When the load ends the process, purba charges no case.
- **The walk passes by a virtual environment, each `__pycache__` folder and `.purba/`.** A virtual environment is a folder that holds `pyvenv.cfg`. The walk reads `.git/`. It also reads the folder where the run starts, when that folder is itself a virtual environment.
- **The walk passes by the file that purba's own stdout or stderr goes to.** Otherwise `purba > out.txt` in the tree would charge the cases with purba's own lines.
- **The walk passes by a temporary directory that purba could not remove, until the module of its case ends.** That directory has a line of its own.
- **purba compares no file under a folder that one of the two walks passed by, or could not read.** Otherwise each file in a folder that a case locks, or makes a virtual environment, would look removed.
- **The walk follows no link.** A link is a file of its own.
- **purba names a file that a case left, and keeps the file.** The line lists the fixtures that the case took, as a hint. The cases after that case still run, because purba cannot tell which later case reads the file.
- **The line says how to put the folder right, and then how to change the test.** A case gets one line. It names at most three files of each kind, and then counts the rest, as `and 2 more`. The person picked these words on 2026-12-30, in the agent's session, so no link shows it. Two blind ratings came before, and [README.md L19-L92](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/README.md) holds their scores. No rater saw the words for several removed files.

  | the case | the words after `[file-changed-in-tree] the case` | for several files |
  |---|---|---|
  | made a file | `made sales.csv: delete it, then write it in a temporary directory` | `delete them, then write them` |
  | changed a file | `changed theme: put it back, then change a copy in a temporary directory` | `put them back, then change copies` |
  | removed a file | `removed old.txt: put it back, then remove a copy in a temporary directory` | `put them back, then remove copies` |
  | did two or three of these | `made done/a.txt, and removed inbox/a.txt: undo this, then do it in a temporary directory` | the same |

The second figure shows one case of `test_insert` in order.

```mermaid
sequenceDiagram
  participant purba
  participant tree as the tree where the run starts
  participant case as test_insert, one case
  participant db as UsersDb, the fixture of a Checkpoints stock
  purba->>tree: walk, unless the walk after the previous case still holds
  purba->>case: point TMPDIR and tempfile to a directory of its own
  purba->>db: open, take fingerprint 1, checkpoint
  case->>db: the act
  purba->>db: take a fingerprint before and after each reading
  Note right of db: a reading in which the stock changed is a breach
  purba->>db: restore, take fingerprint 2
  Note right of db: a fingerprint 2 that differs from 1 is a breach, and each later case that takes the stock is blocked
  purba->>case: remove the directory
  Note right of case: a directory that stays is a breach
  purba->>tree: walk again
  Note right of tree: a file made, changed or removed is a breach, and purba names and keeps each file that the case left
```

| a breach | the part that sees it | what the breach costs | its name |
|---|---|---|---|
| the fixture of a stock subclasses more than one, or none, of `Samples`, `Checkpoints` and `Shared` | execution, before the first input of the case builds | a project error of each test that takes the stock | none, and no bracket |
| the fixture of a stock subclasses no `Fingerprints` | execution, before the first input of the case builds | the same | `stock-without-fingerprints` |
| the stock lacks a method of its base | execution, before the first input of the case builds | the same | none, and no bracket |
| the name of the class of a `Checkpoints` or a `Shared` stock does not give that class in its file | execution, before the first input of the case builds | the same | none, and no bracket |
| a method of the stock yields, or is `async` in a sync test, or is an `async` one of a `Shared` stock | execution, before the first input of the case builds | a project error of the case | none, and no bracket |
| a `Samples` or a `Checkpoints` stock changed in a reading | execution | a project error in place of the outcome, as `readings-differ` is | `stock-changed-in-reading` |
| the fingerprint after `restore` differs from the fingerprint that purba took as the case opened the stock | fixtures | a project error of the case, which keeps its outcome | `stock-left-changed` |
| purba cannot remove the temporary directory of the case | execution | the same | `temporary-directory-left` |
| the case made, changed or removed a file in the tree | execution | the same | `file-changed-in-tree` |

[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) holds each other breach of a test.
[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds the kind of each breach, and the part that first sees it.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of each name.
[Fixtures undoes only a stock, even after a first interrupt](fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md#decision-outcome) holds what fixtures runs after a case, and after an interrupt.
[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds what a replay builds, undoes and checks.
[Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md#decision-outcome) holds what purba does when a method of a stock raises, and the order of the undo.

[The cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) holds each other breach of a `Shared` stock.

**Downside:**

- **purba sees a change to a stock outside the tree only as far as the stock's fingerprint reads.** A fingerprint that reads less than `restore` puts back lets a change through. A fingerprint of the bytes of a SQLite file differs after a `restore` that put back each row.
- **Where a fingerprint is a hash, the breach shows two strings of hex.** Only a fingerprint that a tester can read says what changed. Nobody measured the memory that such a fingerprint takes for each case.
- **The line of a stock that changed in a reading hides whether the expectation held.** It also hides each earlier breach that takes the place of the outcome. The run after the fix shows them.
- **purba charges a case when another process changes the stock while purba reads.** purba cannot tell which process changed it. The way out in the line does not help there.
- **A fingerprint that gives the live object hides each change that its `!=` does not see.** Both fingerprints are then one object.
- **Two fingerprints whose `!=` raises count as changed.** The line then says "changed" of a stock that may be the same.
- **A right test gets the breach when the fingerprint of its stock never repeats,** such as one that reads a clock.
- **A right test gets `[unexpected-warning]` when the fingerprint of its `Samples` stock gives a warning.**
- **A reading that raises gives no `[stock-changed-in-reading]`,** also when the stock changed in it.
- **A child that the test forks takes no fingerprint,** so a change in a reading of that child gives no line.
- **A case with `n` expectations takes `4n - 2` more fingerprints of each stock,** when it has no replay, no raise and no fault. In the probe of the cost, the 18 more of a case with five expectations took 11.6 ms for 1,000 rows of SQLite, in [cost.txt L7](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/reading-cost/cost.txt#L7). For a hash of 1 MB they took 14.9 ms, in [cost.txt L5](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/reading-cost/cost.txt#L5).
- **purba does not see a change to a server that no stock names, or a write outside the tree and outside the temporary directory.**
- **A case that gives its temporary directory another name leaves it.** No line says so, unless the new name is in the tree and the directory holds a file.
- **purba walks the tree after each case, once more after its last replay, and once more before a case that follows code of the tester.** When [each test loads its module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome), purba walks after the load of each replay, and after its end. Side by side, it walks only before the first case and after the last one. The walk is strict on purpose, as [purba is always strict](purba-is-always-strict.md#decision-outcome) allows. A later issue may relax the walk.
- **Each walk takes longer in a larger tree.** The table gives the median time of 40 trivial tests, one case at a time, as [cost.txt L2-L7](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-cost/cost.txt#L2-L7) holds each run. purba walks 41 times there.

  | files in the tree | with no walk | with 41 walks | about one walk |
  |---|---|---|---|
  | 800 | 554 ms | 594 ms | 1 ms |
  | 20,000 | 572 ms | 1,370 ms | 19 ms |
  | 60,000 | 711 ms | 3,570 ms | 70 ms |

- **With one case at a time, a walk charges a case with each file that changed in the tree while the case ran.** Another process can write a file in that time. So `purba | tee tee.txt` in the tree charges cases with `tee.txt`, as [probes.txt L97-L103](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-probes/probes.txt#L97-L103) shows.
- **Nothing sees a file that a case writes in a folder that the walk passes by.**
- **The walk does not see an empty folder, or a file behind a link to a folder outside the tree.**
- **The walk does not see a mode that a case changes, or a write of the same size whose `mtime` the case sets back.** A `shutil.copy2` of the old file sets it back too, and then the file is as it was.
- **With one case at a time, the walk charges a case with a file of `.git/` that a tool beside the run writes.** That is a judgement.
- **The walk charges a case with the file of a stock in the tree, when a correct `restore` writes that file.** The write changes the `mtime`. `put it back` is no way out there, because the stock already did it.
- **Where the process of a case loads the module, a case that changes a file of that load gets no line.** purba cannot tell that change from what the end of the process does.
- **There, an `atexit` function of the load can charge the case, when it changes a file that the load did not touch.** purba cannot tell it from one that the case registers, as [issuecomment-8238013153.md L58-L61](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/load-probe/issuecomment-8238013153.md) shows.
- **A suppression of `file-changed-in-tree` above the test is the tester's way past that charge.** A suppression that purba judges is unused in a run where no case of the test makes, changes or removes a file in the tree. It is then a project error.
- **Where an earlier run left the file, `put it back` is the wrong way out.** The tester deletes that file. purba cannot tell it from a file of the project. Each of three raters said so, in [README.md L91](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/README.md#the-scores-of-round-2).
- **`put it back, then …` has two readings.** The tester does it once by hand, or the test does it each time. Each of three raters saw both, in [README.md L92](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/README.md#the-scores-of-round-2).
- **The line of a file that a case left names the fixtures that the case took, and not the fixture that wrote the file.** Side by side, the line names no fixture.
- **A file that a case left stays, so a later case may read it.**
- **A later run does not know that a stock changed.** purba takes the first fingerprint of that run from the changed stock.
- **Where one test module drops a stock's module as it loads, and another keeps it, a change in one blocks no case of the other.** With the module gone from `sys.modules`, purba finds no file for the class in the first, so it takes the one stock for two. Where both drop theirs, a change to one stock still blocks the cases of another with the same class name and module name.
- **Each base is frozen, and holds no field.**
- **The kit's message for a method that a stock lacks differs from the message of `abc`.**
- **A type checker passes a stock that lacks a method, and only purba refuses it.**
- **Nothing refuses a stock whose `Samples` and `Fingerprints` take different types,** such as `Samples[Url]` with `Fingerprints[Path]`.
- **A type checker passes a value that a `use(…)` sets for a stock, and only execution refuses it.**
- **A broken stock prints one line for each case that takes it, and not one line for its module.** A class statement that raised as the module loads would print one line. It would also stop each test of the module that does not take the stock.
- **A method that a stock lacks comes before a method that yields, also when the yield causes the lack.** So a pytest fixture that yields, ported with its `discard` dropped, gets the fault of `discard` before that of its `yield`. The person kept that order, in [issuecomment-7766127049.md L1, L11, L16, L23, L34](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-fault-rating/issuecomment-7766127049.md).
- **The search for a rename looks only at the functions that are no method of a base.** So a stock that subclasses `Checkpoints` and keeps `sample` and `discard` gets `add def` for each lacked method, and no rename. The person kept this cost, in [issuecomment-7766127049.md L28, L34](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-fault-rating/issuecomment-7766127049.md).
- **A decorated class, or a decorated method, names the line of its decorator.** The probe of the test critique shows it, in [issuecomment-7735086036.md L164, L195-L197](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-lines-test-critique/issuecomment-7735086036.md), and so does the probe of post pass 1, in [issuecomment-7752324332.md L57, L63](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/picked-words-post-pass/issuecomment-7752324332.md).
- **The way out of `stock-parameter-set` is half of the fix.** A fixture that the case takes, and that takes the stock, still takes the base class, so the case meets two stocks. The rest of the fix sets that fixture's parameter to the subclass, as `client=use(client, app=use(OtherApp))`. A rater who followed the way out alone met a failed expectation, as [rater1_scores.md L58 at 9a30fdfa](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fixture-lines-blind-rating/rater1_scores.md) says and [redteam.txt L19-L32 at 9a30fdfa](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fixture-lines-blind-rating/redteam.txt#L19-L32) shows.

## Confirmation

`mise run test:wheel` checks in `tests/stock.bats` that a case builds each stock in order and passes, and that a `Samples` stock discards its value.
It checks that a `restore` that leaves a stock changed is `stock-left-changed`.
It checks that the two fingerprints sit under its line, each on a line of its own.
It checks that the change blocks each later case that takes the stock: directly, through a fixture, through another stock, and in a later module.
It checks that a case that does not take the stock runs, and that a blocked case builds no stock.

It checks that the change blocks a later case that takes the stock under another module name, or through another path to its module.
It checks that a stock left changed blocks a later case when an input of the first case drops the stock's module from `sys.modules`.
It checks that a stock left unchecked blocks a later case when the call of the first case drops that module.
It checks that the change blocks no case of another stock when the two classes share one name, and their two files share another.
It checks the same for two classes of one name in one file, such as `One.Rows` and `Two.Rows`.
It checks the same for two classes of one name whose modules do not exist.

It checks that execution refuses a class that its own name does not give, and no nested class and no `Samples` class.

It checks each refusal of a broken stock, before any fixture runs, with its location and its way out.
It checks that a broken stock names each of its faults, joined by `; `, each with its exact way out.
It checks that a raise of `inspect` ends the faults.
It checks the location of a broken stock of another module.
It checks that outside a run, the kit refuses to build a stock that lacks a method.
It checks that a type checker reads the bases from the wheel.

`mise run test:wheel` checks in `tests/stock_reading.bats` that a stock that changed in a reading is `stock-changed-in-reading`, in order, alone and in a replay.
It checks there that a test which only reads its stocks passes.

`tests/strictness.bats` checks that no suppression reaches `stock-without-fingerprints`, `stock-changed-in-reading` or `stock-left-changed`.
It checks `stock-parameter-set`, and that a suppression of it lets the test pass.

`mise run test:wheel` checks in `tests/file_changed_in_tree.bats` the line of a file that a case made, changed or removed, and what the walk passes by.
It checks there that a load charges no case.
It checks there that a stock in the tree charges its case, though its `restore` puts the text back.

`tests/use_refused.bats` checks that a method that gives a coroutine refuses its case as the stock builds.
It checks that the line names the method's `def`, and what to change.
It checks that such a method is a project error beside the outcome as the stock undoes.
It checks that a fingerprint after `restore` that gives one blocks the later case of the stock.
It checks `stock-parameter-set` in a typed default, in the default of a fixture, by position, and in a case.

`mise run test:wheel` checks in `tests/temporary_directory.bats` that a case that passes, fails, raises, exits or is killed leaves no directory.
It checks there the line of a directory that purba cannot remove.

## Evidence

- **[shared-state-survey](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/).** A survey of how runners guard a database, file or server that tests share, and what users complain about. It ran a probe for each tool except Testcontainers, and read that tool's documents.
- **[prototype-runner](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
- **[undo-tmpdir-tree-probes](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/undo-tmpdir-tree-probes/).** The prototype's notes on probes of a checked undo, a temporary directory per case, and a watched tree. One script ran the probes on the patched runner and on the runner before the change, and measured the costs. Each cost is the median of five runs with a warm cache.
- **[leak-lines-blind-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/leak-lines-blind-rating/).** Three raters' scores of the lines that name a case that changed a shared input, beside pytest and oxitest. Each rater, in a fresh context, ran ports of a loguru and a dogpile.cache test, and scored them blind.
- **[fixture-lines-blind-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fixture-lines-blind-rating/).** One rater's scores and fresh probes from a blind rating of the lines that name a wrong fixture. Three raters, each in a fresh context, scored four versions blind, on nine faults seeded in a flaskr port. A script probed the claims that the raters shared.
- **[shared-input-decision](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-input-decision/).** The agent's question [What keeps a test from changing an input that other tests share outside its process?](https://github.com/kalonji-tools/purba/issues/692), as it read on 2026-12-04, and its resolution, as it read on 2026-12-05. The question states that a fork copies each value in memory for each case, and copies no file, database server or socket. The resolution decides that purba checks what an undo put back, gives each case a temporary directory of its own, and watches the working tree. It also counts what the 13 fingerprints of the prototype return.
- **[fingerprint-probe](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fingerprint-probe/).** The agent's probe on the pull request [docs(decisions): record that purba checks a stock's undo](https://github.com/kalonji-tools/purba/pull/1453), as it read on 2026-12-10. It prints the first return of each `def fingerprint` of the prototype at `b003f0d2`, and counts each kind of value. A `git grep` at `a8e13661` finds no record and no word of `CONTEXT.md` that names the bases of a stock or a fingerprint.
- **[runner-cost-prototype](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/runner-cost-prototype/).** The agent's resolution of [Can the 1015 runner check a stock's undo, give each case a temporary directory of its own, and watch the tree, and what does each cost?](https://github.com/kalonji-tools/purba/issues/1437), as it read on 2026-12-05. Its prototype runs eight items on CPython 3.12.15, and all eight hold. It also times a walk of the tree, and a fingerprint of a SQLite file by its bytes and by its rows.
- **[shared-input-lines-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-input-lines-rating/).** The agent's resolution of [How do raters who know nothing of the design score the lines that tell a tester which case changed an input that other cases share?](https://github.com/kalonji-tools/purba/issues/1438), as it read on 2026-12-05. Three raters scored the lines of the prototype blind, beside pytest and oxitest, on two new rows. The rating sits on a branch at `b003f0d2`.
- **[stock-fault-post-pass](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-fault-post-pass/).** The agent's post pass 1 on the pull request [feat: name each fault of a broken stock, with its exact way out](https://github.com/kalonji-tools/purba/pull/1578), as it read on 2026-12-16. It finds 16 breaches at `69388103`: 11 fixed, and 5 for the person to decide. It notes that no rating scored the layout, or the rule that a raise of `inspect` ends the faults.
- **[stock-bases-decision](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-bases-decision/).** The agent's resolution of [How do the bases of a stock, `Samples`, `Checkpoints` and `Fingerprints`, join the kit, and what do they answer on each row of the seam's checklist?](https://github.com/kalonji-tools/purba/issues/1524), as it read on 2026-12-14. It answers the 15 rows of the checklist, and lists the options that the person rejected and the costs that the person accepted. Its probe of the bases tries five candidates on five Pythons, with PyO3 0.29.2. Its probe of the stub runs pyright 1.1.414 and ty 0.0.113.
- **[stock-parameter-set-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-parameter-set-rating/).** The agent's resolution of [Rate blind the lines of an async fixture, of a coroutine that a fixture or a stock's method gives, of a key that a fixture does not take, of `stock-parameter-set`, of a deeper fixture that yields, and of a value by position in another file](https://github.com/kalonji-tools/purba/issues/1558), as it read on 2026-12-16. Three raters scored four versions of the lines on nine seeds, beside pytest and oxitest. The person picked the version "both" on 2026-12-15. A mark at the start of the resolution says that breach C4 of post pass 1 finds one of its sentences false.
- **[stock-fault-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-fault-rating/).** The agent's resolution of [How do raters who know nothing of the design score a refusal of a stock that names each of its faults, and a way out that asks only for what the stock lacks?](https://github.com/kalonji-tools/purba/issues/1563), as it read on 2026-12-16. Three raters scored four versions of a refusal of a stock on five seeds. The person picks the version "both", and keeps the order of its lines.
- **[stock-lines-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-lines-rating/).** The agent's resolution of [Rate blind the lines of a stock that a case left changed, of each case that it blocks, and of each refusal of a stock](https://github.com/kalonji-tools/purba/issues/1551), as it read on 2026-12-15. Three raters scored four versions of the lines on eight seeds, beside pytest and oxitest. The person picked the version "both" on 2026-12-15.
- **[picked-words-post-pass](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/picked-words-post-pass/).** The agent's post pass 1 on the pull request [feat(fixtures): print the picked words of the async, key and stock lines](https://github.com/kalonji-tools/purba/pull/1567), as it read on 2026-12-15. It finds 10 breaches at `fd147570`: eight for the pull request to fix, and two for the person to decide. Its probe of breach R2 runs the wheel of `fd147570` on a decorated fixture and a decorated method of a stock. Each line that purba prints names the line of the decorator.
- **[stock-lines-test-critique](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/stock-lines-test-critique/).** The agent's test critique on the pull request [feat(fixtures): print the picked words of the lines of a stock](https://github.com/kalonji-tools/purba/pull/1564), as it read on 2026-12-15. It reads the tests at `0799eca8`, and finds seven behaviours that no test checks. Its probe on CPython 3.12.14, 3.13.13 and 3.14.7 shows that a decorated class or method gives the line of its decorator.
- **[walk-answers](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-answers/).** The agent's table of the answers on [Does purba walk the tree once around a module at N=1 too, and charge by a file's last change?](https://github.com/kalonji-tools/purba/issues/1860), with its probes, as it read on 2026-12-28. The probes ran on Linux with CPython 3.13.13, on a wheel of `cb90301e`, the prototype of [Do the candidates for a file that changed while cases ran side by side hold?](https://github.com/kalonji-tools/purba/issues/1859). They compare a walk after each case with a walk only before and after the cases of a module. They show which case each names, and time both.
- **[walk-decision](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-decision/).** The agent's spec on [Does purba walk the tree once around a module at N=1 too, and charge by a file's last change?](https://github.com/kalonji-tools/purba/issues/1860), as it read on 2026-12-28. It reads `main` at `b1f01221`. The person agreed to it.
- **[single-walk-probe](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/single-walk-probe/).** The agent's probe on the pull request [docs(decisions): walk the tree once between two cases](https://github.com/kalonji-tools/purba/pull/1937), as it read on 2026-12-28. It runs the walks of the wheel of `cb90301e` on Linux with CPython 3.13.13, one case at a time.
- **[removed-file-line-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/removed-file-line-rating/).** The agent's resolution of [How do raters who know nothing of the design score the words for a file that changed or was removed, while cases ran side by side and one at a time?](https://github.com/kalonji-tools/purba/issues/1939), as it read on 2026-12-28. Three raters scored the line of a case that removed a file, beside pytest and oxitest. No build printed the line.
- **[directory-lines-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/directory-lines-rating/).** The report of two blind ratings of the lines of a temporary directory, as at `b8d944e9`, and the means of each. Three agents, each in a fresh context, scored three lines of a directory that purba cannot remove. Three others then scored the best of them beside a rewritten one. The report names the forms, the files and the limits.
- **[changed-file-lines-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/changed-file-lines-rating/).** Two blind ratings of the line of a file that a case made, changed or removed, from the branch `proto/1789-tree-walk` at `da34b87f`. Three raters, each in a fresh context, scored three forms in each round, beside pytest and oxitest. The page holds the scores, what the raters said and the limits of each round.
- **[file-times-probe](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/file-times-probe/).** A script and its output, from the same branch. For each act of a list, such as a `chmod`, it makes a new file and does the act. It then says whether the size, the `mtime` and the `ctime` changed. It ran on Linux 7.3.9 with CPython 3.14.4.
- **[walk-probes](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-probes/).** What the prototype printed for small modules, from the same branch at `da34b87f`. In one run, a pipe takes the output of purba to `tee`, which writes it in the tree. It ran on Linux 7.3.9 with CPython 3.14.4.
- **[load-probe](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/load-probe/).** The agent's probe on the pull request [feat(execution): charge a case with a file that it changes](https://github.com/kalonji-tools/purba/pull/2013), as it read on 2026-12-31. It runs modules that each case loads in its own process, before and after purba left out the files that the load touched. It ran on Linux 7.3.9 with CPython 3.14.4.
- **[walk-cost](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/walk-cost/).** A script and its output. It times 40 trivial tests in three trees, on the wheel of `460cee34`, which has no walk, and on that of `2fe24c9e`. It ran on Linux 7.3.9 with CPython 3.14.4.
- **[reading-lines-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/reading-lines-rating/).** The report of a blind rating of two lines, as at `0c5cdd08`, and the score of each rater. One line names a stock that changed in a reading. The other names a fingerprint that raised before or after a reading. Three agents, each in a fresh context, scored three forms of each line, beside pytest and oxitest. The person picked `names-the-moment` for the first line and `names-the-reading` for the second.
- **[reading-cost](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/reading-cost/).** The agent's probe for the pull request [feat(execution): check each stock around each reading](https://github.com/kalonji-tools/purba/pull/2015), on CPython 3.14.4 on Linux. The wheel of `1f8d2032` takes no fingerprint around a reading, and the wheel of `c2facb98` takes one before it and one after it. Its `cost.sh` times a case whose one stock gives a number, a hash of 1 MB or 1,000 rows of SQLite as its fingerprint. Each time is the median of nine runs. Other programs ran on the machine.
