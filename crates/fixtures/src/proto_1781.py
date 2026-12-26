"""PROTOTYPE proto/1828, throwaway: one loop and one task for each case of an
async test.

purba calls each input, each method of a stock, the test and each undo inside
that task, in the order of its build. The loop opens at the first call, after
the case lists its descriptors, and closes after the undo.
PURBA_PROTO_LOOP_FACTORY names the `module:callable` that makes the loop.
"""

import asyncio
import importlib
import inspect
import os
import sys

_open = None
_RUNNERS = os.path.join("asyncio", "runners.py")


def _factory():
    named = os.environ.get("PURBA_PROTO_LOOP_FACTORY")
    if not named:
        return None
    module, _, name = named.partition(":")
    return getattr(importlib.import_module(module), name)


# The calls that run a loop: (function, its file, its coroutine, the words).
_LOOPS = (
    ("run", _RUNNERS, "main", "asyncio.run at {} opens"),
    (
        "run_until_complete",
        os.path.join("asyncio", "base_events.py"),
        "future",
        "loop.run_until_complete at {} runs",
    ),
)


def _own_loop(err):
    """The words of `asyncio.run` or `loop.run_until_complete` inside the
    case's loop, with the line of the call, or `err` when it is another
    error."""
    if type(err) is not RuntimeError or "running" not in str(err):
        return err
    tb, caller, words = err.__traceback__, None, None
    while tb is not None and words is None:
        code = tb.tb_frame.f_code
        for name, file, local, said in _LOOPS:
            if code.co_name == name and code.co_filename.endswith(file):
                coroutine = tb.tb_frame.f_locals.get(local)
                if inspect.iscoroutine(coroutine):
                    coroutine.close()
                words = said
                break
        else:
            caller, tb = tb, tb.tb_next
    if caller is None or words is None:
        return err
    file = os.path.basename(caller.tb_frame.f_code.co_filename)
    named = RuntimeError(
        words.format(f"{file}:{caller.tb_lineno}")
        + " a loop inside the loop of the case: await the coroutine instead"
    )
    caller.tb_next = None
    named.__suppress_context__ = True
    return named.with_traceback(err.__traceback__)


class _Case:
    def __init__(self):
        self.runner = asyncio.Runner(loop_factory=_factory())
        self.loop = self.runner.get_loop()
        self.inbox = asyncio.Queue()
        self.task = self.loop.create_task(self._main())
        sys.modules["__main__"]._purba_task = self.task

    async def _main(self):
        while True:
            try:
                item = await self.inbox.get()
            except asyncio.CancelledError:
                # A stop that lands between two calls has nothing to stop.
                self.task.uncancel()
                continue
            if item is None:
                return
            (function, args, kwargs), out = item
            try:
                value = function(*args, **kwargs)
                if inspect.iscoroutinefunction(function):
                    value = await value
            except BaseException as err:
                if isinstance(err, asyncio.CancelledError):
                    self.task.uncancel()
                out.set_exception(_own_loop(err))
            else:
                out.set_result(value)


def in_task(function, args, kwargs=None):
    """Calls `function` in the task of the case, and awaits it when it is a
    coroutine function."""
    global _open
    if _open is not None and _open.loop.is_running():
        # A call from inside the task, such as the undo at the end of a replay,
        # which ends at its expectation, inside the test.
        if inspect.iscoroutinefunction(function):
            raise RuntimeError(
                f"purba cannot await {function.__qualname__} at the end of a "
                "replay, inside the test"
            )
        return function(*args, **(kwargs or {}))
    if _open is None or _open.task.done():
        _open = _Case()
    case = _open
    out = case.loop.create_future()
    case.inbox.put_nowait(((function, args, kwargs or {}), out))
    main = sys.modules["__main__"]
    try:
        case.loop.run_until_complete(out)
    except KeyboardInterrupt:
        # An interrupt cancels the task, so the test's own `finally` runs in
        # it, then purba sees the interrupt.
        if not out.done():
            case.task.cancel()
            try:
                case.loop.run_until_complete(out)
            except BaseException:
                pass
        raise
    except asyncio.CancelledError:
        if getattr(main, "_purba_timed", False):
            limit = getattr(main, "LIMIT", "?")
            raise main.TimeLimit(
                f"the test ran past its time limit of {limit} ms, and purba "
                "cancelled its task"
            ) from None
        raise
    return out.result()


def wrap(function):
    return lambda *args, **kwargs: in_task(function, args, kwargs)


def close():
    """Ends the task, then closes the loop, which cancels each task left."""
    global _open
    case, _open = _open, None
    if case is None:
        return
    if not case.task.done():
        case.inbox.put_nowait(None)
        try:
            case.loop.run_until_complete(case.task)
        except Exception:
            pass
    sys.modules["__main__"]._purba_task = None
    case.runner.close()
