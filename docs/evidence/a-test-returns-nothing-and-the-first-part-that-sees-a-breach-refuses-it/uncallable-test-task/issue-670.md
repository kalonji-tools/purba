## Task

**Selection names each test that purba cannot call as a project error for that test alone.**
File: `crates/selection/src/lib.rs`, and the parts that carry the error to reporting.

**Done when** a module that holds `async def test_a`, `def test_b(): yield`, `def test_c(x)` and a passing `test_d` gives a project error for each of `test_a`, `test_b` and `test_c`, which names the reason, and `test_d` passes. No test of the three is called.

## What it does today

[A failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/d369fee/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) says that selection sees an `async` test, a generator test, and a test with a parameter that nothing fills, and that each is a project error for that test alone.

With the wheel built from `main` at `d369fee`, the process exits 4:

```
test_uncallable.py::test_a unknown: no assert ran
test_uncallable.py::test_b unknown: no assert ran
test_uncallable.py::test_c raised: TypeError: test_c() missing 1 required positional argument: 'x'
test_uncallable.py::test_d passed
4 tests: 1 passed, 0 failed, 1 raised, 2 unknown, 0 errors
```

stderr also holds `RuntimeWarning: coroutine 'test_a' was never awaited`.
[Selection](https://github.com/kalonji-tools/purba/blob/d369fee/crates/selection/src/lib.rs#L59-L60) takes every `def test*`, and reads neither its decorators, its parameters nor its body.
Execution finds `test_c` by its call, so its line reads as a test that raised.

The same wheel, on shapes that a check of the text must tell apart:

| the test | prints |
|---|---|
| `def test(): assert True` then `if False: yield` | `unknown: no assert ran` |
| `def test(): yield from ()` | `unknown: no assert ran` |
| `async def test(): yield` | `unknown: no assert ran` |
| `def test():` with `yield` only in a nested `def` or a `lambda` | `passed` |
| `def test(x=1)`, `def test(*args, **kwargs)` | `passed` |
| `def test(*, k)`, `def test(a, /)` | `raised: TypeError: … missing 1 required … argument` |
| `@sync async def test()`, `@sync def test(x)`, where `sync` returns a function that takes no argument | `passed` |
| `@contextlib.contextmanager def test(): yield` | `unknown: no assert ran` |
| `def test_t(x)`, then `def test_t(): assert True` | `passed`, at the place of the first `def` |
| `def test_t(): assert True`, then `def test_t(x)` | `raised: TypeError: …` |

## Out of scope

- A test whose name is bound to something that is not a function. Execution sees it, as the kinds record says.
- The text of the line. Reporting renders it.

## Where it came from

[Does purba refuse each error at the earliest part that can see it?](https://github.com/kalonji-tools/purba/issues/608#issuecomment-6423209379) measured it, in round 2.

Assisted-by: Claude:claude-opus-5-5
