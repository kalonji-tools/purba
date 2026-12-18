# The rules of this form

A test form, run by its own small runner: `python run.py [--seed N] [file or folder …]`, with the code under test on `PYTHONPATH`.
A tester imports `case`, `raises`, `warns`, `use`, `before`, `skip` and `skip_if` from `cases.py`, and the bases of a stock (`Samples`, `Checkpoints`, `Fingerprints`), and only what a test needs.
The code under test sits outside the tests' folder.

## A test

- **A test is a plain function named `test…` in a file named `test_….py`. Its parameters are its inputs, and its checks are the asserts at its end.**
  The act is everything before the first check, and calls the code under test as often as it needs. **The act ends at the first check**, and only checks follow it.

  ```python
  def test_lend(shop: Shop = use(Shop)) -> None:
      order = shop.checkout(shop.sign_up("ann"))   # the act
      assert order.total == 0                       # a check
  ```

- A test whose parameters all have a default, or that has none, runs once under its own name. A test with cases runs only its cases.

## The checks

- **A check is one comparison: `assert reading == expected`, or with a message, `assert reading == expected, "what it checks"`.**
  Any one operator: `==`, `!=`, `<`, `<=`, `>`, `>=`, `in`, `not in`, `is`, `is not`.
- **Three more shapes are checks, each with a report of its own:**
  - `assert not reading` holds when the reading is empty or false. A failure shows the reading, and `expected  empty or false`.
  - `assert isinstance(reading, T)` holds when the reading is an instance of `T`. `T` is a class by its name: a name or a dotted name that the test does not bind, or a tuple or a `|` of them (`int | None`). `T` may also be an input that each case gives a name or a dotted name. A failure shows the reading's type, and the class: `expected  an instance of Order`.
    A computed `T` is refused: `assert isinstance(order, type(other))` is refused; write `assert isinstance(order, Order)`, or take the class as an input.
  - `assert reading.startswith(x)` and `assert reading.endswith(x)` take an expected value `x`, as a comparison does. A failure shows the reading, and `expected  to start with 'x'`.
- Any other assert is refused: a bare `assert x`, a chained comparison (`0 < x < 9`), and any other call (`assert any(…)`).
- **One side is the expected value:** a literal, operators on literals (`"7" * 20 + "\n"`), an input of the test, or a list, tuple, set or dict of these.
  The other side reads what the act made, and may compute: `assert writer.read().splitlines()[0] == "a"`.
  A computed expected value is refused: `assert total == price * 2` is refused; write `assert total == 2400`, or take `total` as an input.
- **A reading reads; it does not act.** Each check reads in place, in order, and each check after the first is also read alone. A check that holds alone and fails after the checks before it, or the other way round, is refused.
  Call the code in the act, `wrapped = should_wrap(stream)`, and check `wrapped`.

  ```python
  stream = io.StringIO("x")
  assert stream.read() == "x"
  assert stream.read() == "x"      # refused: the reading before it emptied the stream
  ```

- **An assert that runs inside a reading is refused.** A helper that a check calls returns what it reads, and the check compares it: `assert state_of(order) == "paid"`, not `assert check_paid(order) is None`.
- `==` compares by type, then by value: the reading must be an instance of the expected value's type, `True` is never `1`, and `1.0` is never `1`. Lists, tuples and dicts are compared item by item.
- A check that reads only an input holding a `str`, a number, a `bool`, `bytes`, `None` or a tuple is refused: the act cannot change it.

## The act has one path

- **Each line of the act runs in every case. Each branch in it (`if`, `x if c else y`, `and`, `or`, `while`, `except`) goes both ways in a case, or is not there. Each loop runs at least one round.**
  A case that breaks this is refused, and the runner names the line. A loop over any data is fine: `for t in threads: t.join()`.

  ```python
  def test_name(name: str = "") -> None:
      shown = name or "anonymous"      # refused: the `or` goes one way
  ```

- **The runner watches the code of the test module only:** the test, each function or class of the same file that the test calls, at any depth, and a `@contextmanager` function of the same file that a `with` of the test enters.
  Code of any other file is not watched: the code under test, and a helper module, wherever it sits.
- A function of the test module that **the code under test calls** (a callback, a sink, a format function) is a value: its paths are free. Who calls it decides, not how it was handed over.
- **An `assert` that runs in the act is refused,** in a helper or a callback too: the act ends at the first check, and the code under test may swallow an assert. Keep what the callback sees, and check that at the end.
- A `raise` may sit in the act. A setup that swallows it at its last line passes; any other raise ends the act.
- **A `try` of one path expects a raise.** It holds one statement and one `except SomeError:` (`as e` allowed), with no `else` and no `finally`; it counts as one path.
  The case fails when the statement does not raise `SomeError`; a raise of another type ends the act. Any other `try` must take both ways in a case.

  ```python
  got = None
  try:
      lend(shelf, "Dune")
  except Closed as e:
      got = str(e)
  assert got == "the library is closed"
  ```

