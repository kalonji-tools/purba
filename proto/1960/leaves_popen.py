"""How long `with subprocess.Popen(["sleep", "3"])` takes to leave its block, for each type that a signal handler raises after 0.3 s.

CPython waits 0.25 s for the child after a `KeyboardInterrupt`, and for as long as the child lives after any other type:
https://github.com/python/cpython/blob/v3.14.4/Lib/subprocess.py#L1111-L1134
"""

import signal
import subprocess
import time


class Asked(KeyboardInterrupt):
    pass


for kind in (KeyboardInterrupt, Asked, SystemExit):

    def handler(_signum: int, _frame: object, kind: type[BaseException] = kind) -> None:
        raise kind

    signal.signal(signal.SIGALRM, handler)
    signal.setitimer(signal.ITIMER_REAL, 0.3)
    began = time.monotonic()
    try:
        with subprocess.Popen(["sleep", "3"]) as child:
            child.wait()
    except BaseException as error:
        print(f"{type(error).__mro__[0].__name__}: left after {time.monotonic() - began:.1f} s")
