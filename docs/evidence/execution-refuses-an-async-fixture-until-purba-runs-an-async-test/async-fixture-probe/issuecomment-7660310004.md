## Probe: what an async fixture does today, and what moving the risk does to the order of design

Four questions, each run once on Linux 7.3.6:

1. What does the 1015 runner do with a test whose fixture is an `async def`?
2. Does a type checker see it?
3. Does a value that an async fixture builds work in a test that drives its own loop?
4. Does the order of design change when the risk that an async fixture leaves its loop or its task lands on execution?

### 1. The 1015 runner at `7d7d4d03`

`run.py` and `cases.py` from `prototypes/1015-form/` at `7d7d4d03`, CPython 3.13.13 (GIL build), `PYTHONPATH=<runner> python -W default run.py <file>`.

`test_async_fixture.py`:

```python
"""#1482 probe: what the 1015 runner does with an async fixture, at 7d7d4d03."""

import asyncio
import os

from cases import use


async def pool() -> int:
    return 41


async def marker() -> None:
    open("marker.txt", "w").close()


async def waits() -> int:
    await asyncio.sleep(0)
    return 1


async def stream():
    yield 1


def lazy():
    return pool()


def test_value(db: int = use(pool)) -> None:
    got = type(db).__name__
    assert got == "int"


def test_setup_ran(_: None = use(marker)) -> None:
    got = os.path.exists("marker.txt")
    assert got is True


def test_await_in_fixture(n: int = use(waits)) -> None:
    got = type(n).__name__
    assert got == "int"


def test_async_generator(x: int = use(stream)) -> None:
    got = type(x).__name__
    assert got == "int"


def test_sync_factory_returns_coroutine(x: int = use(lazy)) -> None:
    got = type(x).__name__
    assert got == "int"


def test_value_unused(db: int = use(pool)) -> None:
    got = 1 + 1
    assert got == 2
```

Each case fails, because the runner compares the type of each input with the type that the test declares. The line of one case:

```
 test_value  (test_async_fixture.py:30)
   ✗ test_value › inputs   test_async_fixture.py:30
       what      the fixture of db gives a coroutine, and the test declares int
   ⊘ test_value › got == 'int'   blocked: an input was not built
       output    run.py:2711: RuntimeWarning: coroutine 'pool' was never awaited
                   in_case(case, run)
                 RuntimeWarning: Enable tracemalloc to get the object allocation traceback
...
══ 6 cases: 0 passed · 6 failed · 0 refused · 0 blocked   (0 checks held) · seed 123420 · slowest test_value (test_async_fixture.py:30) 0.01 s
```

The async generator and the sync factory that gives a coroutine fail the same way: "gives an async_generator" and "gives a coroutine".

`test_untyped.py`, the same fixture with no type and with `object`:

```python
"""#1482 probe: an async fixture with no type, or a wide type, on the input."""

from cases import use


async def pool() -> int:
    return 41


def test_untyped(db=use(pool)) -> None:
    got = 1 + 1
    assert got == 2


def test_object(db: object = use(pool)) -> None:
    got = 1 + 1
    assert got == 2
```

```
── test_untyped.py
 test_untyped  (test_untyped.py:10)
   ✓ test_untyped › got == 2   2
 test_object  (test_untyped.py:15)
   ✓ test_object › got == 2   2
══ 2 cases: 2 passed · 0 failed · 0 refused · 0 blocked   (2 checks held) · seed 851507 · slowest test_untyped (test_untyped.py:10) 0.01 s
```

**Result:** the body of an async fixture never runs. The runner catches it only through the type that the test declares. With no type, or with `object`, both cases pass, and no warning shows. No record on `main` compares an input with its declared type: [a type checker sees a fixture of the wrong type](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L35).

### 2. pyright 1.1.414, strict, on both files, with the `cases.py` of `7d7d4d03`

