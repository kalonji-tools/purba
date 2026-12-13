"""Port of freezegun's tests/test_configure.py (Apache-2.0, see ORIGINAL_pytest/LICENSE.freezegun).

setup_function is `@before(freezegun.config.reset_config)` on each test; teardown_function is
dropped, as nothing runs after a case. `assert_called_once_with(**kw)` is three checks of the
form: `call_count == 1`, `call_args.args == ()` and `call_args.kwargs == {…}`."""

from unittest import mock

import freezegun
import freezegun.config
from cases import before, case

from typing import List


@before(freezegun.config.reset_config)
def test_default_ignore_list_is_overridden(ignorelist: List[str]) -> None:
    freezegun.configure(default_ignore_list=list(ignorelist))

    with mock.patch("freezegun.api._freeze_time.__init__", return_value=None) as _freeze_time_init_mock:

        freezegun.freeze_time("2020-10-06")

        assert _freeze_time_init_mock.call_count == 1
        assert _freeze_time_init_mock.call_args.args == ()
        assert _freeze_time_init_mock.call_args.kwargs == {
            "time_to_freeze_str": "2020-10-06",
            "tz_offset": 0,
            "ignore": ignorelist,
            "tick": False,
            "as_arg": False,
            "as_kwarg": "",
            "auto_tick_seconds": 0,
            "real_asyncio": False,
        }


overridden_threading_tensorflow = case(
    test_default_ignore_list_is_overridden, ignorelist=["threading", "tensorflow"]
)
overridden_empty = case(test_default_ignore_list_is_overridden, ignorelist=[])


@before(freezegun.config.reset_config)
def test_extend_default_ignore_list(ignorelist: List[str], expected_ignore_list: List[str]) -> None:
    freezegun.configure(extend_ignore_list=list(ignorelist))

    with mock.patch("freezegun.api._freeze_time.__init__", return_value=None) as _freeze_time_init_mock:

        freezegun.freeze_time("2020-10-06")

        assert _freeze_time_init_mock.call_count == 1
        assert _freeze_time_init_mock.call_args.args == ()
        assert _freeze_time_init_mock.call_args.kwargs == {
            "time_to_freeze_str": "2020-10-06",
            "tz_offset": 0,
            "ignore": expected_ignore_list,
            "tick": False,
            "as_arg": False,
            "as_kwarg": "",
            "auto_tick_seconds": 0,
            "real_asyncio": False,
        }


# the form refuses the computed `[…] + ignorelist`: each case writes out the list it expects
extend_tensorflow = case(
    test_extend_default_ignore_list,
    ignorelist=["tensorflow"],
    expected_ignore_list=[
        "nose.plugins",
        "six.moves",
        "django.utils.six.moves",
        "google.gax",
        "threading",
        "multiprocessing",
        "queue",
        "selenium",
        "_pytest.terminal.",
        "_pytest.runner.",
        "gi",
        "prompt_toolkit",
        "tensorflow",
    ],
)
extend_empty = case(
    test_extend_default_ignore_list,
    ignorelist=[],
    expected_ignore_list=[
        "nose.plugins",
        "six.moves",
        "django.utils.six.moves",
        "google.gax",
        "threading",
        "multiprocessing",
        "queue",
        "selenium",
        "_pytest.terminal.",
        "_pytest.runner.",
        "gi",
        "prompt_toolkit",
    ],
)


@before(freezegun.config.reset_config)
def test_extend_default_ignore_list_duplicate_items() -> None:
    freezegun.configure(extend_ignore_list=["tensorflow", "pymongo", "tensorflow", "rabbitmq"])
    freezegun.configure(extend_ignore_list=["tensorflow"])

    with mock.patch("freezegun.api._freeze_time.__init__", return_value=None) as _freeze_time_init_mock:

        freezegun.freeze_time("2020-10-06")

        assert _freeze_time_init_mock.call_count == 1
        assert _freeze_time_init_mock.call_args.args == ()
        assert _freeze_time_init_mock.call_args.kwargs == {
            "time_to_freeze_str": "2020-10-06",
            "tz_offset": 0,
            "ignore": [
                "nose.plugins",
                "six.moves",
                "django.utils.six.moves",
                "google.gax",
                "threading",
                "multiprocessing",
                "queue",
                "selenium",
                "_pytest.terminal.",
                "_pytest.runner.",
                "gi",
                "prompt_toolkit",
                "tensorflow",
                "pymongo",
                "rabbitmq",
            ],
            "tick": False,
            "as_arg": False,
            "as_kwarg": "",
            "auto_tick_seconds": 0,
            "real_asyncio": False,
        }
