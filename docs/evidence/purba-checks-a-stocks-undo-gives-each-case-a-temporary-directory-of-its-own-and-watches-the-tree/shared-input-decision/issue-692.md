## Question

**What keeps a test from changing an input that other tests share outside its process?**

```python
class UsersDb(Checkpoints[Path, int], Fingerprints[Path]):   # a stock: its state lives outside the process
    def open(self) -> Path: ...
    def checkpoint(self, value: Path, /) -> int: ...
    def restore(self, value: Path, mark: int, /) -> None: ...  # purba does not check that it restores
    def fingerprint(self, value: Path, /) -> object: ...

def test_insert(db: Path = use(UsersDb)) -> None: ...

def temp_db() -> Path:                                       # no stock: nothing sees the file it leaves
    return Path(tempfile.mkstemp(suffix=".db")[1])

def test_count(db: Path = use(temp_db)) -> None: ...
```

The sketch is in the words of [the 1015 form](https://github.com/kalonji-tools/purba/blob/107b09a6/prototypes/1015-form/FORM.md?plain=1#L158-L167). purba has no public surface for it yet.

## Facts

- **Each case runs in a process of its own, forked from a process that loaded the module once** ([the 1015 form](https://github.com/kalonji-tools/purba/blob/107b09a6/prototypes/1015-form/FORM.md?plain=1#L163-L165)). A value in memory reaches each case as a copy. A file, a database server or a socket is not copied, so each case reaches the same one.
- **A case that only reads a value in memory still copies each page of it,** because a read writes the reference count ([the probe of 2026-11-09](https://github.com/kalonji-tools/purba/issues/692#issuecomment-6748995426)).
- **Fixtures is `use(factory)`, and a stock's samples, checkpoints and fingerprints.** [How does the experiment shape meet the walking skeleton?](https://github.com/kalonji-tools/purba/issues/968#issuecomment-6884183158) retired the catalyst and the reagent.
- **A stock's fixture subclasses `Samples`, `Checkpoints`, or both, and `Fingerprints` or `Checkpoints` for each check** ([L158-L161](https://github.com/kalonji-tools/purba/blob/107b09a6/prototypes/1015-form/FORM.md?plain=1#L158-L161)). The 1015 runner refuses a stock that offers neither, and a check whose reading changed a stock. It refuses an open file, socket, pipe or `mmap` that two checks read.
- **[A record on `main`](https://github.com/kalonji-tools/purba/blob/1b039bf1/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L128) says that purba cannot check what a fixture does with a stock.** A fixture that undoes nothing lets a test change what the next test sees.
- **The 1015 runner does not refuse a fixture that makes a temporary database file as a stock, and the file leaks** ([its review](https://github.com/kalonji-tools/purba/issues/1015#issuecomment-6912914151)).
- **[The landscape](https://github.com/kalonji-tools/purba/blob/1b039bf1/LANDSCAPE.md?plain=1#L172) lands the risk that a fixture reaches a test that never named it on fixtures,** with a high probability and a high impact.

## Decide

1. What a stock's fixture owes purba, and which of it purba checks: for example, whether a fingerprint after `restore` must match the one before the case.
2. Which case's line names a change that leaks to a later case.
3. What purba does with a fixture that changes a state outside the process and declares no stock.

## What changed

This issue was first written on 2026-10-28, in the words of [What is a test's interface: what it takes, what it returns, and what may change around it?](https://github.com/kalonji-tools/purba/issues/689): `@fixture`, `lifetime=`, a teardown after `yield`, a reagent and a catalyst. [How does the experiment shape meet the walking skeleton?](https://github.com/kalonji-tools/purba/issues/968#issuecomment-6884183158) replaced those words, so the sketch and the facts now use the 1015 form. Its first decision, which types prove a value immutable, went with the catalyst. The third decision is new: [the review of the 1015 form](https://github.com/kalonji-tools/purba/issues/1015#issuecomment-6912914151) found the fixture that leaks a file.

Assisted-by: Claude:claude-opus-5-5
