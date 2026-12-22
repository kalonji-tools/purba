## Probe: a value that a loop built, in a test's own `asyncio.run`, on three CPython builds

[The probe of #1482, part 3](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) names no CPython version. This run repeats its script, copied from that comment with no change, and names each build. Linux 7.3.6, 2026-12-13T10:56Z. The script imports nothing of purba.

```
$ python -I loops.py
```

| build | `sys.version` | `sys.abiflags` |
|---|---|---|
| uv CPython 3.13.13 | `3.13.13 (main, May  4 2026, 21:09:13) [Clang 22.1.3 ]` | `''` |
| uv CPython 3.14.4 | `3.14.4 (main, Apr 14 2026, 14:26:14) [Clang 22.1.3 ]` | `''` |
| uv CPython 3.14.10, free-threaded | `3.14.10 free-threading build (main, Oct 26 2026, 14:06:35) [Clang 23.1.3 ]` | `'t'` |

Each build prints the same two lines, apart from its paths:

```
own loop : RuntimeError: Task <Task pending name='Task-4' coro=<use_it() running at loops.py:10> cb=[_run_until_complete_cb() at <uv>/lib/python3.14/asyncio/base_events.py:181]> got Future <Future pending> attached to a different loop
case loop: RuntimeError: Task <Task pending name='Task-8' coro=<use_it() running at loops.py:10> cb=[_run_until_complete_cb() at <uv>/lib/python3.14/asyncio/base_events.py:181]> got Future <Future pending> attached to a different loop
```

**Result:** on each build, a value that a loop built fails in a test's own `asyncio.run`, whether that loop closed or stayed open.

Not checked: macOS, and a real pool library.

Assisted-by: Claude:claude-opus-5-5
