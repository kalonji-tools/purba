"""Seed one fault in the coroutine port of a version's folder, as the probe does.

python -I seed.py <folder> <seed> <version>: seed 1, 2 or 3; version pytest, sync, async or oxitest.
Each seed swaps one exact text, the first that the file holds, and stops if the file holds none.
"""

import pathlib
import sys

OXITEST_BODY = '    logger.debug("A message")\n    await logger.complete()\n'
OXITEST_WORKER = (
    "    async def worker() -> None:\n"
    '        logger.debug("A message")\n'
    "        await logger.complete()\n"
    "\n"
    "    asyncio.run(worker())\n"
)
SWAPS = {
    # 1: the code broke, and `async_writer` prints each message twice
    1: {v: [('print(msg, end="")', 'print(msg + msg, end="")')] for v in ("pytest", "sync", "async", "oxitest")},
    # 2: the tester forgot the `await` before `logger.complete()`
    2: {v: [("await logger.complete()", "logger.complete()")] for v in ("pytest", "sync", "async", "oxitest")},
    # 3: the tester knows only the other form
    3: {
        "pytest": [("def test_coroutine_function(", "async def test_coroutine_function("), ("asyncio.run(worker())", "await worker()")],
        "sync": [("def test_coroutine_function(", "async def test_coroutine_function("), ("asyncio.run(worker())", "await worker()")],
        "async": [("await worker()", "asyncio.run(worker())")],
        "oxitest": [(OXITEST_BODY, OXITEST_WORKER)],
    },
}

folder, seed, version = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
path = folder / "tests" / "loguru" / "test_coroutine_sink.py"
text = path.read_text()
for old, new in SWAPS[seed][version]:
    if old not in text:
        sys.exit(f"seed {seed}: {version} holds no {old!r}")
    text = text.replace(old, new, 1)
path.write_text(text)
