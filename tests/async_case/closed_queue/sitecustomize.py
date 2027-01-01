# Closes the queue of each event loop in a forked process, as Python does on macOS:
# https://github.com/python/cpython/blob/v3.13.1/Modules/selectmodule.c#L1969-L1985
# CPython 3.12.0 does not, and there the forked process only lacks the descriptor of the queue.
# `CLOSES=descriptor` gives that.

import contextlib
import os
import selectors
import weakref

LIVE = weakref.WeakSet()
INIT = selectors.DefaultSelector.__init__


def keep(selector: selectors.DefaultSelector) -> None:
    INIT(selector)
    LIVE.add(selector)


def close_each() -> None:
    for selector in LIVE:
        if os.environ.get("CLOSES") == "descriptor":
            # On macOS, the queue or its descriptor is gone already.
            with contextlib.suppress(OSError, ValueError):
                os.close(selector.fileno())
        else:
            selector._selector.close()


selectors.DefaultSelector.__init__ = keep
os.register_at_fork(after_in_child=close_each)
