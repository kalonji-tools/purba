#!/usr/bin/env bash
# cost.sh <purba before> <purba after>: five runs of two modules on each purba in turn, in ms.
cd "$(mktemp -d)" || exit 2
printf '[tool.purba]\n' > pyproject.toml
cat > test_slow.py <<'P'
import threading
import time


def test_joins_a_thread_of_a_second() -> None:
    threading.Thread(target=time.sleep, args=(1,)).start()
    got = 3
    assert got == 3
    assert got > 2
    assert got > 1
    assert got > 0
P
{
  printf 'import threading\n'
  for n in $(seq 40); do
    printf '\n\ndef test_%s() -> None:\n    threading.Thread(target=threading.Event().wait, daemon=True).start()\n    got = %s\n' "$n" "$n"
    printf '    assert got == %s\n    assert got > 0\n    assert got < 99\n' "$n"
  done
} > test_quick.py
echo "ms of each of five runs, then the median"
for module in test_slow test_quick; do
  before='' after=''
  for _ in 1 2 3 4 5; do
    for when in before after; do
      purba=$1; [ $when = after ] && purba=$2
      t0=$(date +%s%N)
      "$purba" $module.py > $when.txt || exit 1
      t1=$(date +%s%N)
      declare "$when=${!when} $(((t1 - t0) / 1000000))"
    done
  done
  for when in before after; do
    echo "$module $when:${!when}, median $(tr ' ' '\n' <<< "${!when# }" | sort -n | sed -n 3p)"
  done
done
