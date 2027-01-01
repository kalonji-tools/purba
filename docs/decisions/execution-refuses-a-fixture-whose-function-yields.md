# Execution refuses a fixture whose function yields

## Context and Problem Statement

A [test](../../CONTEXT.md#test) names the fixture of each [input](../../CONTEXT.md#input) in `use(…)`, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) says.
No record says what purba does with a fixture whose function yields.

| fact | source |
|---|---|
| a `yield` in the body of a function makes it a generator function; a call of it returns a generator, which is an iterator, and runs none of the body | [Python's reference](https://docs.python.org/3/reference/expressions.html#yield-expressions) |
| the pytest fixtures of flaskr and loguru yield, and run their cleanup after the `yield` | [conftest.py L28-L32 at 7d7d4d03](../evidence/execution-refuses-a-fixture-whose-function-yields/flaskr-pytest-fixtures/conftest.py#L28-L32), [conftest.py L17-L18 at 7d7d4d03](../evidence/execution-refuses-a-fixture-whose-function-yields/loguru-pytest-fixtures/conftest.py#L17-L18) |
| the fixture of an input that is not a stock has no step after its case | [the record of a fixture's undo, L44](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L44) |
| before fixtures builds the first input of a case, execution checks each fixture that the case reaches, and refuses an async fixture as a project error with no name | [the record of an async fixture, L46](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L46), [L48](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L48) |
| selection imports no test file, so it cannot learn which fixture a `use(…)` names | [the record of a test that returns nothing, L113](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L113) |
| an expectation may read an iterator that a parameter holds | [the record of a test that returns nothing, L82](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L82) |
| the runner of the form prototype calls a fixture that yields, and takes the generator as the input; the rest after the `yield`, and a `finally` around it, ran in none of the 5 cases that reach such a fixture | [run.py L2207 at a112c624](../evidence/execution-refuses-a-fixture-whose-function-yields/prototype-runner/run.py#L2207), [issuecomment-7674449036.md L19, L25, L90-L91](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-fixture-decision/issuecomment-7674449036.md) |
| the runner of the form prototype fails a case when the value does not fit the type that the test declares, and passes an input with no type; no record on `main` checks the type of an input | [run.py L2482-L2500 at a112c624](../evidence/execution-refuses-a-fixture-whose-function-yields/prototype-runner/run.py#L2482-L2500), [issuecomment-7674449036.md L19, L26, L65-L66, L86-L87](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-fixture-decision/issuecomment-7674449036.md); `git grep -n -i -E 'type that the test declares\|declared type\|the type of (an\|each) input\|input of the wrong type\|fits the type' 923edb01 -- docs CONTEXT.md LANDSCAPE.md` finds only a fact of the runner of the form prototype |
| pyright 1.1.414 in strict mode flags `db: Path = use(temp_db)`, and the same input of a fixture under `@contextmanager`, since `use(f)` gives what `f` returns; it flags an input with no type only because it has no type | [cases.py L303 at a112c624](../evidence/execution-refuses-a-fixture-whose-function-yields/prototype-runner/cases.py#L303), [issuecomment-7674449036.md L19, L27, L98, L104, L106](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-fixture-decision/issuecomment-7674449036.md) |
| `inspect.isgeneratorfunction` gives `False` for a function under `@contextmanager`, whose call gives a context manager, and `True` for a function with a `yield` in a branch that never runs | [issuecomment-7677771081.md L1, L5-L6, L13-L14, L18](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-forms-probe/issuecomment-7677771081.md) |
| no record on `main` says what purba does with a fixture whose function yields, or with a stock whose method yields | `git grep -n -i -E 'yield' 923edb01 -- docs CONTEXT.md LANDSCAPE.md` finds 11 lines, and of them only [the record of a fixture's undo, L23](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L23) names a fixture that yields, in an option that lost |
| on what the line tells, when a fixture yields, raters scored the way out that names the bases 4.67, the line number of the `yield` 4.33, and the sketch 3.67; each form changed one thing of the sketch; pytest and oxitest ran the fixture with no fault | [issuecomment-7700805863.md L3, L21, L23, L25](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-line-rating/issuecomment-7700805863.md) |
| each rater found that "The fixture of a stock", in the way out of the sketch, sends the tester to the rules | [issuecomment-7674449036.md L12](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-fixture-decision/issuecomment-7674449036.md), [issuecomment-7700805863.md L1, L33](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-line-rating/issuecomment-7700805863.md) |
| each rater found that `app, the fixture of client through client` reads badly; there the input `client` and the fixture that it names share a name | [issuecomment-7700805863.md L41, L43](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-line-rating/issuecomment-7700805863.md) |

## Considered Options

- **No refusal: the test gets the generator.** purba runs nothing after the `yield`. A case whose input has no type passes.
- **Selection refuses such a fixture.** Selection imports no test file, so it cannot learn which fixture a `use(…)` names.
- **Execution refuses a value that is a generator, after the call.** Fixtures builds each input of the fixture first. Execution also refuses a fixture that returns a generator expression, an iterator that a test can read.
- **A strict check names it, as `fixture-yields`, in the practice tier.** A suppression would give the test the generator, and purba would still run nothing after the `yield`.
- **The words of the sketch, with no line number of the `yield`, and with "make temp_db the fixture of a stock".** The raters scored them 3.67. "The fixture of a stock" sends the tester to the rules.
- **Only the line number of the `yield`.** The raters scored it 4.33. It keeps the way out of the sketch.
- **Only the way out that names the bases.** The raters scored it 4.67, the top mean. It gives no line number of the `yield`.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** fixtures, execution

**Execution refuses a fixture whose function yields.**
[Fixtures undoes only a stock, even after a first interrupt](fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md#decision-outcome) gives the fixture of an input that is not a stock no step after its case, so purba runs nothing after a `yield`.

```python
def temp_db() -> Iterator[Path]:
    path = Path(tempfile.mkstemp()[1])
    yield path
    path.unlink()                                       # never runs

def test_insert(db: Path = use(temp_db)) -> None: ...   # refused before any input builds
```

```text
tests/test_db.py::test_insert project error: temp_db, the fixture of db, yields at tests/test_db.py:9, and purba runs nothing after a yield: return the value, or make temp_db a class of Samples and Fingerprints, with the rest in discard
```

- **Before fixtures builds the first input of a case, execution checks each fixture that the case reaches.** It refuses the case when one is a generator function or an async generator function. [Execution refuses an async fixture in a sync test](execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md#decision-outcome) says what it does with an `async` fixture that does not yield. A `yield` in a branch that never runs makes a generator function too. So fixtures builds no input, and no stock, for such a case.
- **Execution does not refuse a value that is a generator.** A generator that a fixture returns is an iterator, which a test can read in a parameter.
- **The case is a [project error](../../CONTEXT.md#project-error), and its refusal has no name.** A suppression would give the test the generator, and purba would still run nothing after the `yield`.
- **The line names the fixture, its input, the file and line number of its first `yield`, and the two ways out.** The second way out names the bases of a stock, and where the rest after the `yield` goes. The person picked these words after a blind rating, in [issuecomment-7700805863.md L1, L3, L8, L35](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-line-rating/issuecomment-7700805863.md). For a deeper fixture, the line also names each fixture between the input and it, as `temp_db, the fixture of db through app, yields at tests/test_db.py:9`. The line joins two or more such fixtures by `→`, as `through pool → app`, words that the person kept after a blind rating, in [issuecomment-7751349626.md L5, L17](../evidence/execution-refuses-a-fixture-whose-function-yields/async-fixture-lines-rating/issuecomment-7751349626.md). For a case that reaches two such fixtures, its one line names each, joined by `; `.
- **A fixture under `@contextmanager` passes the check.** Its function is no generator function, so the test gets a context manager, which the test can enter by `with`.

**Downside:**

- **Execution refuses a fixture that yields values for a test to read.** The tester writes it to return `iter([…])` or a generator expression.
- **Where the compiler drops each `yield`, as under `if False:`, the line names the line of the `def`.** The code of the fixture then holds no `yield`.
- **A fixture that returns the generator of another function passes the check.** The test gets the generator, and purba runs nothing after the `yield`.
- **Where a test does not enter a fixture under `@contextmanager`, the rest after its `yield` never runs.** Only a type checker flags it, and only where the test declares the type of the input.
- **Execution finds a fixture whose function yields in the process of a case, and not before the run.** purba prints the refusal for each case of the test.
- **Where an input and the fixture that it names share a name, the line repeats the name,** as `temp_db, the fixture of app through app, yields at tests/test_db.py:9`. Each rater found that such a line reads badly, and the person kept the rated words.
- **No rater scored the line number of the `yield` and the way out that names the bases together.** Two forms each changed one of the two in the sketch, and the person picked both.

## Confirmation

`mise run test:wheel` checks in `tests/use_refused.bats` that execution refuses a fixture that yields before any fixture runs.
It checks a fixture through one fixture and through two, two such fixtures in one case, and a `yield` that never runs.
It checks that a fixture under `@contextmanager`, and a fixture that returns a generator, pass.
[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) refuses a stock whose method yields, and that refusal stays.
[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) refuses a `yield` in a test's own body.

## Evidence

- **[flaskr-pytest-fixtures](../evidence/execution-refuses-a-fixture-whose-function-yields/flaskr-pytest-fixtures/).** The pytest fixtures of the blog tests of Flask's tutorial, flaskr. The benchmark of the form kept them unchanged from the rating of an earlier form.
- **[loguru-pytest-fixtures](../evidence/execution-refuses-a-fixture-whose-function-yields/loguru-pytest-fixtures/).** The two pytest fixtures that loguru's conftest gives its test of the format option. The rating of an earlier form copied them from loguru as they are, and this benchmark kept them unchanged.
- **[prototype-runner](../evidence/execution-refuses-a-fixture-whose-function-yields/prototype-runner/).** The runner of a throwaway prototype of the test form, and the module that a test imports. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
- **[yield-fixture-decision](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-fixture-decision/).** The agent's resolution of [Does purba refuse a fixture whose function yields?](https://github.com/kalonji-tools/purba/issues/1499), as it read on 2026-12-13. It gives the facts that the person weighed, with what the runner of the form prototype and pyright do with such a fixture.
- **[yield-forms-probe](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-forms-probe/).** The agent's probe on the pull request [docs(decisions): record the refusal of a fixture that yields](https://github.com/kalonji-tools/purba/pull/1514), as it read on 2026-12-13. It runs a generator function and a function under `@contextmanager` on CPython 3.12.15, and shows when the rest after a `yield` runs.
- **[yield-line-rating](../evidence/execution-refuses-a-fixture-whose-function-yields/yield-line-rating/).** The agent's resolution of [Rate blind the line of a fixture that yields, and the lines of a `restore`, a `discard` or a fingerprint after `restore` that raises](https://github.com/kalonji-tools/purba/issues/1534), as it read on 2026-12-14. It gives the scores of three raters, and the strong and weak points that they wrote.
- **[async-fixture-lines-rating](../evidence/execution-refuses-a-fixture-whose-function-yields/async-fixture-lines-rating/).** The agent's resolution of [Rate blind the lines of an async fixture, of a coroutine that a fixture or a stock's method gives, of a key that a fixture does not take, of `stock-parameter-set`, of a deeper fixture that yields, and of a value by position in another file](https://github.com/kalonji-tools/purba/issues/1558), as it read on 2026-12-16. It gives the lines that the person picked, with the line of a deeper fixture that yields.
