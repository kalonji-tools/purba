## Probe: a hook of a library takes a replay

J3 of [post pass 2](https://github.com/kalonji-tools/purba/pull/1348#issuecomment-7292403688) asks what a hook of a library prints when it takes a replay. This probe runs on build C of the rating, a wheel built from [`de826d50`](https://github.com/kalonji-tools/purba/commit/de826d5060c00d3769c6a235a3bc0c69295e34e3) with `PURBA_PROTO_WORDS=C`. That build prints the words of this pull request. The test is [the replay case of `tests/kinds.bats`](https://github.com/kalonji-tools/purba/blob/797e9a4d9297bd3963317ab61efe4d5947631aff/tests/kinds.bats#L584-L609), with its hook moved into a library. `PYTHONPATH` stands in for an installed library, since a test module cannot import a file beside it yet.

```text
$ cat lib/helper.py
import os

forks = []


def reap_from_the_second_fork():
    forks.append(1)
    if len(forks) >= 2:
        os.waitpid(-1, 0)


os.register_at_fork(after_in_parent=reap_from_the_second_fork)
$ cat test_lost.py
import os
import signal
import threading

import helper


def end_a_replay():
    {True: lambda: os.kill(os.getpid(), signal.SIGKILL), False: lambda: None}[
        os.path.exists("flag")
    ]()
    open("flag", "w").close()
    return 2


def test_replayed():
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = end_a_replay()
    assert got == 2
    assert got == 3
$ PYTHONPATH=lib purba test_lost.py
test_lost.py::test_replayed project error: [reaped] a wait in the module took the process that purba forked to read assert got == 3 alone; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit 4
```

A hook of a library gets the line of a hook of the module: for a fork, `a wait in the test or its module` ([`redteam.txt` C5](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/ratings/redteam.txt)), and for a replay, `a wait in the module`.

Assisted-by: Claude:claude-opus-5-5
