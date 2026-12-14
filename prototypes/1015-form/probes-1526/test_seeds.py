"""A fixture with a parameter that a case sets, as loguru's incomplete_frame_context
(tests/conftest.py L337-L340 at 28349be3), and the two seeds of a value by position. Throwaway."""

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


def globals_name_absent() -> None:
    real = loguru._logger.get_frame

    def patched(depth=0):
        frame = real(depth + 1)
        frame.f_globals.pop("__name__", None)
        return frame

    loguru._logger.get_frame = patched


def no_frame_available() -> None:
    def patched(*args, **kwargs):
        raise ValueError("Call stack is not deep enough (dummy)")

    loguru._logger.get_frame = patched


def incomplete_frame(simulate: Any = globals_name_absent) -> None:
    simulate()


def test_log_before_enable(writer, frame) -> None:
    logger.remove()
    logger.add(writer, format="{message}")
    logger.disable(None)
    logger.debug("nope")
    logger.enable(None)
    logger.debug("yes")
    assert writer.read() == "yes\n"


clean = case(test_log_before_enable, writer=use(writer), frame=use(incomplete_frame, simulate=no_frame_available))
seed_use = case(test_log_before_enable, writer=use(writer), frame=use(incomplete_frame, no_frame_available))
seed_case = case(test_log_before_enable, use(writer), use(incomplete_frame, simulate=no_frame_available))
