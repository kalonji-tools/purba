## Probe: where the extra runs name the wrong cause, and what they never see

The wheel is built from the prototype, `proto/1918-line-fixes` at `ec0c2ae2`, on Linux with CPython 3.12.15. The switches turn on the agreed rule: three pairs, with the second one reversed. "With main's rule" is the same wheel with the switches off.

- **A test that repeats gets `[not-repeatable]` where a function of `os.register_at_fork` changes what an expectation reads.** It did so in 20 of 20 runs, for a function of the test and for one of a library. A fork of the case reads the expectation alone first, so the function runs there. Each extra run is a replay, and the function does not run in it.
- **A test with one expectation gets no line.** purba reads the first expectation of a test once, so no second reading can differ. `test_first.py` shows the same for a test of two expectations, where only the first one draws.
- **The order of a `set` of strings gives no line,** in 40 runs.
- **A long value makes a long line:** 608 characters, for a value of 400.

```text
$ git -C purba log -1 --format=%h
ec0c2ae2
$ maturin build --out wheel    # then installed into a new environment
$ PURBA=<that purba> bash run.sh
== test_hook.py, 20 runs
     20 test_hook.py::test_a_hook_of_a_library passed
     20 test_hook.py::test_a_hook_of_a_library project error: [not-repeatable] assert pool.open_connections == ["db"] holds, and does not hold when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
     20 test_hook.py::test_a_hook_of_the_test passed
     20 test_hook.py::test_a_hook_of_the_test project error: [not-repeatable] assert seen == [] holds, and does not hold when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
== test_hook.py, 20 runs, with main's rule
     20 test_hook.py::test_a_hook_of_a_library project error: [readings-differ] assert pool.open_connections == ["db"] holds after the expectations before it, and not when read alone
     20 test_hook.py::test_a_hook_of_the_test project error: [readings-differ] assert seen == [] holds after the expectations before it, and not when read alone
== test_one.py, 40 runs
     23 test_one.py::test_one_expectation failed
     17 test_one.py::test_one_expectation passed
== test_first.py, 40 runs
     20 test_first.py::test_only_the_first_expectation_draws failed
     20 test_first.py::test_only_the_first_expectation_draws passed
== test_set.py, 40 runs
     28 test_set.py::test_the_first_name failed
     12 test_set.py::test_the_first_name passed
== test_long.py, 1 run: the length of each line, and its start
38 test_long.py::test_a_long_value passed
608 test_long.py::test_a_long_value project error: [not-repeatable] assert runs == "" holds, and reads '
33 1 case: 1 passed; 1 project error
```

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# Counts the lines of each test on the prototype wheel, five modules side by side.
# Usage: PURBA=<command> bash run.sh
cd "$(dirname "$0")" || exit 1
export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_TELL=again PURBA_PROTO_SWAP=1 PURBA_PROTO_WORDS=full
d=$(mktemp -d)
count() { for _ in $(seq "$2"); do "$PURBA" "$1" 2>&1 | grep '::'; done | sort | uniq -c; }
{ echo '== test_hook.py, 20 runs'; count test_hook.py 20; } >"$d/1" &
{ echo "== test_hook.py, 20 runs, with main's rule"; unset PURBA_PROTO_TELL PURBA_PROTO_SWAP PURBA_PROTO_WORDS; count test_hook.py 20; } >"$d/2" &
{ echo '== test_one.py, 40 runs'; count test_one.py 40; } >"$d/3" &
{ echo '== test_first.py, 40 runs'; count test_first.py 40; } >"$d/4" &
{ echo '== test_set.py, 40 runs'; count test_set.py 40; } >"$d/5" &
{ echo '== test_long.py, 1 run: the length of each line, and its start'; PROBE_LOG="$d/log" "$PURBA" test_long.py | awk '{print length($0), substr($0, 1, 100)}'; } >"$d/6" &
wait
cat "$d"/[1-6]; rm -rf "$d"
```
</details>

<details><summary><code>pool.py</code></summary>

```python
import os

open_connections = []
os.register_at_fork(after_in_child=open_connections.clear)
```
</details>

<details><summary><code>test_hook.py</code></summary>

```python
import os

import pool


def test_a_hook_of_the_test():
    seen = []
    os.register_at_fork(after_in_child=lambda: seen.append(1))
    total = 1 + 1
    assert total == 2
    assert seen == []


def test_a_hook_of_a_library():
    pool.open_connections.append("db")
    total = 1 + 1
    assert total == 2
    assert pool.open_connections == ["db"]
```
</details>

<details><summary><code>test_one.py</code></summary>

```python
import uuid


def test_one_expectation():
    got = uuid.uuid4().int % 2
    assert got == 0
```
</details>

<details><summary><code>test_first.py</code></summary>

```python
import uuid


def test_only_the_first_expectation_draws():
    got = uuid.uuid4().int % 2
    fixed = 1 + 1
    assert got == 0
    assert fixed == 2
```
</details>

<details><summary><code>test_set.py</code></summary>

```python
def test_the_first_name():
    names = {"ada", "bob", "cy", "dee"}
    first = list(names)[0] == "ada"
    total = 1 + 1
    assert total == 2
    assert first is True
```
</details>

<details><summary><code>test_long.py</code></summary>

```python
import os
import pathlib
import threading


# A thread alive at the first expectation makes a replay read the second one.
def test_a_long_value():
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    log = pathlib.Path(os.environ["PROBE_LOG"])
    log.touch()
    runs = log.read_text()
    log.write_text(runs + "x" * 400)
    total = 1 + 1
    assert total == 2
    assert runs == ""
```
</details>

`pyproject.toml` holds `[tool.purba]` alone.

Assisted-by: Claude:claude-opus-5-6
