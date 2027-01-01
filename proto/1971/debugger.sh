#!/usr/bin/env bash
set -u
d=$(mktemp -d /tmp/claude-1971/dbg-XXXX); cd "$d"; printf '[tool.purba]\n' > pyproject.toml
cat > test_d.py <<'PY'
import asyncio


async def hangs() -> None:
    await asyncio.sleep(30)


async def test_stops() -> None:
    breakpoint()
    task = asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = task.done()
    assert got is False
PY
printf 's\ns\ns\nc\n' | timeout 20 script -qec "/tmp/claude-1971/venv-$1/bin/purba test_d.py" /dev/null 2>&1 | tr -d '\r' | sed "s#$d/##g" | head -40
