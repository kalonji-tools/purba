"""What purba reads of a loop. No frame of it runs under the tester's debugger."""

import gc
import inspect


def stack(at):
    """The stack of a task that waits, as `faulthandler` writes one."""
    rows = []
    while at is not None:
        for kind, below in ("cr", "await"), ("gi", "yieldfrom"), ("ag", "await"):
            if (frame := getattr(at, f"{kind}_frame", None)) is not None:
                code, line = frame.f_code, frame.f_lineno
                rows.append(f'  File "{code.co_filename}", line {line} in {code.co_name}\n')
                at = getattr(at, f"{kind}_{below}")
                break
        else:
            # Only the collector goes from an `__anext__` to its generator.
            held = filter(inspect.isasyncgen, gc.get_referents(at))
            at = getattr(at, "awaited", None) or next(held, None)
    text = "Stack (most recent call first):\n" + "".join(reversed(rows))
    return text.encode("ascii", "backslashreplace")


CALLS = {
    "run": ("asyncio.run", "opens"),
    "run_until_complete": ("loop.run_until_complete", "runs"),
}


def named(err):
    """The words of purba for `err`, when a call of asyncio that needs a loop of its own
    raised it, or `None`."""
    if type(err) is not RuntimeError or "running" not in str(err):
        return None
    at, frame = None, err.__traceback__
    while frame is not None and frame.tb_frame.f_globals.get("__package__") != "asyncio":
        at, frame = frame, frame.tb_next
    if at is None or frame is None or frame.tb_frame.f_code.co_name not in CALLS:
        return None
    for passed in frame.tb_frame.f_locals.values():
        # The call refused it, so nobody awaits it, and Python would warn of that.
        if inspect.iscoroutine(passed):
            passed.close()
    name, opens = CALLS[frame.tb_frame.f_code.co_name]
    file = at.tb_frame.f_code.co_filename.rpartition("/")[2]
    at.tb_next = None
    return RuntimeError(
        f"{name} at {file}:{at.tb_lineno} {opens} a loop inside the loop of the case: "
        "await the coroutine instead"
    ).with_traceback(err.__traceback__)
