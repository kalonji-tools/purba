#!/usr/bin/env bash
# collector.sh <purba>: the time of the processor for 100 async tests that each leave a task, and of 100 whose task ends, with a module
# that holds a million lists and without it. The middle of 3 runs, in milliseconds.
set -eu
TIMEFORMAT='%U %S' LC_ALL=C
purba=$1 d=$(mktemp -d)
cd "$d"
printf '[tool.purba]\n' >pyproject.toml
for big in no yes; do
  for task in ends left; do
    {
      printf 'import asyncio\n\n'
      if [ "$big" = yes ]; then printf 'BIG = [[i] for i in range(1_000_000)]\n\n'; fi
      if [ "$task" = left ]; then printf '\nasync def works() -> None:\n    await asyncio.sleep(60)\n'; else printf '\nasync def works() -> None:\n    pass\n'; fi
      for i in $(seq 100); do
        printf '\n\nasync def test_%s() -> None:\n    asyncio.create_task(works())\n    await asyncio.sleep(0)\n    got = %s\n    assert got == %s\n' "$i" "$i" "$i"
      done
    } >"test_${task}_$big.py"
  done
done
for big in no yes; do
  for task in ends left; do
    for _ in 1 2 3; do
      { time "$purba" "test_${task}_$big.py" --random-seed 1 >out 2>&1 || true; } 2>&1 | awk '{ print int(($1 + $2) * 1000) }'
      grep -q '^100 cases: 100 passed' out
    done | sort -n | sed -n "2s/^/a million lists: $big, the task: $task, ms: /p"
  done
done
