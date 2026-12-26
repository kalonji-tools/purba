"""Seed one fault in the cashews port of a version's folder, as the probe does.

python -I seed.py <folder> <seed> <version>: seed 1 to 6; version pytest, candidate or oxitest.
Each swap replaces the first copy of one exact text in one file, and stops if the file holds none.
A swap with no old text appends the new text to the file. Seed 5 has no swap in pytest and oxitest:
their fixture of the backend already is an async generator.
"""

import pathlib
import sys

T = "tests/cashews/test_add_prefix.py"
FIX = {"pytest": "tests/cashews/conftest.py", "candidate": T, "oxitest": "tests/cashews/__fixtures__.py"}
IMPORT_AT = {  # a line that each file holds once, before which `import asyncio` goes
    "tests/cashews/conftest.py": "import os\n",
    "tests/cashews/__fixtures__.py": "from collections.abc import AsyncIterator\n",
    (T, "pytest"): "from unittest.mock import ANY\n",
    (T, "candidate"): "from unittest.mock import Mock\n",
    (T, "oxitest"): "from dataclasses import dataclass\n",
}


def asyncio_import(version, file):
    at = IMPORT_AT.get(file) or IMPORT_AT[(file, version)]
    return (file, at, "import asyncio\n" + at)


GET = '    await cache.get(key="key")\n'
SWAPS = {
    # 1: the tester runs a coroutine in `cache` as one does in a sync test
    1: {
        v: [asyncio_import(v, FIX[v]), (FIX[v], "    await target.clear()\n", "    asyncio.run(target.clear())\n")]
        for v in FIX
    },
    # 2: the same, by the loop, in a test
    2: {
        v: [
            asyncio_import(v, T),
            (T, GET, '    asyncio.get_event_loop().run_until_complete(cache.get(key="key"))\n'),
        ]
        for v in FIX
    },
    # 3: the tester forgot that the test is async
    3: {
        v: [(T, "async def test_add_prefix_get(", "def test_add_prefix_get("), (T, GET, '    cache.get(key="key")\n')]
        for v in FIX
    },
    # 4: `cache` is a sync fixture that returns the coroutine of an async helper
    4: {
        "pytest": [
            (FIX["pytest"], "@pytest.fixture()\nasync def cache(target: Mock, raw_backend):\n", "async def make_cache(target: Mock, raw_backend):\n"),
            (
                FIX["pytest"],
                "    return cache\n",
                "    return cache\n\n\n@pytest.fixture()\ndef cache(target: Mock, raw_backend):\n"
                "    return make_cache(target, raw_backend)\n",
            ),
        ],
        "candidate": [
            (T, "async def cache(target: Mock = use(target), raw_backend=use(RawBackend)):\n", "async def make_cache(target: Mock, raw_backend):\n"),
            (
                T,
                "    return cache\n",
                "    return cache\n\n\ndef cache(target: Mock = use(target), raw_backend=use(RawBackend)):\n"
                "    return make_cache(target, raw_backend)\n",
            ),
        ],
        "oxitest": [
            (
                FIX["oxitest"],
                '@oxi.fixture(lifetime="function")\n'
                "async def cache(target: Fixture[Mock], raw_backend: Fixture[tuple[Backend, str]]) -> Cache:\n",
                "async def make_cache(target: Mock, raw_backend: tuple[Backend, str]) -> Cache:\n",
            ),
            (
                FIX["oxitest"],
                "    return cache\n",
                '    return cache\n\n\n@oxi.fixture(lifetime="function")\n'
                "def cache(target: Fixture[Mock], raw_backend: Fixture[tuple[Backend, str]]) -> Cache:\n"
                "    return make_cache(target, raw_backend)\n",
            ),
        ],
    },
    # 5: the tester writes the fixture of the backend as in pytest
    5: {
        "pytest": [],
        "oxitest": [],
        "candidate": [
            (
                T,
                "def target(raw_backend=use(RawBackend)):\n",
                "async def raw_backend(backend_factory=use(backend_factory)):\n"
                "    backend = backend_factory(Memory, check_interval=0.01)\n"
                "    try:\n"
                "        await backend.init()\n"
                "        await backend.clear()\n"
                '        yield backend, "memory"\n'
                "    finally:\n"
                "        await backend.close()\n"
                "\n\n"
                "def target(raw_backend=use(raw_backend)):\n",
            ),
        ],
    },
    # 6: a sync test meets the async backend alone
    6: {
        "pytest": [(T, None, "\n\ndef test_no_ping(target):\n    target.ping.assert_not_called()\n")],
        "candidate": [(T, None, "\n\ndef test_no_ping(target=use(target)):\n    assert target.ping.call_args_list == []\n")],
        "oxitest": [
            (T, None, "\n\n@_backends\ndef test_no_ping(backend: str, target: Fixture[Mock]) -> None:\n    target.ping.assert_not_called()\n")
        ],
    },
}

folder, seed, version = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
for file, old, new in SWAPS[seed][version]:
    path = folder / file
    text = path.read_text()
    if old is None:
        text += new
    elif old not in text:
        sys.exit(f"seed {seed}: {version} {file} holds no {old!r}")
    else:
        text = text.replace(old, new, 1)
    path.write_text(text)