## A `with` in the act

- **A `with` in the act is a setup:** what it sets up holds for the statements inside it, and is undone when they end.

  ```python
  with freeze_time("2001-02-03"):
      stamp = log.first_line()
  assert stamp == "2001-02-03"
  ```

  - Checks at its end read under it; checks after it read once it is undone. It may hold several items, or another `with`; a `with` inside a loop or an `if` is refused.
  - A setup fails the case when its own entry or undo raises, or when it swallows a raise (such as `contextlib.suppress`) and a statement inside it never ran. A raise in its last statement may be swallowed.
- **Two `with` blocks of the form each wrap one statement, and each takes a `with` of its own:**
  - `with raises(SomeError, match=r"…") as caught:` expects a raise. The checks may read `caught.value`, the exception.

    ```python
    with raises(NotOnShelf, match="Dune") as caught:
        library.lend(member, "Dune")
    assert str(caught.value) == "'Dune' is not on the shelf"
    ```

  - `with warns(SomeWarning, match=r"…") as caught:` expects a warning. Inside it, every category of warning shows, a `DeprecationWarning` too. Each warning that matched is the expected one, and `caught.value` is the first.
  - **Each takes one type, and `match=` by keyword alone.**
  - **Each ends the act:** a line of the act that runs after it is refused.
  - **A `warns` may hold a `raises`,** for a call that warns and then raises. A `raises` that holds a `warns` is refused.
  - **A raise or a warning is not checked by its type alone.** Give `match=`, or bind `as caught` and check `caught.value`; `with raises(Closed):` alone is refused, and so is a `match=` that matches every message, such as `""` or `".*"`.
  - Called by hand, outside the runner, each raises `AssertionError` with the line that the runner prints.

## Cases

- **A case is `name = case(test, input=…, …)` at module level, named by its variable.** Each input is named.

  ```python
  ann = case(test_join, name="ann")
  bob = case(test_join, name="bob")
  ```

- **A test with cases has no default, and each case names each input.** The runner refuses a test with cases that keeps a default, a `= use(…)` or a value, before any of its cases runs. A type checker flags a case that leaves an input out. A test with no case keeps its defaults.

  ```python
  def test_lend(member: Member, library: Library) -> None: ...

  few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))
  ```

- A type checker reads the call against the test's parameters, and the runner checks each input's type when it can read the annotation. To pass a wrong type on purpose, declare the input `object`.
- An input that a check uses as its expected value takes a literal in every case. A test with no case compares to no input: the input keeps its default, which no case gives.
- An input that `isinstance` takes as `T` takes a class's name or a dotted name in every case. A test with no case takes no input as `T`.
- A case that no module name holds (bound again later, built by a loop, never bound), and a case that two names hold, is refused.
- **`@skip("why")` on a test skips each of its cases; `@skip_if(condition, "why")` skips them when the condition holds.** The reason is a string literal that is not empty. The condition is read once, at import.
  A skipped case never runs, and the report says `○ name  skipped: why`. A later stage that takes its product is blocked.

## Fixtures: a shared setup

- **Share a setup through a fixture: the default of an input, `use(factory)`.** The runner calls each factory once in each case. A fixture may call the code under test; no check sees what it did. A case may pass its own value instead.
- **A fixture may use a fixture:** each parameter of a factory has a default, either a fixture, `use(…)`, or a value that a case may set. A test and a fixture that use one factory share its value in the case.

  ```python
  def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> Library:
      library = Library()
      library.stock(*books)
      return library

  def cat(library: Library = use(stocked)) -> Member:
      return library.join("cat")

  def test_lend(member: Member = use(cat), library: Library = use(stocked)) -> None: ...  # one library
  ```

- **A case may pick another fixture for an input:** `case(test_lend, library=use(empty))`. Only that input changes; a fixture that uses `stocked` keeps it.
- **A fixture returns its value.** A fixture whose function yields is refused before its case, because the runner runs nothing after a `yield`. A setup that needs a step after the case is a stock.
- **A case may set an input of a fixture:** `use(stocked, books=("Dune",))`. Name each input; a type checker reads the names and types against the factory. The value holds for the whole case, so `cat` gets the same library.

  ```python
  few = case(test_lend, library=use(stocked, books=("Dune",)))
  ```

- **To set an input of a fixture that the test does not name, nest it in the fixture that uses it:**

  ```python
  deep = case(test_member, member=use(cat, library=use(stocked, books=("Dune",))))
  ```

