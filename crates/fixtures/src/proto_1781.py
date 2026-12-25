"""PROTOTYPE proto/1781, throwaway: runs an async test, and its async fixtures.

PURBA_PROTO_TASK: `one` (default) builds each async input, awaits the test, in
one task of one loop; `phase` runs each top-level input, then the test, in a
task of its own on one loop; `loop` runs each on a loop of its own.
PURBA_PROTO_LOOP=early: the case's process opens the loop before purba lists
its descriptors. PURBA_PROTO_FACTORY=uvloop: the loop is uvloop's.
"""

import asyncio
import inspect
import os

_memo = {}
_early = None


def early():
    global _early
    _early = asyncio.new_event_loop()


def _factory():
    if os.environ.get("PURBA_PROTO_FACTORY") == "uvloop":
        import uvloop

        return uvloop.new_event_loop
    if _early is not None:
        return lambda: _early
    return None


async def _value(value):
    if not inspect.iscoroutine(value):
        return value
    key = id(value)
    if key not in _memo:
        _memo[key] = (value, await value)
    return _memo[key][1]


async def _resolved(args, kwargs):
    args = [await _value(a) for a in args]
    kwargs = {k: await _value(v) for k, v in kwargs.items()}
    return args, kwargs


async def deferred(function, args, kwargs):
    args, kwargs = await _resolved(args, kwargs)
    return await function(*args, **kwargs)


def holds_coroutine(args, kwargs):
    return any(inspect.iscoroutine(v) for v in (*args, *kwargs.values()))


async def _case(test, args, kwargs):
    args, kwargs = await _resolved(args, kwargs)
    return await test(*args, **kwargs)


def run(test, args, kwargs):
    mode = os.environ.get("PURBA_PROTO_TASK", "one")
    if mode == "loop":
        args = [asyncio.run(_value(a)) for a in args]
        kwargs = {k: asyncio.run(_value(v)) for k, v in kwargs.items()}
        return asyncio.run(test(*args, **kwargs))
    with asyncio.Runner(loop_factory=_factory()) as runner:
        if mode == "phase":
            args = [runner.run(_value(a)) for a in args]
            kwargs = {k: runner.run(_value(v)) for k, v in kwargs.items()}
            return runner.run(test(*args, **kwargs))
        return runner.run(_case(test, args, kwargs))