```
test_async_fixture.py
  test_async_fixture.py:30:26 - error: Expression of type "CoroutineType[Any, Any, int]" cannot be assigned to parameter of type "int"
  test_async_fixture.py:35:30 - error: Expression of type "CoroutineType[Any, Any, None]" cannot be assigned to parameter of type "None"
  test_async_fixture.py:40:36 - error: Expression of type "CoroutineType[Any, Any, int]" cannot be assigned to parameter of type "int"
  test_async_fixture.py:45:35 - error: Expression of type "AsyncGenerator[Literal[1], Any]" cannot be assigned to parameter of type "int"
  test_async_fixture.py:50:50 - error: Expression of type "CoroutineType[Any, Any, int]" cannot be assigned to parameter of type "int"
  test_async_fixture.py:55:33 - error: Expression of type "CoroutineType[Any, Any, int]" cannot be assigned to parameter of type "int"
test_untyped.py
  test_untyped.py:10:18 - error: Type annotation is missing for parameter "db" (reportMissingParameterType)
7 errors, 0 warnings, 0 informations
```

**Result:** pyright flags each typed input. It passes `db: object = use(pool)`, and flags the untyped input only for its missing type.

### 3. A value that an async fixture builds, in a test that drives its own loop

```python
"""#1482: a value an async fixture built, used by a sync test that drives asyncio.run itself."""
import asyncio


async def pool() -> asyncio.Future[int]:  # stands for a loop-bound value, as a pool
    return asyncio.get_running_loop().create_future()


async def use_it(fut: asyncio.Future[int]) -> int:
    return await asyncio.wait_for(fut, 0.1)


def test(db: asyncio.Future[int]) -> str:
    try:
        asyncio.run(use_it(db))
    except Exception as e:  # the probe prints what a tester would read
        return f"{type(e).__name__}: {e}"
    return "ok"


own = asyncio.run(pool())  # BUILD · OWN LOOP: the loop closes after the build
print("own loop :", test(own))
loop = asyncio.new_event_loop()  # BUILD · CASE LOOP: the loop stays open for the case
case = loop.run_until_complete(pool())
print("case loop:", test(case))
```

```
own loop : RuntimeError: Task <Task pending name='Task-4' coro=<use_it() running at loops.py:10> cb=[_run_until_complete_cb() at asyncio/base_events.py:181]> got Future <Future pending> attached to a different loop
case loop: RuntimeError: Task <Task pending name='Task-8' coro=<use_it() running at loops.py:10> cb=[_run_until_complete_cb() at asyncio/base_events.py:181]> got Future <Future pending> attached to a different loop
```

**Result:** whether the loop that built the value closes or stays open, the test's own `asyncio.run` makes a new loop, and the value fails on it.

### 4. The order of design, with the risk on execution

`scripts/order-of-design.sh` in a clone of `main` at `f61de8eb`. `--check` exits 0 on `main` as it is. Then `LANDSCAPE.md` L174 and [the row of the risk in the record of the order, L71](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md?plain=1#L71) say execution in place of fixtures.

On `main`:

```
1. fixtures, by score: fixtures 15, assertion 0, reporting 0
2. assertion, by what waits on it: assertion 12, reporting 6
3. execution, by score: execution 6, reporting 0
4. dispatch, by score: dispatch 9, reporting 0
5. reporting, alone
6. command, alone
```

With the risk on execution:

```
1. fixtures, by score: fixtures 9, assertion 0, reporting 0
2. assertion, by what waits on it: assertion 18, reporting 6
3. execution, by score: execution 12, reporting 0
4. dispatch, by score: dispatch 9, reporting 0
5. reporting, alone
6. command, alone
```

**Result:** the order does not change. The script rewrote no line of the order section.

Not checked:

- ty, and mypy.
- A real pool library. An `asyncio.Future` stood in for a value bound to a loop.
- Why no "never awaited" warning shows in the two cases of `test_untyped.py`.
- macOS.

Assisted-by: Claude:claude-opus-5-5
