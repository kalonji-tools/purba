"""freezegun's tests/test_configure.py, ported to oxitest.

Ported from spulec/freezegun (Apache-2.0, see LICENSE.freezegun). The
original's ``setup_function``/``teardown_function`` pair becomes the inline
autouse fixture ``reset_freezegun_config`` below (see NOTES.md).
"""

from collections.abc import Iterator
from dataclasses import dataclass
from typing import List
from unittest import mock

import freezegun
import freezegun.config
import oxitest as oxi


# Inline, not in __fixtures__.py: like the original hooks, it reaches only
# the tests of this module.
@oxi.fixture(lifetime="function", autouse=True)
def reset_freezegun_config() -> Iterator[None]:
    """Reset freezegun's global config before and after each test."""
    freezegun.config.reset_config()
    yield
    freezegun.config.reset_config()


@dataclass(frozen=True)
class IgnoreListCase:
    ignorelist: List[str]


@oxi.parametrize(
    threading_and_tensorflow=IgnoreListCase(ignorelist=['threading', 'tensorflow']),
    empty=IgnoreListCase(ignorelist=[]),
)
def test_default_ignore_list_is_overridden(ignorelist: List[str]) -> None:
    freezegun.configure(default_ignore_list=list(ignorelist))

    with mock.patch("freezegun.api._freeze_time.__init__", return_value=None) as _freeze_time_init_mock:

        freezegun.freeze_time("2020-10-06")

        _freeze_time_init_mock.assert_called_once_with(
            time_to_freeze_str="2020-10-06",
            tz_offset=0,
            ignore=ignorelist,
            tick=False,
            as_arg=False,
            as_kwarg='',
            auto_tick_seconds=0,
            real_asyncio=False,
        )


@oxi.parametrize(
    tensorflow=IgnoreListCase(ignorelist=['tensorflow']),
    empty=IgnoreListCase(ignorelist=[]),
)
def test_extend_default_ignore_list(ignorelist: List[str]) -> None:
    freezegun.configure(extend_ignore_list=list(ignorelist))

    with mock.patch("freezegun.api._freeze_time.__init__", return_value=None) as _freeze_time_init_mock:

        freezegun.freeze_time("2020-10-06")

        expected_ignore_list = [
            'nose.plugins',
            'six.moves',
            'django.utils.six.moves',
            'google.gax',
            'threading',
            'multiprocessing',
            'queue',
            'selenium',
            '_pytest.terminal.',
            '_pytest.runner.',
            'gi',
            'prompt_toolkit',
        ] + ignorelist

        _freeze_time_init_mock.assert_called_once_with(
            time_to_freeze_str="2020-10-06",
            tz_offset=0,
            ignore=expected_ignore_list,
            tick=False,
            as_arg=False,
            as_kwarg='',
            auto_tick_seconds=0,
            real_asyncio=False,
        )

def test_extend_default_ignore_list_duplicate_items() -> None:
    freezegun.configure(extend_ignore_list=['tensorflow', 'pymongo', 'tensorflow','rabbitmq'])
    freezegun.configure(extend_ignore_list=['tensorflow'])

    with mock.patch("freezegun.api._freeze_time.__init__", return_value=None) as _freeze_time_init_mock:

        freezegun.freeze_time("2020-10-06")

        expected_ignore_list = [
            'nose.plugins',
            'six.moves',
            'django.utils.six.moves',
            'google.gax',
            'threading',
            'multiprocessing',
            'queue',
            'selenium',
            '_pytest.terminal.',
            '_pytest.runner.',
            'gi',
            'prompt_toolkit',
            'tensorflow',
            'pymongo',
            'rabbitmq',
        ]

        _freeze_time_init_mock.assert_called_once_with(
            time_to_freeze_str="2020-10-06",
            tz_offset=0,
            ignore=expected_ignore_list,
            tick=False,
            as_arg=False,
            as_kwarg='',
            auto_tick_seconds=0,
            real_asyncio=False,
        )
