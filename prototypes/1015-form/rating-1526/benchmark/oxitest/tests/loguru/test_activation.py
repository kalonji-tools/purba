"""loguru's tests/test_activation.py, ported to oxitest.

Every test runs inside the autouse ``reset_logger`` fixture from
``__fixtures__.py``, so each one starts from a logger with no handlers.
"""

import sys
from dataclasses import dataclass
from types import FrameType
from typing import Any

import loguru._get_frame
import loguru._logger
import oxitest as oxi
from loguru import logger
from oxitest import Fixture, FixtureRef


class Writer:
    """A sink that keeps every message it is sent (loguru's conftest ``writer``)."""

    def __init__(self) -> None:
        self.written: list[str] = []

    def __call__(self, message: str) -> None:
        self.written.append(message)

    def read(self) -> str:
        return "".join(self.written)


@oxi.fixture(lifetime="function", autouse=True)
def module_named_as_in_loguru(patch: oxi.Patcher) -> None:
    """Name this module ``tests.test_activation`` for each test, as under pytest.

    loguru enables and disables by the caller module's ``__name__``, and every
    case below is written against loguru's name for this file. oxitest loads it
    as ``_oxitest_collect_<hash>`` instead (see NOTES.md).
    """
    patch.setattr(sys.modules[__name__], "__name__", "tests.test_activation")


# --- disable and enable by name ---------------------------------------------


@dataclass(frozen=True)
class ActivationCase:
    name: str
    should_log: bool


@oxi.parametrize(
    empty=ActivationCase(name="", should_log=False),
    parent_package=ActivationCase(name="tests", should_log=False),
    shorter_prefix=ActivationCase(name="test", should_log=True),
    longer_name=ActivationCase(name="testsx", should_log=True),
    parent_with_dot=ActivationCase(name="tests.", should_log=True),
    this_module=ActivationCase(name="tests.test_activation", should_log=False),
    this_module_with_dot=ActivationCase(name="tests.test_activation.", should_log=True),
    module_basename=ActivationCase(name="test_activation", should_log=True),
    lone_dot=ActivationCase(name=".", should_log=True),
)
def test_disable(name: str, should_log: bool) -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.disable(name)
    logger.debug("message")
    result = writer.read()

    if should_log:
        assert result == "message\n", f"disable({name!r}) must not silence this module"
    else:
        assert result == "", f"disable({name!r}) must silence this module"


@oxi.parametrize(
    empty=ActivationCase(name="", should_log=True),
    parent_package=ActivationCase(name="tests", should_log=True),
    shorter_prefix=ActivationCase(name="test", should_log=False),
    longer_name=ActivationCase(name="testsx", should_log=False),
    parent_with_dot=ActivationCase(name="tests.", should_log=False),
    this_module=ActivationCase(name="tests.test_activation", should_log=True),
    this_module_with_dot=ActivationCase(name="tests.test_activation.", should_log=False),
    module_basename=ActivationCase(name="test_activation", should_log=False),
    lone_dot=ActivationCase(name=".", should_log=False),
)
def test_enable(name: str, should_log: bool) -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.disable("")
    logger.enable(name)
    logger.debug("message")
    result = writer.read()

    if should_log:
        assert result == "message\n", f"enable({name!r}) must re-enable this module"
    else:
        assert result == "", f"enable({name!r}) must leave this module disabled"


def test_log_before_enable() -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.disable("")
    logger.debug("nope")
    logger.enable("tests")
    logger.debug("yes")
    result = writer.read()
    assert result == "yes\n", "only the message logged after enable() is written"


def test_log_before_disable() -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.enable("")
    logger.debug("yes")
    logger.disable("tests")
    logger.debug("nope")
    result = writer.read()
    assert result == "yes\n", "only the message logged before disable() is written"


def test_multiple_activations() -> None:
    def n() -> int:
        return len(logger._core.activation_list)  # pyright: ignore[reportAttributeAccessIssue]  # ty: ignore[missing-attribute]

    assert n() == 0, "a fresh logger has no activation rules"
    logger.enable("")
    assert n() == 0, "enabling everything adds no rule"
    logger.disable("")
    assert n() == 1, "disabling everything adds one rule"
    logger.enable("foo")
    assert n() == 2, "enabling a child of a disabled root adds a rule"
    logger.enable("foo.bar")
    assert n() == 2, "enabling inside an enabled package adds no rule"
    logger.disable("foo")
    assert n() == 1, "disabling foo drops foo's rule, since the root is already disabled"
    logger.disable("foo.bar")
    assert n() == 1, "disabling inside a disabled package adds no rule"
    logger.enable("foo.bar")
    assert n() == 2, "enabling foo.bar inside a disabled tree adds a rule"
    logger.disable("foo.bar.baz")
    assert n() == 3, "disabling a child of an enabled package adds a rule"
    logger.disable("foo.baz")
    assert n() == 3, "disabling inside a disabled package adds no rule"
    logger.disable("foo.baz.bar")
    assert n() == 3, "disabling deeper inside a disabled package adds no rule"
    logger.enable("foo.baz.bar")
    assert n() == 4, "enabling a module of a disabled package adds a rule"
    logger.enable("")
    assert n() == 0, "enabling everything clears every rule"


