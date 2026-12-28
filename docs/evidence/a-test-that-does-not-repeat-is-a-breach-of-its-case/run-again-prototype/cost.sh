#!/usr/bin/env bash
# times the extra runs for an act of 1 ms and of 200 ms, and a run in which no reading differs
export PURBA=${PURBA:?} PURBA_PROTO_STATS=1; d=$(mktemp -d); cd "$d" || exit 1; printf '[tool.purba]\n' > pyproject.toml
for ms in 1 200; do cat > "test_act_$ms.py" <<P
import time


class Shelf:
    def __init__(self) -> None:
        self.count = 0

    def tick(self) -> int:
        self.count += 1
        return self.count


def test_ticks() -> None:
    shelf = Shelf()
    time.sleep($ms / 1000)
    assert shelf.tick() == 1
    assert shelf.tick() == 2
P
done
for ms in 1 200; do for k in 1 2 3; do echo "act $ms ms, k=$k: $(for _ in 1 2 3 4 5; do PURBA_PROTO_TELL=again PURBA_PROTO_AGAIN=$k "$PURBA" "test_act_$ms.py" 2>&1 >/dev/null | grep -o '[0-9.]* ms'; done | sort -n | tr '\n' ' ')"; done; done
{ for i in $(seq 200); do printf 'def test_%s() -> None:\n    items = [1]\n    items.append(2)\n    assert items[0] == 1\n    assert items[1] == 2\n\n\n' "$i"; done; } > test_same.py
ms() { local s=$EPOCHREALTIME; "$@" >/dev/null 2>&1; local e=$EPOCHREALTIME; echo $(( (${e/[.,]/} - ${s/[.,]/}) / 1000 )); }
for _ in 1 2 3 4 5; do a+="$(ms "$PURBA" test_same.py) "; b+="$(ms env PURBA_PROTO_TELL=again "$PURBA" test_same.py) "; done
echo "200 tests, none differs, ms: off $a| again $b"
rm -rf "$d"