- In a case, one fixture's inputs are set once. A stock's inputs cannot be set: its state comes from acts. `case(stocked, …)` is refused: a case is a case of a test.

- **`@before(fn)` on a test runs `fn()` at the start of each of its cases,** after the stages it takes and before its fixtures. Several run top to bottom. Use it to reset global state; nothing runs after a case, as its process ends.

  ```python
  @before(reset_logger)
  def test_format(sink: Sink = use(Sink)) -> None: ...
  ```

## Stages: a pipeline under test

- **Make an earlier arrange and act a stage only when its state is itself under test:** the stage checks that state, and later tests start from it. A stage is a case whose test returns a product after its checks; a later test takes it as the default of an input, `use(stage)`:

  ```python
  def test_join(name: str, library: Library = use(stocked)) -> Member:
      member = library.join(name)
      assert library.members == [name]
      return member

  ann = case(test_join, name="ann")

  def test_borrow(member: Member = use(ann)) -> Loan:
      loan = member.library.lend(member, "Dune")
      assert loan.due == 21
      return loan
  ```

- A stage on a stage makes a pipeline. Each stage checks its own step, and a test never repeats another test's checks. A case line may also give a product: `case(test_borrow, member=ann.product)`.
- **A stage may come from another test module:** `from test_members import ann`. The runner loads that module as it loads a test module, and runs the stage with every rule.
- **Each stage's act runs once.** The runner forks the stage's process for its checks, and once for each later stage, which takes the product from that process.
  It runs the stage again for each later stage instead (a replay) when, after the act, a thread other than the main one is alive, the chain reads a stock, or the act left a file, socket or pipe open. The report marks such a later stage with `↺` and says why.
- **A stage that failed, that the runner refused, that was blocked, or that was skipped blocks each later stage.** The line names it: `⊘ test_on_time  blocked: it takes the product of two_weeks (test_due_dates.py:17), which failed`.
- **A stage that a fixture reaches is a later stage's stage too**, as a fixture's default or as a TUNE value. The line names the fixture: `⊘ after_quiet  blocked: it takes the product of quiet (test_tune_stage.py:45) through badge, which was refused`. A TUNE that replaces a default that is a stage takes that stage out of the case.

## Stocks

- **A stock is an input whose state lives outside the process,** such as a database file. Its fixture subclasses `Samples[T]` (`sample()` for each case, `discard(value)` after it), `Checkpoints[T, M]` (`open()`, `checkpoint(value)`, `restore(value, mark)`), or both. A test or a fixture takes it as `db: Path = use(UsersDb)`.
- For each check, the fixture also subclasses `Fingerprints[T]` (`fingerprint(value)`) or `Checkpoints`. A stock that offers neither is refused before the run. A check whose reading changed a stock is refused, through whatever name it read it.
- **A `Checkpoints` stock also subclasses `Fingerprints`,** or it is refused before the run. The runner takes its fingerprint when the case opens it, and again after `restore`. If the two differ, the case fails, and its line names the case and the line of `restore`.
- **A later case that takes a stock left changed is blocked** (`⊘`), also through a fixture, and its line names the case that changed it. A case that does not take that stock runs. A `Samples` stock is never compared and never blocks a case: each case gets its own.
- A fingerprint reads what `restore` must put back, such as the rows of a database. The bytes of a SQLite file change at each commit, even when no row changes.
- **A `discard`, a `restore`, or a fingerprint after `restore`, that raises is a project error of the case** (`⚠`), and the case keeps its verdict. The runner still takes the fingerprint after a `restore` that raised, and still undoes each other stock. A fingerprint that raises after `restore` also blocks each later case that takes the stock. The count line adds `· N project errors`, and the run exits 1.

## Files

- **Each case has a temporary directory of its own.** `TMPDIR` and `tempfile` point into it, and the runner removes it after the case. If it cannot be removed, the case fails, and the directory is kept.
- **The runner watches the folder the run starts in.** A file that a case makes or changes there fails the case, and the line names the file. The runner never deletes it, and later cases still run.

## The names of the checks

- **Seven checks put a name in brackets before their words,** such as `[file-left-in-tree] the case made or changed users.db, which is kept`.

  | name | what broke it | can a test suppress it? |
  |---|---|---|
  | `stock-without-fingerprints` | the fixture of a `Checkpoints` stock subclasses no `Fingerprints` | never |
  | `stock-changed-in-reading` | the reading of a check changed a stock | never |
  | `stock-left-changed` | after `restore`, the stock's fingerprint differs from the one when the case opened it | never |
  | `stock-parameter-set` | a case sets an input of a stock: `case(test_x, db=use(UsersDb, path=…))` | yes |
  | `temporary-directory-left` | the runner cannot remove the case's temporary directory | yes |
  | `file-left-in-tree` | a case made or changed a file in the folder the run starts in | yes |
  | `parameter-by-position` | a case or a `use(…)` gives a value by position: `case(test_lend, use(cat), use(stocked))`, `use(stocked, ("Dune",))` | yes |

  A check that is never suppressed would let an outcome stand on what the runner did not check.
