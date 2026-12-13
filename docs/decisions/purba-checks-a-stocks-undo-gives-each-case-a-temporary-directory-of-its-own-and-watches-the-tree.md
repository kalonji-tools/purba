# purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree

## Context and Problem Statement

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), so a case gets a copy of each value in memory.
A file, a database or a socket is no copy, so each case reaches the same one.
No record says what the fixture of a [stock](../../CONTEXT.md#stock) owes purba, or what purba checks of a stock after a case.

| fact | source |
|---|---|
| a fork copies each value in memory for each case, and copies no file, database server or socket, so each case reaches the same one | [the question of an input that tests share outside their process](https://github.com/kalonji-tools/purba/issues/692) |
| no surveyed tool checks that an undo restored the content of a shared state; Go and JUnit fail the test that owned a temporary directory when they cannot delete it | [the research of shared state, L21-L22](https://github.com/kalonji-tools/purba/blob/833a5b44/research/shared-state.md?plain=1#L21-L22) |
| by default, every surveyed runner names the test that read a leaked state, and not the test that wrote it | [the same, L38](https://github.com/kalonji-tools/purba/blob/833a5b44/research/shared-state.md?plain=1#L38) |
| two tools that hunt the test that leaks named an innocent test when the leak was a file that an earlier test left | [the same, L41-L43](https://github.com/kalonji-tools/purba/blob/833a5b44/research/shared-state.md?plain=1#L41-L43) |
| no record on `main`, and no word of `CONTEXT.md`, names `Samples`, `Checkpoints`, `Fingerprints` or a fingerprint | [the probe of the fingerprints](https://github.com/kalonji-tools/purba/pull/1453#issuecomment-7599809382) |
| after a case, the 1015 runner fails the case over a stock only when `restore` or `discard` raises | [`run.py` L2598-L2612 at `a112c624`](https://github.com/kalonji-tools/purba/blob/a112c624/prototypes/1015-form/run.py#L2598-L2612) |
| the runner of the prototype refuses a `Checkpoints` stock with no `Fingerprints`, fails a case whose `restore` leaves the stock changed, blocks a later case on that stock, gives each case a `TMPDIR` of its own, fails a case whose `TMPDIR` it cannot remove, and fails a case that leaves a file in the tree | [the prototype](https://github.com/kalonji-tools/purba/issues/1437#issuecomment-7431417199) |
| the runner at `a112c624` leaves four database files and a locked folder in the `TMPDIR` of the run | [the prototype's README, L66](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/README.md?plain=1#L66) |
| a walk of a tree of 1,214 files takes 6.5 ms; a walk of a purba checkout with its build, 60,848 files, takes 269 ms to 387 ms in two measures; purba walks the tree twice for each case | [the prototype's README, L55-L60](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/README.md?plain=1#L55-L60) |
| a fingerprint of the bytes of a SQLite file differs after a `restore` that put back each row; a fingerprint of the rows holds, and costs 16 to 32 times more | [the prototype](https://github.com/kalonji-tools/purba/issues/1437#issuecomment-7431417199) |
| with 5 as best, raters scored the lines of the prototype 5.00 on a shared file with an undo and 4.33 on two leaks, the lines of pytest 4.00 and 3.00, and the lines of oxitest 2.00 and 2.00 | [the blind rating](https://github.com/kalonji-tools/purba/issues/1438#issuecomment-7436457590), and [its README, L11](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md?plain=1#L11) |
| each rater asked what changed in the stock, and which fixture wrote the file that a case left | [the rating's README, L26-L29](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md?plain=1#L26-L29) |
| of the 13 fingerprints of the prototype, 9 return a sha256 hash, 1 returns the bytes of a file, 2 return a sorted list and 1 returns a dict; only the dict can name the key that changed | [the probe of the fingerprints](https://github.com/kalonji-tools/purba/pull/1453#issuecomment-7599809382), and [the answer of that question, item 2](https://github.com/kalonji-tools/purba/issues/692#issuecomment-7437032417) |
| purba's stub, `purba.pyi`, declares `skip_if` alone | [`purba.pyi` at `a8e13661`](https://github.com/kalonji-tools/purba/blob/a8e13661/purba.pyi) |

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

`Samples`, `Checkpoints` and `Fingerprints` are a sketch, as `use` is.
purba has no public surface for them yet.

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
  Samples <|-- Stock : one or both
  Checkpoints <|-- Stock : one or both
  note for Fingerprints "taken as a Checkpoints stock opens, before and after each reading, and after restore"
  note for Samples "a new value for each case, discarded after it, not compared after it"
  note for Checkpoints "opened and marked before the case, restored after it, then compared"
```

- **The fixture of a stock is a class that subclasses `Fingerprints`, and `Samples`, `Checkpoints` or both.** `Samples` gives a new value for each case, and discards the value after the case. `Checkpoints` marks the value before the case, and restores the value after the case. `Fingerprints` reads what the stock holds.
- **purba takes the fingerprint of a `Checkpoints` stock as the case opens the stock, and again after `restore`.** Two fingerprints that differ are a breach of the case.
- **The breach names the case, where `restore` sits in the source, and the two fingerprints, as a failed `==` shows its two values.** Only the fingerprint can say what changed. The design in depth of assertion decides the layout.
- **purba blocks a later case that takes the changed stock, directly or through the default of a fixture.** The line of the blocked case names the case that changed the stock, as [a blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) asks. A case that does not take that stock runs.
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
| the fixture of a stock subclasses neither `Samples` nor `Checkpoints` | execution, as the module loads | a project error of each test that takes the stock | none, and no bracket |
| the fixture of a stock subclasses no `Fingerprints` | execution, as the module loads | the same | `stock-without-fingerprints` |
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
- **Where a fingerprint is a hash, the line of the breach shows two strings of hex.** Only a fingerprint that a tester can read says what changed. Nobody measured the memory that such a fingerprint takes for each case.
- **purba does not see a change to a server that no stock names, or a write outside the tree and outside the temporary directory.**
- **purba walks the whole tree twice for each case, and once more after its last replay.** A walk of a built checkout takes the most time. The walk is strict on purpose, as [purba is always strict](purba-is-always-strict.md#decision-outcome) allows. A later issue may relax the walk.
- **A walk charges a case with each file that changed in the tree while the case ran.** Another process can write a file in that time.
- **The walk charges a case with the file of a stock in the tree, when a correct `restore` writes that file.** The walk compares the time of the last change. The charge is a judgement from the rule of the walk. No probe shows the charge.
- **A suppression of `file-left-in-tree` above the test is the tester's way past that charge.** A suppression that purba judges is unused in a run where no case of the test leaves a file. It is then a project error.
- **The line of a file that a case left names the fixtures that the case took, and not the fixture that wrote the file.**
- **A file that a case left stays, so a later case may read it.**
- **A later run does not know that a stock changed.** purba takes the first fingerprint of that run from the changed stock.

## Confirmation

No command checks this record yet.
[Wayfinder: fixtures, the part that builds each input a test names](https://github.com/kalonji-tools/purba/issues/1435) carries `case`, `use` and the bases of a stock as pieces of the kit.
Each piece joins the kit through an issue of its own.
