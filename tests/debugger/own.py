import os
import subprocess
import sys
from types import FrameType


HOOK = sys.breakpointhook


def three() -> int:
    return 3


def hook() -> None:
    sys.breakpointhook = lambda: "hooked"


def put_back() -> None:
    hook()
    sys.breakpointhook = HOOK


def held() -> str:
    return "back" if sys.breakpointhook is HOOK else "changed"


def clear() -> None:
    del os.environ["PYTHONBREAKPOINT"]


def called() -> str:
    return "called"


def hook_by_name() -> None:
    os.environ["PYTHONBREAKPOINT"] = "own.called"


def child() -> str:
    code = "import os; print(os.environ['PYTHONBREAKPOINT'], end='')"
    return subprocess.check_output([sys.executable, "-c", code], text=True)


def traced(_frame: FrameType, _event: str, _arg: object) -> None:
    return


def trace() -> None:
    sys.settrace(traced)


def tracer() -> str:
    return getattr(sys.gettrace(), "__name__", "none")


def hide() -> None:
    sys.gettrace = lambda: "hidden"


def fork() -> None:
    pid = os.fork()
    if pid == 0:
        os._exit(0)
    os.waitpid(pid, 0)
