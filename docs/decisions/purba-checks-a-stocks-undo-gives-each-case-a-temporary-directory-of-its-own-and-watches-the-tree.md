# purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree

## Context and Problem Statement

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), so a case gets a copy of each value in memory.
A file, a database or a socket is no copy, so each case reaches the same one.
No record says what the fixture of a [stock](../../CONTEXT.md#stock) owes purba, or what purba checks of a stock after a case.

| fact | source |
|---|---|
| a fork copies each value in memory for each case, and copies no file, database server or socket, so each case reaches the same one | [the question of an input that tests share outside their process](https://github.com/kalonji-tools/purba/issues/692) |
| no surveyed tool checks that an undo restored the content of a shared state; Go and JUnit fail the test that owned a temporary directory when they cannot delete it | [shared-state.md L21-L22 at 833a5b44](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/shared-state.md#answer) |
| by default, every surveyed runner names the test that read a leaked state, and not the test that wrote it | [shared-state.md L38 at 833a5b44](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/shared-state.md#answer) |
| two tools that hunt the test that leaks named an innocent test when the leak was a file that an earlier test left | [shared-state.md L41-L43 at 833a5b44](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/shared-state.md#answer) |
| no record on `main`, and no word of `CONTEXT.md`, names `Samples`, `Checkpoints`, `Fingerprints` or a fingerprint | [the probe of the fingerprints](https://github.com/kalonji-tools/purba/pull/1453#issuecomment-7599809382) |
| after a case, the 1015 runner fails the case over a stock only when `restore` or `discard` raises | [run.py L2598-L2612 at a112c624](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/prototype-runner/run.py#L2598-L2612) |
| the runner of the prototype refuses a `Checkpoints` stock with no `Fingerprints`, fails a case whose `restore` leaves the stock changed, blocks a later case on that stock, gives each case a `TMPDIR` of its own, fails a case whose `TMPDIR` it cannot remove, and fails a case that leaves a file in the tree | [the prototype](https://github.com/kalonji-tools/purba/issues/1437#issuecomment-7431417199) |
| the runner at `a112c624` leaves four database files and a locked folder in the `TMPDIR` of the run | [README.md L66 at 88626b73](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/undo-tmpdir-tree-probes/README.md) |
| a walk of a tree of 1,214 files takes 6.5 ms; a walk of a purba checkout with its build, 60,848 files, takes 269 ms to 387 ms in two measures; purba walks the tree twice for each case | [README.md L55-L60 at 88626b73](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/undo-tmpdir-tree-probes/README.md) |
| a fingerprint of the bytes of a SQLite file differs after a `restore` that put back each row; a fingerprint of the rows holds, and costs 16 to 32 times more | [the prototype](https://github.com/kalonji-tools/purba/issues/1437#issuecomment-7431417199) |
| with 5 as best, raters scored the lines of the prototype 5.00 on a shared file with an undo and 4.33 on two leaks, the lines of pytest 4.00 and 3.00, and the lines of oxitest 2.00 and 2.00 | [the blind rating](https://github.com/kalonji-tools/purba/issues/1438#issuecomment-7436457590), and [README.md L11 at b003f0d2](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/leak-lines-blind-rating/README.md#the-two-rows-that-rate-the-change) |
| each rater asked what changed in the stock, and which fixture wrote the file that a case left | [README.md L26-L29 at b003f0d2](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/leak-lines-blind-rating/README.md#the-two-rows-that-rate-the-change) |
| of the 13 fingerprints of the prototype, 9 return a sha256 hash, 1 returns the bytes of a file, 2 return a sorted list and 1 returns a dict; only the dict can name the key that changed | [the probe of the fingerprints](https://github.com/kalonji-tools/purba/pull/1453#issuecomment-7599809382), and [the answer of that question, item 2](https://github.com/kalonji-tools/purba/issues/692#issuecomment-7437032417) |
| purba's stub, `purba.pyi`, declares `skip_if` alone | [`purba.pyi` at `a8e13661`](https://github.com/kalonji-tools/purba/blob/a8e13661/purba.pyi) |
| no rating scored the rule that a raise of `inspect` ends the faults | [post pass 1 of the pull request of the faults](https://github.com/kalonji-tools/purba/pull/1578#issuecomment-7772822250) |

## Considered Options

- **purba trusts the undo of a stock, and a `Checkpoints` stock needs no `Fingerprints`.** A later case that reads the change fails. The line of that case names that case alone.
- **Nothing sees a file that a fixture with no stock leaves.** The file of `temp_db` stays in the shared `TMPDIR`. No line names the file.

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
    def sample(self) -> T: ...
    @abstractmethod
    def discard(self, value: T, /) -> None: ...

class Checkpoints[T, M]:
    @abstractmethod
    def open(self) -> T: ...
    @abstractmethod
    def checkpoint(self, value: T, /) -> M: ...
    @abstractmethod
    def restore(self, value: T, mark: M, /) -> None: ...

class Fingerprints[T]:
    @abstractmethod
    def fingerprint(self, value: T, /) -> object: ...
```

- **The kit builds each base in Rust, as `#[pyclass(subclass, generic, frozen)]` with no field.** A base that is not frozen holds a field, and Python refuses a class with two such bases: `multiple bases have instance lay-out conflict`. Each `#[new]` takes `*args` and `**kwargs`, so that a stock's `__init__` gets its inputs. One `abi3` wheel holds the bases for 3.12, 3.13 and 3.14. A free-threaded Python needs a wheel of its own, as for each piece. [The probe of the bases](https://github.com/kalonji-tools/purba/issues/1524#issuecomment-7693185066) shows each of these, but ran the `#[new]` that takes `*args` only on 3.12.15 and 3.14.4.
- **The stub declares no `ABC`,** since no base holds one at run time.
- **A stock that lacks a method of its base is a [project error](../../CONTEXT.md#project-error) with no name and no bracket.** Execution refuses it before fixtures builds the first input of the case. PyO3 has no abstract method, so the kit checks each method by hand. Outside a run, the class of a stock is a plain class. The kit refuses to build a stock that lacks a method.
- **A stock may name another stock, or a fixture, through a `use(…)` in a parameter of its `__init__`.** Fixtures builds that input before the stock, and undoes the stock before that input. Execution refuses such a parameter with no default, and a cycle, as for the parameter of a fixture.
- **A value that a case sets for a parameter of a stock's `__init__`, also through a nested `use(…)`, is `stock-parameter-set`.** A key or a value by position in a stock's `use(…)` is `stock-parameter-set` wherever that `use(…)` sits. It sets the parameter for the whole case. Its line ends with `give each value a stock of its own, as a subclass of <stock>`, words that the person picked after [a blind rating](https://github.com/kalonji-tools/purba/issues/1558#issuecomment-7751349626).
- **Execution refuses a stock with a method that is an `async def`, an async generator function or a generator function.** It refuses the stock before fixtures builds the first input of the case. It also refuses the case when a method gives a coroutine or an async generator as fixtures builds the stock. Where `discard`, `restore` or the fingerprint after `restore` gives one, its line is a project error beside the outcome. A fingerprint that gives one leaves its stock unchecked, as one that raises does.

  The refusal of an `async` method lifts when purba runs an async test, as [the refusal of an async fixture](execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md#decision-outcome) does. The refusal of a method that yields stays, since `discard` and `restore` undo the stock.
- **Each refusal of a broken stock names each of its faults, where each sits, and what to change.** A stock that subclasses both or neither of `Samples` and `Checkpoints` has that fault alone. Each other stock has its faults in this order: no `Fingerprints`, each lacked method of its bases, then each method that is `async` or yields. A raise of `inspect` as it reads a method ends the faults. No rating scored that judgement. The faults join by `; `, as the faults of a case do.

  The line names the line of the stock's `class`, of an `async` method's `def`, or of a method's first `yield`. A rename names the line of the `def` that it renames. So a stock that spells `discard` as `discad` gives `App at tests/test_blog.py:22 lacks discard of Samples: rename discad at tests/test_blog.py:39 to discard`.

  A stock of both bases with a method of one base alone gets `drop <base>, as <stock> has no method of it`. Any other stock of both bases gets `drop one of them`. A stock of neither gets `add Samples or Checkpoints`. A stock with no `Fingerprints` gets `add Fingerprints`, and also `and def fingerprint(self, value, /)` when the class has no `fingerprint`.

  A lacked method gets `rename <name> at <line> to <method>`. `<name>` is the function that [`difflib.get_close_matches`](https://docs.python.org/3/library/difflib.html#difflib.get_close_matches) finds near the method among the functions of the class's own body. The search skips each function that has the name of a method of a base. Where it finds none, the way out is `add def` with the parameters of the lacked method.

  A method that is `async`, or that yields and is no `sample` or `open`, gets `make <method> a plain def`. The line tells a `sample` that yields to `return the value, and undo it in discard`. It tells an `open` that yields to `return the value, and undo it in restore`. A method that is an `async` generator function gets `is async and yields`. The line tells a `sample` or an `open` that is one to `make <method> a plain def that returns the value`. The person picked these words after [a blind rating](https://github.com/kalonji-tools/purba/issues/1551#issuecomment-7734639349), then picked each fault and its exact way out after [another blind rating](https://github.com/kalonji-tools/purba/issues/1563#issuecomment-7766127049).
- **The line of a method that gives a coroutine or an async generator names the line of its `def`, and what to change.** So for a `sample` that gives a coroutine, purba prints `App.sample at tests/flaskr/test_blog.py:34 gave a coroutine, and purba runs no async method yet: make sample return the value`. `discard` and `restore` end with `make <method> do its work with no coroutine`. The fingerprint after `restore` says `gave a coroutine after restore`.

  The person picked the words of `sample` and `discard` after [a blind rating](https://github.com/kalonji-tools/purba/issues/1558#issuecomment-7751349626). No seed of that rating made another method give a coroutine. The words of `open`, `checkpoint`, `restore` and each fingerprint follow the words of those two.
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
  Fingerprints <|-- Stock : always
  Samples <|-- Stock : one of the two
  Checkpoints <|-- Stock : one of the two
  note for Fingerprints "taken as a Checkpoints stock opens, before and after each reading, and after restore"
  note for Samples "a new value for each case, discarded after it, not compared after it"
  note for Checkpoints "opened and marked before the case, restored after it, then compared"
```

- **The fixture of a stock is a class that subclasses `Fingerprints`, and one of `Samples` and `Checkpoints`.** `Samples` gives a new value for each case, and discards the value after the case. `Checkpoints` marks the value before the case, and restores the value after the case. `Fingerprints` reads what the stock holds.
- **purba takes the fingerprint of a `Checkpoints` stock as the case opens the stock, and again after `restore`.** Two fingerprints that differ are a breach of the case.
- **The breach names the case, where `restore` sits in the source, and the two fingerprints, as a failed `==` shows its two values.** Only the fingerprint can say what changed. The fingerprints sit under the line of the breach, each on a line of its own. `expected` is the fingerprint as the case opened the stock, and `reading` is the fingerprint after `restore`. The person picked this layout after [a blind rating](https://github.com/kalonji-tools/purba/issues/1551#issuecomment-7734639349).
- **purba blocks a later case that takes the changed stock, directly, through the default of a fixture, or through another stock.** The line of the blocked case names the case that changed the stock, as [a blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) asks. A case that does not take that stock runs.
- **After the case, purba compares no fingerprint of a `Samples` stock, so a `Samples` stock blocks no case.** Each case gets a value of its own.
- **purba takes the fingerprint of each stock before and after each reading.** A reading that changed a stock is a breach of its case, as two readings that differ are.
- **Each case gets a temporary directory of its own.** `TMPDIR` and `tempfile` point to the directory. purba removes the directory after the case. A directory that purba cannot remove stays, and is a breach of its case.
- **purba walks the whole tree of the folder where the run starts, before and after each case.** The walk records the path, the size and the time of the last change of each file. A file that a case made or changed is a breach of the case.
- **purba names a file that a case left, and keeps the file.** The line lists the fixtures that the case took, as a hint. The cases after that case still run, because purba cannot tell which later case reads the file.

The second figure shows one case of `test_insert` in order.

```mermaid
sequenceDiagram
  participant purba
  participant tree as the tree where the run starts
  participant case as test_insert, one case
  participant db as UsersDb, the fixture of a Checkpoints stock
  purba->>tree: walk, and record the path, size and time of each file
  purba->>case: point TMPDIR and tempfile to a directory of its own
  purba->>db: open, take fingerprint 1, checkpoint
  case->>db: the act
  purba->>db: take a fingerprint before and after each reading
  Note right of db: a reading that changed the stock is a breach
  purba->>db: restore, take fingerprint 2
  Note right of db: a fingerprint 2 that differs from 1 is a breach, and each later case that takes the stock is blocked
  purba->>case: remove the directory
  Note right of case: a directory that stays is a breach
  purba->>tree: walk again
  Note right of tree: a file made or changed is a breach, named and kept
```

| a breach | the part that sees it | what the breach costs | its name |
|---|---|---|---|
| the fixture of a stock subclasses both or neither of `Samples` and `Checkpoints` | execution, before the first input of the case builds | a project error of each test that takes the stock | none, and no bracket |
| the fixture of a stock subclasses no `Fingerprints` | execution, before the first input of the case builds | the same | `stock-without-fingerprints` |
| the stock lacks a method of its base | execution, before the first input of the case builds | the same | none, and no bracket |
| a method of the stock is `async` or yields | execution, before the first input of the case builds | a project error of the case | none, and no bracket |
| a reading changed a stock | execution | a project error in place of the outcome, as two readings that differ give | `stock-changed-in-reading` |
| the fingerprint after `restore` differs from the fingerprint that purba took as the case opened the stock | fixtures | a project error of the case, which keeps its outcome | `stock-left-changed` |
| purba cannot remove the temporary directory of the case | execution | the same | `temporary-directory-left` |
| the case made or changed a file in the tree | execution | the same | `file-left-in-tree` |

[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) holds each other breach of a test.
[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds the kind of each breach, and the part that first sees it.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of each name.
[Fixtures undoes only a stock, even after a first interrupt](fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md#decision-outcome) holds what fixtures runs after a case, and after an interrupt.
[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds what a replay builds, undoes and checks.
[Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md#decision-outcome) holds what purba does when a method of a stock raises, and the order of the undo.

**Downside:**

- **purba sees a change to a stock outside the tree only as far as the stock's fingerprint reads.** A fingerprint that reads less than `restore` puts back lets a change through. A fingerprint of the bytes of a SQLite file differs after a `restore` that put back each row.
- **Where a fingerprint is a hash, the breach shows two strings of hex.** Only a fingerprint that a tester can read says what changed. Nobody measured the memory that such a fingerprint takes for each case.
- **purba does not see a change to a server that no stock names, or a write outside the tree and outside the temporary directory.**
- **purba walks the whole tree twice for each case, and once more after its last replay.** A walk of a built checkout takes the most time. The walk is strict on purpose, as [purba is always strict](purba-is-always-strict.md#decision-outcome) allows. A later issue may relax the walk.
- **A walk charges a case with each file that changed in the tree while the case ran.** Another process can write a file in that time.
- **The walk charges a case with the file of a stock in the tree, when a correct `restore` writes that file.** The walk compares the time of the last change. The charge is a judgement from the rule of the walk. No probe shows the charge.
- **A suppression of `file-left-in-tree` above the test is the tester's way past that charge.** A suppression that purba judges is unused in a run where no case of the test leaves a file. It is then a project error.
- **The line of a file that a case left names the fixtures that the case took, and not the fixture that wrote the file.**
- **A file that a case left stays, so a later case may read it.**
- **A later run does not know that a stock changed.** purba takes the first fingerprint of that run from the changed stock.
- **Each base is frozen, and holds no field.**
- **The kit's message for a method that a stock lacks differs from the message of `abc`.**
- **A type checker passes a stock that lacks a method, and only purba refuses it.**
- **Nothing refuses a stock whose `Samples` and `Fingerprints` take different types,** such as `Samples[Url]` with `Fingerprints[Path]`.
- **A type checker passes a value that a `use(…)` sets for a stock, and only execution refuses it.**
- **A broken stock prints one line for each case that takes it, and not one line for its module.** A class statement that raised as the module loads would print one line. It would also stop each test of the module that does not take the stock.
- **A method that a stock lacks comes before a method that yields, also when the yield causes the lack.** So a pytest fixture that yields, ported with its `discard` dropped, gets the fault of `discard` before that of its `yield`. The person [kept that order](https://github.com/kalonji-tools/purba/issues/1563#issuecomment-7766127049).
- **The search for a rename looks only at the functions that are no method of a base.** So a stock that subclasses `Checkpoints` and keeps `sample` and `discard` gets `add def` for each lacked method, and no rename. The person [kept this cost](https://github.com/kalonji-tools/purba/issues/1563#issuecomment-7766127049).
- **A decorated class, or a decorated method, names the line of its decorator,** as [the probe of the test critique](https://github.com/kalonji-tools/purba/pull/1564#issuecomment-7735086036) and [the probe of post pass 1](https://github.com/kalonji-tools/purba/pull/1567#issuecomment-7752324332) show.
- **The way out of `stock-parameter-set` is half of the fix.** A fixture that the case takes, and that takes the stock, still takes the base class, so the case meets two stocks. The rest of the fix sets that fixture's parameter to the subclass, as `client=use(client, app=use(OtherApp))`. A rater who followed the way out alone met a failed expectation, as [rater1_scores.md L58 at 9a30fdfa](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fixture-lines-blind-rating/rater1_scores.md) says and [redteam.txt L19-L32 at 9a30fdfa](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fixture-lines-blind-rating/redteam.txt#L19-L32) shows.

## Confirmation

`mise run test:wheel` checks in `tests/stock.bats` that a case builds each stock in order and passes, and that a `Samples` stock discards its value.
It checks that a `restore` that leaves a stock changed is `stock-left-changed`.
It checks that the two fingerprints sit under its line, each on a line of its own.
It checks that the change blocks each later case that takes the stock: directly, through a fixture, through another stock, and in a later module.
It checks that a case that does not take the stock runs, and that a blocked case builds no stock.

It checks each refusal of a broken stock, before any fixture runs, with its location and its way out.
It checks that a broken stock names each of its faults, joined by `; `, each with its exact way out.
It checks that a raise of `inspect` ends the faults.
It checks the location of a broken stock of another module.
It checks that outside a run, the kit refuses to build a stock that lacks a method.
It checks that a type checker reads the bases from the wheel.

`tests/strictness.bats` checks that no suppression reaches `stock-without-fingerprints` or `stock-left-changed`.
It checks `stock-parameter-set`, and that a suppression of it lets the test pass.

`tests/use_refused.bats` checks that a method that gives a coroutine refuses its case as the stock builds.
It checks that the line names the method's `def`, and what to change.
It checks that such a method is a project error beside the outcome as the stock undoes.
It checks that a fingerprint after `restore` that gives one blocks the later case of the stock.
It checks `stock-parameter-set` in a typed default, in the default of a fixture, by position, and in a case.

The design in depth of execution builds the fingerprints around a reading, the temporary directory of each case and the walk of the tree.

## Evidence

- **[shared-state-survey](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/shared-state-survey/).** A survey of how runners guard a database, file or server that tests share, and what users complain about. It ran a probe for each tool except Testcontainers, and read that tool's documents.
- **[prototype-runner](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
- **[undo-tmpdir-tree-probes](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/undo-tmpdir-tree-probes/).** The prototype's notes on probes of a checked undo, a temporary directory per case, and a watched tree. One script ran the probes on the patched runner and on the runner before the change, and measured the costs. Each cost is the median of five runs with a warm cache.
- **[leak-lines-blind-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/leak-lines-blind-rating/).** Three raters' scores of the lines that name a case that changed a shared input, beside pytest and oxitest. Each rater, in a fresh context, ran ports of a loguru and a dogpile.cache test, and scored them blind.
- **[fixture-lines-blind-rating](../evidence/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree/fixture-lines-blind-rating/).** One rater's scores and fresh probes from a blind rating of the lines that name a wrong fixture. Three raters, each in a fresh context, scored four versions blind, on nine faults seeded in a flaskr port. A script probed the claims that the raters shared.
