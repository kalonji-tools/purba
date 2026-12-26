import asyncio
import signal

CANCEL = __import__("os").environ.get("PURBA_PROTO_SOFT") == "cancel"


class TimeLimit(BaseException):
    pass


_purba_task = None
_purba_timed = False


def _purba_stop(signum, frame):
    global _purba_timed
    task = _purba_task
    if CANCEL and task is not None and not task.done():
        _purba_timed = True
        task.get_loop().call_soon_threadsafe(task.cancel)
        return
    raise TimeLimit(f"the test ran past its time limit of {LIMIT} ms")


def _purba_run(coroutine):
    async def main():
        global _purba_task
        _purba_task = asyncio.current_task()
        return await coroutine

    try:
        return asyncio.run(main())
    except asyncio.CancelledError:
        if _purba_timed:
            raise TimeLimit(f"the test ran past its time limit of {LIMIT} ms, and purba cancelled its task") from None
        raise


signal.signal(signal.SIGUSR1, _purba_stop)
