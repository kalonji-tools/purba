"""The loop of an async case, and the one task that makes each call of it."""

import asyncio
import inspect


class Case:
    def __init__(self):
        self.runner = asyncio.Runner()
        self.loop = self.runner.get_loop()
        self.inbox = asyncio.Queue()
        self.task = self.loop.create_task(self.takes())
        # Whether the tester's code runs in the task, so that a raise reaches it.
        self.calls = False
        self.stopped = False

    async def takes(self):
        while True:
            try:
                step = await self.inbox.get()
            except asyncio.CancelledError:
                # A stop between two calls has nothing to cancel.
                self.uncancel()
                continue
            if step is None:
                return
            *call, done = step
            gave = await self.call(*call)
            self.uncancel()
            done.set_result(gave)
            # A suspended frame keeps its locals, and the case lets go of its own objects.
            del step, call, done, gave

    async def call(self, function, args, kwargs, tests):
        try:
            self.calls = True
            value = function(*args, **kwargs)
            if inspect.iscoroutinefunction(function) or tests and inspect.iscoroutine(value):
                value = await value
            self.calls = False
        except BaseException as err:
            self.calls = False
            return False, inside(err)
        return True, value

    def uncancel(self):
        while self.task.uncancel():
            pass

    def run(self, function, args, kwargs, tests, undoes):
        """Whether the call gave a value, and that value or its raise."""
        if undoes:
            self.stopped = False
        elif self.stopped:
            return False, KeyboardInterrupt()
        done = self.loop.create_future()
        self.inbox.put_nowait((function, args, kwargs, tests, done))
        escaped = None
        while not done.done():
            try:
                self.loop.run_until_complete(done)
            except BaseException as err:
                # Another task raised `SystemExit` or `KeyboardInterrupt`, or stopped the loop.
                escaped = escaped or err
                self.task.cancel()
        held, value = done.result()
        if escaped is not None:
            return False, escaped
        if not held and self.stopped and isinstance(value, asyncio.CancelledError):
            return False, KeyboardInterrupt()
        return held, value

    def stop(self, raises):
        """Stops the call that runs. Whether the caller, a signal handler, must raise: when
        `raises` says that it can, and a task holds the loop."""
        self.stopped = True
        holds = asyncio.current_task(self.loop) if raises else None
        if holds is self.task and self.calls:
            return True
        self.task.cancel()
        self.loop.call_soon_threadsafe(lambda: None)
        return holds is not None and holds is not self.task

    def waits(self):
        """The stack of the task as `faulthandler` writes one, or `None` when a task holds
        the loop, whose stack `faulthandler` has."""
        if asyncio.current_task(self.loop) is not None:
            return None
        rows, at = [], self.task.get_coro()
        while at is not None:
            for kind, below in ("cr", "await"), ("gi", "yieldfrom"), ("ag", "await"):
                if (frame := getattr(at, f"{kind}_frame", None)) is not None:
                    code = frame.f_code
                    rows.append(f'  File "{code.co_filename}", line {frame.f_lineno} in {code.co_name}\n')
                if hasattr(at, f"{kind}_{below}"):
                    at = getattr(at, f"{kind}_{below}")
                    break
            else:
                at = None
        stack = "Stack (most recent call first):\n" + "".join(reversed(rows))
        return stack.encode("ascii", "backslashreplace")

    def close(self):
        self.inbox.put_nowait(None)
        self.loop.run_until_complete(self.task)
        # shortcut: no line names a task that the case left, until the check of them.
        if left := asyncio.all_tasks(self.loop):
            for task in left:
                task.cancel()
            _, pending = self.loop.run_until_complete(asyncio.wait(left, timeout=0.1))
            if pending:
                # Python logs a loop and a task that it drops, so both stay until the exit.
                OPEN.append(self)
                return
        self.runner.close()


OPEN = []


RUNS = {
    "run": ("asyncio.run", "opens"),
    "run_until_complete": ("loop.run_until_complete", "runs"),
}


def inside(err):
    """`err`, or the words of purba for a call that needs a loop of its own."""
    if type(err) is not RuntimeError:
        return err
    at, frame = None, err.__traceback__
    while frame is not None and frame.tb_frame.f_globals.get("__package__") != "asyncio":
        at, frame = frame, frame.tb_next
    if at is None or frame is None or "loop" not in str(err):
        return err
    code, held = frame.tb_frame.f_code, frame.tb_frame.f_locals
    if code.co_name not in RUNS or "running" not in str(err):
        return err
    for passed in held.values():
        if inspect.iscoroutine(passed):
            passed.close()
    name, opens = RUNS[code.co_name]
    file = at.tb_frame.f_code.co_filename.rpartition("/")[2]
    words = f"{name} at {file}:{at.tb_lineno} {opens} a loop inside the loop of the case: await the coroutine instead"
    at.tb_next = None
    return RuntimeError(words).with_traceback(err.__traceback__)
