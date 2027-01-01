#!/usr/bin/env bash
# all.sh: each arm of the scenarios, side by side, on the wheels that wheel.sh built as `main` and `p3`
set -u
cd "$(dirname "$0")" || exit 1
./scenarios.sh main-3.14 >raw/main-3.14.txt 2>/dev/null &
PURBA_PROTO_MINE=flag ./scenarios.sh p3-3.14 >raw/flag-3.14.txt 2>/dev/null &
for v in 3.14 3.13 3.12; do ./scenarios.sh "p3-$v" >"raw/context-$v.txt" 2>/dev/null & done
PURBA_PROTO_KINDS=apart ./scenarios.sh p3-3.14 test_race.py >raw/race-apart.txt &
./scenarios.sh p3-3.14 test_race.py >raw/race-one-kind.txt &
for v in main-3.14 p3-3.14; do ./debugger.sh "$v" >"raw/debugger-$v.txt" & done
for seed in none 1a; do
  (
    d=$(mktemp -d /tmp/claude-1971/cashews-XXXX) f=tests/cashews/test_add_prefix.py
    git -C "$(git rev-parse --show-toplevel)" archive aa8a7f92:proto/1829/ports/candidate | tar -x -C "$d"
    cd "$d" || exit 1
    [ "$seed" = none ] || sed -i 's/^from unittest.mock import Mock/import asyncio\nfrom unittest.mock import Mock/; 0,/^    await cache.set(key="key", value="value")$/s//    await cache.set(key="key", value="value")\n    asyncio.create_task(cache.set(key="later", value="v"))/' "$f"
    timeout 60 /tmp/claude-1971/venv-p3-3.14/bin/purba "$f" --random-seed 1 2>&1
    echo "exit $?"
  ) >"raw/cashews-$seed.txt" &
done
wait
