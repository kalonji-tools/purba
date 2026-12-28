## Probe: a second draw, and the second start of purba

On Linux, on the wheel of `357d2b6a`, with `again.py` as it is at `71cb67ff`: the script that starts purba again with the seed as `PYTHONHASHSEED`.

**What it shows**

- **The fork that reads a second draw alone draws what the first one drew, when both draw from the same generator.** With two generators, it draws what its case drew. With a new `Random()` and then a new `default_rng()`, it draws a value that no expectation of the case drew. So [the findings on #1906](https://github.com/kalonji-tools/purba/issues/1906#issuecomment-8149101268) say too much where they say it of each two draws.
- **An empty `PYTHONHASHSEED` and `random` give a set more than one order under one seed.** `again.py` leaves both as they are, because they count as set there.
- **Under `python -E`, the second start gives a set more than one order too.** Python then ignores `PYTHONHASHSEED`.
- **A program that calls `_main` does its own work twice.**

```console
$ ./probe.sh <venv of the wheel and numpy> again.py
CPython 3.12.15 numpy 2.5.5
test_same_generator
  first, in the case: 0.1109
  second, in the case: 0.4497
  second, in the fork: 0.1109
test_two_generators
  first, in the case: 0.0284
  second, in the case: 0.4750
  second, in the fork: 0.4750
test_two_new_generators
  first, in the case: 0.9065
  second, in the case: 0.9034
  second, in the fork: 0.0497
the first name of a set, and in how many of six runs
  not set:                 Dee 6
  PYTHONHASHSEED='7': Ann 6
  PYTHONHASHSEED='random': Ann 2, Ben 2, Cas 1, Eve 1
  PYTHONHASHSEED='': Ann 4, Eve 1, Fay 1
  not set, python -E:      Ann 1, Cas 2, Dee 1, Eve 1, Fay 1
how often a program that calls _main does its own work: 2
```

The names and the times they came differ from run to run.

<details><summary>probe.sh</summary>

```bash
#!/usr/bin/env bash
# what a fork that reads a second draw alone draws, and when a second start of purba repeats the order of a set.
# Usage: probe.sh <venv of purba and numpy> <again.py>
set -u; Y=$1/bin/python; O=$(mktemp -d); cp "$2" "$O/again.py"; cd "$O" || exit 1; printf '[tool.purba]\n' >pyproject.toml
export PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked PURBA_PROTO_FIXES=1 PYTHONDONTWRITEBYTECODE=1
unset PYTHONHASHSEED
cat >test_draw.py <<'P'
import os
import random

import numpy as np


def log(case: int, name: str, value: float) -> float:
    with open("log.txt", "a") as file:
        file.write(f"{name}, in the {'case' if os.getpid() == case else 'fork'}: {value:.4f}\n")
    return value


def test_same_generator() -> None:
    case = os.getpid()
    assert log(case, "first", random.random()) != 2
    assert log(case, "second", random.random()) != 2


def test_two_generators() -> None:
    case = os.getpid()
    assert log(case, "first", random.random()) != 2
    assert log(case, "second", np.random.random()) != 2


def test_two_new_generators() -> None:
    case = os.getpid()
    assert log(case, "first", random.Random().random()) != 2
    assert log(case, "second", np.random.default_rng().random()) != 2
P
cat >test_set.py <<'P'
def test_first() -> None:
    first = list({"Ann", "Ben", "Cas", "Dee", "Eve", "Fay"})[0]
    assert first == "nobody"
P
"$Y" -c 'import sys, numpy; print("CPython", sys.version.split()[0], "numpy", numpy.__version__)'
for t in test_same_generator test_two_generators test_two_new_generators; do echo "$t"; rm -f log.txt; "$1/bin/purba" "test_draw.py::$t" --random-seed 81 >/dev/null 2>&1; sort log.txt | sed 's/^/  /'; done
six(){ for _ in 1 2 3 4 5 6; do "$@" test_set.py --random-seed 81 2>&1 | sed -n "s/^ *reading  *'\(.*\)'/\1/p"; done | sort | uniq -c | awk '{ printf "%s%s %s", s, $2, $1; s = ", " } END { print "" }'; }
echo "the first name of a set, and in how many of six runs"
echo "  not set:                 $(six "$Y" again.py)"
for v in 7 random ''; do echo "  PYTHONHASHSEED='$v': $(PYTHONHASHSEED=$v six "$Y" again.py)"; done
echo "  not set, python -E:      $(six "$Y" -E again.py)"
{ echo 'print("work of the program", flush=True)'; cat again.py; } >program.py
echo "how often a program that calls _main does its own work: $("$Y" program.py test_set.py --random-seed 81 2>&1 | grep -c '^work of the program')"
```

</details>
