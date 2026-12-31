import bdb
import sys

import host


def test_debugs_a_run() -> None:
    print("before the run")
    debugger = bdb.Bdb()
    debugger.reset()
    # Python 3.14 stops the trace of a debugger that has no breakpoint.
    debugger.set_break("test_reload.py", 1)
    sys.settrace(debugger.trace_dispatch)
    code = host.runs("test_reload.py")
    sys.settrace(None)
    assert code == 0