- **A suppression is one comment: `# purba: suppress[<name>] <reason>`,** on its own line directly above the `def` of a test or above its first decorator, with no blank line between. Several can stack, one name each. It covers each case of the test.
- **A suppressed check never changes the outcome of the case.** The case gets the outcome it would get without that check: a value by position goes to the parameter in its place, as in a call. The report shows `⚠ suppressed [<name>] <words>` under the case, and the reason on the line below. The count line adds `· N suppressed`.
- **A suppression with no reason, of a name that no check has, of a check that is never suppressed, or a second one of the same name, refuses the test.**
- **A suppression that suppresses nothing is a project error** when a case of its test ran: `! line 9 suppresses file-left-in-tree, which test_x does not break`. The count line adds `· N project errors`, and the run exits 1.

## Each case runs alone

- **Each case runs in a forked process of its own,** so nothing a case does reaches another. Output a case prints is shown only when it fails.
- An open file, socket, pipe or `mmap` that two checks read is refused: a fork cannot seal it.
- An error that no code sees (in a thread, or in a finaliser) fails the case.
- **The run keeps Python's default warning filters,** so a `DeprecationWarning` that the code under test gives does not show. A warning that the test does not expect shows as a note under its case, and the case keeps its outcome.
- **The act may not replace a hook that the runner sees a fault through:** `threading.excepthook`, `sys.unraisablehook`, the warning filters (`warnings.simplefilter`, `filterwarnings`, a `catch_warnings` with a filter of its own, …) and the time limit (`signal.alarm`, a `SIGALRM` handler). `sys.stdout` and `sys.stderr` are free.
- **`random` is seeded in each case,** from the run's seed and the case's name. The run picks a seed, or takes `--seed N`; the same seed gives a case the same values.
- The runner imports a test file with each check rewritten as a check of its own. Called by hand, a test is a plain function, and its asserts are Python's.

## What the runner refuses, and when

- **Before the run, from the code:** a check in another form, a computed expected value, a check that reads only a value the act cannot change, a `global`, `nonlocal`, `yield`, `await` or `async with`, a `with` inside a loop or another block, a decorator other than `@before`, `@skip` and `@skip_if`, a reason of a skip that is no string literal or is empty, a `raises` or `warns` that checks the type alone, that takes more than one type or a `match=` by position, or a `raises` that holds a `warns`, a factory parameter with no default, a cycle of fixtures, a fixture whose function yields, a stock with no watch, and a `Checkpoints` stock with no `Fingerprints`. A refusal names every fault at once.
- **After the import:** a misspelled or missing input (with a hint), an input of the wrong type, a value by position in a case or a `use(…)`, unless the test suppresses `parameter-by-position`, a case with no name or with two, a stage that returns nothing, a case of a fixture, one fixture's inputs set twice in a case, and an input of a stock set by a case, unless the test suppresses `stock-parameter-set`.
- **While the case runs:** a path of the act that a case did not take (a `try` of another shape among them), an assert in the act or in a reading, a line after an expected raise or warning, a check whose reading changed what a later check reads or changed a stock, and a case in which no check ran.
- A refusal is the test's fault; a failure is the code's. A case with a refusal counts as refused, even if a check also failed.

## The report

- `✓` a check held · `✗` a check failed · `!` refused · `⊘` blocked · `↺` ran by replay · `○` skipped · `⚠` a report, which never changes the verdict.
- **The run reports what a reviewer should see, and refuses none of it:**
  - each private name that the body of a test reads, with its nested functions and classes: `⚠ line 12 reads the private name _flush`. A name the test binds itself is its own.
  - each module attribute that the act replaced, such as a patch: `⚠ the act replaced mailer.smtp.SMTP`, at most three, then `and N more`. The runner compares at the first check, so a replacement undone before it is not seen. A name that starts with `_` is not watched.
- A case that took 1 s or more shows its time on its first line: `  1.2 s`. A failed or refused case says how to repeat its values of `random`: `python run.py --seed N file`.
- Every check runs, even after another fails. A failure names the check by its own text, and its message if it has one; a refusal in a helper also names the test's line that reached it.
- The run ends with a count, `N cases: … passed · … failed · … refused · … blocked · … skipped`, the seed, and the slowest case. It exits 0 when every case passed or was skipped, and at least one passed.
