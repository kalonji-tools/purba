"""The seeds of test_seeds.py under a suppression, a test with no case whose default gives a value by
position, and a suppression that suppresses nothing. Throwaway."""

from typing import Any

import loguru
from cases import case, use
from loguru import logger


def writer() -> Any:
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    return w


def no_frame_available() -> None:
    def patched(*args, **kwargs):
        raise ValueError("Call stack is not deep enough (dummy)")

    loguru._logger.get_frame = patched


def no_patch() -> None:
    pass


def incomplete_frame(simulate: Any = no_patch) -> str:
    simulate()
    return simulate.__name__


# purba: suppress[parameter-by-position] the probe runs each seed
def test_log_before_enable(writer, frame) -> None:
    logger.remove()
    logger.add(writer, format="{message}")
    logger.disable(None)
    logger.debug("nope")
    logger.enable(None)
    logger.debug("yes")
    assert writer.read() == "yes\n"
    assert frame == "no_frame_available"


seed_use = case(test_log_before_enable, writer=use(writer), frame=use(incomplete_frame, no_frame_available))
seed_case = case(test_log_before_enable, use(writer), use(incomplete_frame, simulate=no_frame_available))


# purba: suppress[parameter-by-position] the probe runs a default by position
def test_default(frame: str = use(incomplete_frame, no_frame_available)) -> None:
    assert frame == "no_frame_available"


# purba: suppress[parameter-by-position] nothing here gives a value by position
def test_clean(writer, frame) -> None:
    logger.remove()
    logger.add(writer, format="{message}")
    logger.debug("yes")
    assert writer.read() == "yes\n"


clean = case(test_clean, writer=use(writer), frame=use(incomplete_frame, simulate=no_frame_available))
