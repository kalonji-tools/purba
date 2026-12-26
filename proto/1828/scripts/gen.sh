#!/usr/bin/env bash
# Writes the generated suites of proto/1828: mixed (async tests, async
# fixtures, async and sync stocks, sync tests, replays), and the time modules.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
mixed=$here/suites/mixed
time=$here/suites/time
cp "$here/suites/stock/stocks.py" "$mixed/stocks.py"
{
  printf 'import asyncio\nimport time\nfrom pathlib import Path\n\nfrom purba import use\nfrom stocks import Pool, Rows\n\nORDER: list[str] = []\n\n\n'
  printf 'async def slow() -> int:\n    ORDER.append("slow")\n    await asyncio.sleep(0.02)\n    return 1\n\n\n'
  printf 'def plain(n: int = use(slow)) -> int:\n    ORDER.append("plain")\n    return n + 1\n\n\n'
  for i in $(seq -w 0 47); do
    case $((10#$i % 6)) in
      0 | 1)
        printf 'async def test_%s(a: int = use(slow), b: int = use(plain)) -> None:\n    got = (a, b, list(ORDER))\n    assert got == (1, 2, ["slow", "plain"])\n\n\n' "$i"
        ;;
      2)
        printf 'async def test_%s(rows: Path = use(Rows)) -> None:\n    with rows.open("a") as file:\n        file.write("row\\n")\n    await asyncio.sleep(0.01)\n    got = rows.read_text().splitlines()\n    assert got == ["row"]\n\n\n' "$i"
        ;;
      3)
        printf 'def test_%s() -> None:\n    time.sleep(0.02)\n    got = 1\n    assert got == 1\n\n\n' "$i"
        ;;
      4)
        printf 'async def test_%s() -> None:\n    got = await asyncio.sleep(0.01, 7)\n    assert got == 7\n    assert got + 1 == 8\n\n\n' "$i"
        ;;
      5)
        printf 'async def test_%s(pool: asyncio.Queue = use(Pool)) -> None:\n    await pool.put(1)\n    got = pool.qsize()\n    assert got == 1\n\n\n' "$i"
        ;;
    esac
  done
} > "$mixed/test_mixed.py"
# 100 tests of three sync inputs, async and sync, and 20 sync tests that each
# run 200 coroutines under asyncio.run.
{
  printf 'import asyncio\n\nfrom purba import use\n\n\n'
  printf 'def one() -> int:\n    return 1\n\n\ndef two() -> int:\n    return 2\n\n\ndef three() -> int:\n    return 3\n\n\n'
  for i in $(seq -w 0 99); do
    printf 'async def test_%s(a: int = use(one), b: int = use(two), c: int = use(three)) -> None:\n    got = a + b + c\n    assert got == 6\n\n\n' "$i"
  done
} > "$time/test_inputs3_async.py"
sed -e 's/^async def test_/def test_/' "$time/test_inputs3_async.py" > "$time/test_inputs3_sync.py"
{
  printf 'import asyncio\n\n\nasync def pick(flag: bool) -> int:\n    if flag:\n        return 1\n    return 2\n\n\n'
  printf 'async def many() -> int:\n    got = await asyncio.gather(*(pick(True) for _ in range(200)))\n    return sum(got)\n\n\n'
  for i in $(seq -w 0 19); do
    printf '# purba: suppress[second-path] the probe measures the watch, not the rule\ndef test_%s() -> None:\n    got = asyncio.run(many())\n    assert got == 200\n\n\n' "$i"
  done
} > "$time/test_onepath.py"