# --- incomplete frame context ------------------------------------------------
# loguru's conftest `incomplete_frame_context` is one fixture with two `params`.
# oxitest has no fixture params, so each param is its own inline fixture and
# one shared parametrize picks one per case through `FixtureRef`. The `Patcher`
# a fixture requests is undone at that fixture's boundary, as
# `monkeypatch.context()` was. Both checkers reject oxitest's `FixtureRef[T]`
# and ty also rejects `Fixture[T]`, hence the suppressions (see NOTES.md).


@oxi.fixture(lifetime="function")
def simulate_f_globals_name_absent(patch: oxi.Patcher) -> None:
    """Simulate execution in Dask environment, where "__name__" is not available in globals."""
    getframe_ = loguru._get_frame.load_get_frame_function()

    def patched_getframe(*args: Any, **kwargs: Any) -> FrameType | None:
        frame = getframe_(*args, **kwargs)
        frame.f_globals.pop("__name__", None)  # pyright: ignore[reportOptionalMemberAccess]
        return frame

    patch.setattr(loguru._logger, "get_frame", patched_getframe)


@oxi.fixture(lifetime="function")
def simulate_no_frame_available(patch: oxi.Patcher) -> None:
    """Simulate execution in Cython, where there is no stack frame to retrieve."""

    def patched_getframe(*args: Any, **kwargs: Any) -> FrameType:
        raise ValueError("Call stack is not deep enough (dummy)")

    patch.setattr(loguru._logger, "get_frame", patched_getframe)


@dataclass(frozen=True)
class FrameCase:
    incomplete_frame_context: FixtureRef[None]  # ty: ignore[invalid-type-form]


incomplete_frame_contexts = oxi.parametrize(
    f_globals_name_absent=FrameCase(incomplete_frame_context=simulate_f_globals_name_absent),  # pyright: ignore[reportArgumentType]
    no_frame_available=FrameCase(incomplete_frame_context=simulate_no_frame_available),  # pyright: ignore[reportArgumentType]
)


@incomplete_frame_contexts
def test_log_before_enable_incomplete_frame_context(
    incomplete_frame_context: Fixture[None],  # ty: ignore[invalid-type-form]
) -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.disable(None)
    logger.debug("nope")
    logger.enable(None)
    logger.debug("yes")
    result = writer.read()
    assert result == "yes\n", "a caller with no module name is enabled again by enable(None)"


@incomplete_frame_contexts
def test_log_before_disable_incomplete_frame_context(
    incomplete_frame_context: Fixture[None],  # ty: ignore[invalid-type-form]
) -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.enable(None)
    logger.debug("yes")
    logger.disable(None)
    logger.debug("nope")
    result = writer.read()
    assert result == "yes\n", "a caller with no module name is silenced by disable(None)"


@incomplete_frame_contexts
def test_incomplete_frame_context_with_others(
    incomplete_frame_context: Fixture[None],  # ty: ignore[invalid-type-form]
) -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.info("1")
    logger.enable(None)
    logger.disable("foobar")
    logger.enable("foo.bar")
    logger.disable(None)
    logger.info("2")
    logger.enable("foobar")
    logger.enable(None)
    logger.info("3")
    assert writer.read() == "1\n3\n", "only enable(None) and disable(None) decide for a caller with no module name"


# --- rejected names ------------------------------------------------------------


@dataclass(frozen=True)
class InvalidNameCase:
    name: object


@oxi.parametrize(
    integer=InvalidNameCase(name=42),
    empty_list=InvalidNameCase(name=[]),
    plain_object=InvalidNameCase(name=object()),
)
def test_invalid_enable_name(name: object) -> None:
    with oxi.raises(TypeError):
        # Deliberately ill-typed: the test proves loguru rejects it at runtime.
        logger.enable(name)  # pyright: ignore[reportArgumentType]  # ty: ignore[invalid-argument-type]


@oxi.parametrize(
    integer=InvalidNameCase(name=42),
    empty_list=InvalidNameCase(name=[]),
    plain_object=InvalidNameCase(name=object()),
)
def test_invalid_disable_name(name: object) -> None:
    with oxi.raises(TypeError):
        # Deliberately ill-typed: the test proves loguru rejects it at runtime.
        logger.disable(name)  # pyright: ignore[reportArgumentType]  # ty: ignore[invalid-argument-type]
