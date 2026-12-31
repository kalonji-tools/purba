import atexit
import os
import time

LOADED = os.getpid()


def flush():
    if os.getpid() == LOADED:
        time.sleep(300)


atexit.register(flush)
