## Probe: a fork that reads otherwise than a replay

The wheel is the one of [the first probe](https://github.com/kalonji-tools/purba/pull/1919#issuecomment-8153731753): the prototype, `proto/1918-line-fixes` at `ec0c2ae2`, on Linux with CPython 3.12.15. The switches turn on the agreed rule.

- **A test that repeats gets the line with no function of `os.register_at_fork` too.** The pool of `pidpool.py` drops what it holds when `os.getpid()` changed. Extra run 2, the replay that reads alone, ended the search, so only the fork read otherwise.
- **A function that `after_in_parent` registers gives the line too, and one that `before` registers gives none.** The case itself fails in both.
- **A cause that is fixed for the life of a process can give the line,** where each process has its own, such as its pid.
- **Where only the fork raised, the line names no exception,** because a fork that reads alone sends purba only its exit code. That is 11 of the 35 lines with `raises`.

```text
$ PURBA=<that purba> bash run.sh
== test_pidpool.py, 20 runs
     20 test_pidpool.py::test_the_pool_holds_one passed
     20 test_pidpool.py::test_the_pool_holds_one project error: [not-repeatable] assert pool.size() == 1 holds, and does not hold when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
== test_before.py, 20 runs
     20 test_before.py::test_a_before_hook failed
     20 test_before.py::test_an_after_in_parent_hook failed
     20 test_before.py::test_an_after_in_parent_hook project error: [not-repeatable] assert seen == [] does not hold, and holds when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
== test_pid.py, 40 runs
     23 test_pid.py::test_an_even_pid failed
     17 test_pid.py::test_an_even_pid passed
     14 test_pid.py::test_an_even_pid project error: [not-repeatable] assert os.getpid() % 2 == 0 does not hold, and holds when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
      2 test_pid.py::test_an_even_pid project error: [not-repeatable] assert os.getpid() % 2 == 0 holds, and does not hold when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
      8 test_pid.py::test_an_even_pid project error: [not-repeatable] assert os.getpid() % 2 == 0 holds, and reads 1 when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
== test_raise.py, 100 runs
     57 test_raise.py::test_a_reading_that_raises passed
     24 test_raise.py::test_a_reading_that_raises project error: [not-repeatable] assert zero(uuid.uuid4().int % 2) == 0 holds, and raises ValueError when purba runs the test again
     11 test_raise.py::test_a_reading_that_raises project error: [not-repeatable] assert zero(uuid.uuid4().int % 2) == 0 holds, and raises when purba runs the test again
     43 test_raise.py::test_a_reading_that_raises raised: ValueError: x
== test_pidpool.py, 1 run: which extra run ended the search
proto again: Run, 2 more runs, 22.5 ms
1 case: 1 passed; 1 project error
```

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# PURBA=<purba> bash run.sh: a fork that reads otherwise than a replay, under the agreed rule
export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_TELL=again PURBA_PROTO_SWAP=1 PURBA_PROTO_WORDS=full
: "${PURBA:?}"
export PURBA
many() { echo "== $1, $2 runs"; seq "$2" | xargs -P 4 -I{} sh -c "\"\$PURBA\" $1 2>&1 | grep ::" | sort | uniq -c; }
many test_pidpool.py 20
many test_before.py 20
many test_pid.py 40
many test_raise.py 100
echo "== test_pidpool.py, 1 run: which extra run ended the search"
PURBA_PROTO_STATS=1 "$PURBA" test_pidpool.py 2>&1 | grep -v ::
```

</details>

<details><summary><code>pidpool.py</code></summary>

```python
import os


class Pool:
    """Drops its connections in a forked process, as redis-py's pool does."""

    def __init__(self):
        self.pid = os.getpid()
        self.held = ["db"]

    def size(self):
        if self.pid != os.getpid():
            self.pid = os.getpid()
            self.held = []
        return len(self.held)
```

</details>

<details><summary><code>test_pidpool.py</code></summary>

```python
import pidpool


def test_the_pool_holds_one():
    pool = pidpool.Pool()
    total = 1 + 1
    assert total == 2
    assert pool.size() == 1
```

</details>

<details><summary><code>test_before.py</code></summary>

```python
import os


def test_a_before_hook():
    seen = []
    os.register_at_fork(before=lambda: seen.append(1))
    total = 1 + 1
    assert total == 2
    assert seen == []


def test_an_after_in_parent_hook():
    seen = []
    os.register_at_fork(after_in_parent=lambda: seen.append(1))
    total = 1 + 1
    assert total == 2
    assert seen == []
```

</details>

<details><summary><code>test_pid.py</code></summary>

```python
import os


def test_an_even_pid():
    total = 1 + 1
    assert total == 2
    assert os.getpid() % 2 == 0
```

</details>

<details><summary><code>test_raise.py</code></summary>

```python
import uuid


def zero(n):
    if n:
        raise ValueError("x")
    return n


def test_a_reading_that_raises():
    total = 1 + 1
    assert total == 2
    assert zero(uuid.uuid4().int % 2) == 0
```

</details>

The folder also holds a `pyproject.toml` with an empty `[tool.purba]`.

Assisted-by: Claude:claude-opus-5-6
