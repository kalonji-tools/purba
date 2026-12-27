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
# PROTOTYPE proto/693: what the end of a case does with a task it left.
_STRAY = os.environ.get("PURBA_PROTO_STRAY", "breach")
# The wait of the check of a child, in seconds.
_WAIT = 0.1
# The words of a line of `breach`: `defined` names the coroutine and the line
# where it is defined; `started` names the line that started the task.
_WORDS = os.environ.get("PURBA_PROTO_STRAY_WORDS", "started")
# When `breach` looks for tasks left: `one` after the undo of the stocks;
# `two` also as the test returns, for each task that the test started.
_CHECKS = os.environ.get("PURBA_PROTO_STRAY_CHECKS", "two")
# When the `started` words place a task that the test left, which the case's
# task cancelled as the test returned: `case`, "at the end of the case", as
# rated; `returned`, "when the test returned".
_RETURN = os.environ.get("PURBA_PROTO_STRAY_RETURN", "returned")
_calling_test = False
_ASYNCIO = os.path.dirname(asyncio.__file__)


def _shown(path):
    """`path` from the folder of the run, or from `site-packages`."""
    if not os.path.isabs(path):
        return path
    here = os.path.relpath(path)
    if not here.startswith(".."):
        return here
    _, packages, rest = path.partition("site-packages" + os.sep)
    return rest if packages else os.path.basename(path)


def _start(frame):
    """`<file>:<line>` of the first frame from `frame` out that sits in the
    tester's files, else of the first one outside asyncio and this module."""
    first = None
    while frame is not None:
        path = frame.f_code.co_filename
        ours = path.startswith(_ASYNCIO) or path == "task.py" or path == __file__
        if not ours:
            if first is None:
                first = frame
            here = not os.path.isabs(path) or not os.path.relpath(path).startswith("..")
            if here and "site-packages" not in path:
                return f"{_shown(path)}:{frame.f_lineno}"
        frame = frame.f_back
    if first is None:
        return "?"
    return f"{_shown(first.f_code.co_filename)}:{first.f_lineno}"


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
        # PROTOTYPE proto/693: each task that the case starts, held strongly.
        self.started = []
        self.words = []
        # The tasks of the test that were pending as it returned, cancelled.
        self.mine = []
        self.asked = set()

        def factory(loop, coro, **kwargs):
            task = asyncio.Task(coro, loop=loop, **kwargs)
            task._purba_start = _start(sys._getframe(1))
            task._purba_test = _calling_test
            self.started.append(task)
            return task

        if _STRAY != "cancel":
            self.loop.set_task_factory(factory)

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
            finally:
                # In the step where the test returns, before the loop runs a
                # task that the test left.
                if _calling_test and _STRAY == "breach" and _CHECKS == "two":
                    self.mine = [t for t in self.started if t._purba_test and not t.done()]
                    for task in self.mine:
                        task._purba_at_return = True
                    self.asked = _cancel(self.mine)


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


def in_test(function, args, kwargs=None):
    """Calls the test as `in_task` does. Under `breach` and two checks, then
    names each task that the test left pending, which the case's task cancelled
    as the test returned, before the undo of the stocks."""
    global _calling_test
    _calling_test = True
    try:
        return in_task(function, args, kwargs)
    finally:
        _calling_test = False
        case = _open
        if case is not None and case.mine:
            mine, case.mine = case.mine, []
            case.words.extend(_end(case.loop, mine, case.asked))


def _cancel(left):
    """Cancels each task of `left` that no code of the case cancelled, and gives
    the ones that the case's own code cancelled."""
    asked = {task for task in left if task.cancelling()}
    for task in left:
        task._purba_named = True
        if task not in asked:
            task.cancel()
    return asked


def _end(loop, left, asked):
    """Waits for the tasks of `left`, which `_cancel` cancelled, as the check of
    a child does, and gives the words of each one. A task that the case's own
    code cancelled, and that ends in the wait, is no task left."""
    if left:
        loop.run_until_complete(asyncio.wait(left, timeout=_WAIT))
    words = []
    for task in left:
        told = _raised(task)
        if not task.done():
            words.append(_left_line(task, "held"))
        elif task in asked:
            if told:
                words.append(_raised_line(task, told))
        else:
            words.append(_left_line(task, told))
    return words


def _named(task):
    coro = task.get_coro()
    code = getattr(coro, "cr_code", None)
    if code is None:
        return repr(coro)
    file = _shown(code.co_filename)
    return f"{code.co_qualname} at {file}:{code.co_firstlineno}"


def _left_line(task, end):
    """The line of a task left pending; `end` is `None` when the cancel ended
    it, `"held"` when it did not end, or the words of what it raised."""
    if _WORDS == "started":
        qual = getattr(task.get_coro(), "__qualname__", repr(task.get_coro()))
        returned = _RETURN == "returned" and getattr(task, "_purba_at_return", False)
        when = "when the test returned" if returned else "at the end of the case"
        head = (
            f"[task-left-pending] {task._purba_start} started a task of {qual}, "
            f"which was pending {when}"
        )
        if end is None:
            return head + " and is cancelled"
        if end == "held":
            return head + " and did not end when cancelled"
        return head + f", is cancelled, and raised {end}"
    head = f"[task-left-pending] the case left a task pending ({_named(task)}), "
    if end is None:
        return head + "which is cancelled"
    if end == "held":
        return head + "which did not end when cancelled"
    return head + f"which is cancelled, and it raised {end}"


def _raised_line(task, told):
    if _WORDS == "started":
        qual = getattr(task.get_coro(), "__qualname__", repr(task.get_coro()))
        return (
            f"[task-raised] {task._purba_start} started a task of {qual}, "
            f"which raised {told}, and nothing awaited it"
        )
    return f"[task-raised] a task of the case ({_named(task)}) raised {told}, and nothing awaited it"


def _raised(task):
    """The words of the exception of `task` when nothing read it, or None."""
    if not task.done() or task.cancelled():
        return None
    # shortcut: CPython's private mark of an exception that nobody read; a
    # build needs a public way to tell it.
    if not getattr(task, "_log_traceback", False):
        return None
    err = task.exception()
    return f"{type(err).__name__}: {err}"


def close():
    """Ends the task, then closes the loop, and gives the words of each task
    that the case left, as PURBA_PROTO_STRAY picks: `cancel` closes the loop,
    which cancels each task left, and says nothing; `wait` waits for each one;
    `breach` cancels each one, waits as the check of a child does, and names
    it."""
    global _open
    case, _open = _open, None
    if case is None:
        return []
    if not case.task.done():
        case.inbox.put_nowait(None)
        try:
            case.loop.run_until_complete(case.task)
        except Exception:
            pass
    sys.modules["__main__"]._purba_task = None
    if _STRAY == "cancel":
        case.runner.close()
        return []
    loop = case.loop
    loop.set_task_factory(None)
    words = list(case.words)
    for task in case.started:
        told = _raised(task)
        if told:
            words.append(_raised_line(task, told))
    left = [
        task
        for task in case.started
        if not task.done() and not getattr(task, "_purba_named", False)
    ]
    if _STRAY == "wait":
        if left:
            loop.run_until_complete(asyncio.wait(left))
        for task in left:
            told = _raised(task)
            if told:
                words.append(
                    f"[task-raised] a task of the case ({_named(task)}) raised "
                    f"{told} after the test, and nothing awaited it"
                )
    else:
        words.extend(_end(loop, left, _cancel(left)))
    if all(task.done() for task in case.started):
        # A task that did not end would hold the close; the exit ends it.
        case.runner.close()
    return [(said, None) for said in words]
