import bdb
import os
import sys
import time
from collections.abc import Callable
from pathlib import Path
from types import CodeType, FrameType

CASE: list[int] = []


def in_case() -> None:
    # A replay runs the same call later, and `mkdir` then raises.
    try:
        os.mkdir("../case")
    except FileExistsError:
        return
    CASE.append(os.getpid())


def note(what: str) -> None:
    where = "in the case" if os.getpid() in CASE else "elsewhere"
    with Path("../seen").open("a") as seen:
        seen.write(f"{what} {where}\n")


def called(frame: FrameType) -> None:
    code = frame.f_code
    if code.co_filename == __file__:
        return
    # What Python runs to issue the warning of `bend` differs from one Python
    # to the next.
    back = frame.f_back
    while back is not None:
        if back.f_code.co_name == "bend":
            return
        back = back.f_back
    note(f"{Path(code.co_filename).name} {code.co_name}")


class Debugger(bdb.Bdb):
    def watch(self, frame: FrameType, event: str, _: object) -> None:
        if event == "call":
            called(frame)


def trace() -> None:
    CASE.append(os.getpid())
    sys.settrace(Debugger().watch)


def started(_: CodeType, _offset: int) -> None:
    called(sys._getframe(1))


def monitor() -> None:
    CASE.append(os.getpid())
    monitoring = sys.monitoring
    monitoring.use_tool_id(monitoring.DEBUGGER_ID, "debugger")
    monitoring.register_callback(monitoring.DEBUGGER_ID, monitoring.events.PY_START, started)
    monitoring.set_events(monitoring.DEBUGGER_ID, monitoring.events.PY_START)


def end() -> None:
    sys.settrace(None)
    monitoring = sys.monitoring
    if monitoring.get_tool(monitoring.DEBUGGER_ID):
        monitoring.set_events(monitoring.DEBUGGER_ID, 0)
        monitoring.free_tool_id(monitoring.DEBUGGER_ID)


def stop() -> None:
    note("stopped")


def answers(count: int) -> list[str]:
    """Asks the threads of `follower`, and gives the answers: `count`, or those of a second."""
    Path("../asked").touch()
    end = time.monotonic() + 1
    while len(got := sorted(path.name for path in Path("..").glob("* answers"))) < count:
        if time.monotonic() > end:
            break
        time.sleep(0.01)
    return got


def in_a_child(act: Callable[[], None]) -> int:
    child = os.fork()
    if child == 0:
        act()
        os._exit(0)
    return os.waitpid(child, 0)[1]


def ask() -> None:
    print("the hook heard", input("name? "))
