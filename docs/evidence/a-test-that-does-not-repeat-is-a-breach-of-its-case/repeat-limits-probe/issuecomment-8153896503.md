## Probe: an extra run whose process dies before its reading

The wheel is the one of [the first probe](https://github.com/kalonji-tools/purba/pull/1919#issuecomment-8153731753): the prototype, `proto/1918-line-fixes` at `ec0c2ae2`, on Linux with CPython 3.12.15. The switches turn on the agreed rule. "main's rule" is the same wheel with the switches off.

- **The extra run counts as one that raised, so the case gets `[not-repeatable]`.** The line names no exception and gives no hint, because the process left none to name.

```text
$ PURBA=<that purba> bash run.sh
== the agreed rule
test_dies.py::test_dies_on_its_second_run passed
test_dies.py::test_dies_on_its_second_run project error: [not-repeatable] assert runs < 9 holds, and raises when purba runs the test again
1 case: 1 passed; 1 project error
[exit 4]
== main's rule
test_dies.py::test_dies_on_its_second_run project error: [readings-differ] assert runs < 9 holds after the expectations before it, and raises when read alone
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
[exit 4]
```

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# PURBA=<purba> bash run.sh: a test whose process dies in each run after the first
export PYTHONDONTWRITEBYTECODE=1
echo "== the agreed rule"
PROBE_LOG=$(mktemp -u) PURBA_PROTO_TELL=again PURBA_PROTO_SWAP=1 PURBA_PROTO_WORDS=full "${PURBA:?}" test_dies.py
echo "[exit $?]"
echo "== main's rule"
PROBE_LOG=$(mktemp -u) "$PURBA" test_dies.py
echo "[exit $?]"
```

</details>

<details><summary><code>test_dies.py</code></summary>

```python
import os
import pathlib
import signal
import threading


# A thread alive at the first expectation makes a replay read the second one.
def test_dies_on_its_second_run():
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    log = pathlib.Path(os.environ["PROBE_LOG"])
    log.touch()
    runs = len(log.read_text())
    log.write_text("x" * (runs + 1))
    os.kill(os.getpid(), {0: 0}.get(runs, signal.SIGKILL))
    assert runs == 0
    assert runs < 9
```

</details>

The folder also holds a `pyproject.toml` with an empty `[tool.purba]`.

Assisted-by: Claude:claude-opus-5-6
