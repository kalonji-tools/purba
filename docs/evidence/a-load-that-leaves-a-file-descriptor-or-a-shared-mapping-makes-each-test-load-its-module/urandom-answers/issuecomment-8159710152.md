## The answers of the grilling

The person answered on 2026-12-28 with "agree, purba opens it first".

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | The zygote counts the descriptor of `/dev/urandom` as it counts each other one. purba seeds `random` before the zygote takes its first list, so Python opens the device before that list, and the descriptor is not new after the load. | the list leaves out a descriptor that reaches `/dev/urandom`: a second rule to test, which helps only a module that opens the device itself | [the record of a load that leaves a descriptor](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md) and [the record of the seed](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md) |
| D2 | A module that opens `/dev/urandom` itself, and keeps it, loads for each test, on each of the three CPythons of the probe. | | the first of the two |

So the zygote leaves no descriptor out, and has none to tell apart.

### What the probe gave

Each run has 4 tests of 2 expectations, on uv's CPython 3.13.13, which has no `os.getrandom`. `main` is a wheel of `69129938`. The seed is a wheel of [`proto/1906-seeded-generators` at `a2c8fa57`](https://github.com/kalonji-tools/purba/blob/a2c8fa57/crates/execution/src/forked.rs#L84-L90), which seeds before the first list, also in a zygote that loads nothing.

| the module | `main` | with the seed |
|---|--:|--:|
| imports `random` | 9 loads | 1 load |
| imports `uuid`, and each test calls `uuid4()` | 8 runs of a test's body | 4 |
| imports `random`, and leaves a thread that ends before the first expectation | 9 loads | 5 loads |
| opens `/dev/urandom` itself | 9 loads | 9 loads |

CPython 3.14.4 gave the same numbers. On 3.12.15, which has `os.getrandom`, `main` gave the numbers of the seed.

| on CPython 3.13.13, on the wheel of `a2c8fa57` | without the seed | with it |
|---|--:|--:|
| a library that imports `random`, which two modules import | the holder refuses it, 7 loads | the holder shares it, 1 load |
| 20 tests of a module that imports `random` and networkx, the median of 5 runs | 3,887 ms | 347 ms |

676 test modules of six suites (attrs, click, jinja2, networkx, pydantic, rich) ran on 3.13.13 without their `conftest.py`, and 610 loaded. 578 of them [left `/dev/urandom`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/left-summary.txt#L2-L8). With `random` imported before the first list, none left a descriptor, a mapping, a thread or a process.

### Which builds have no `os.getrandom`

uv's CPython comes from python-build-standalone. Its commit [Enable os.getrandom with modern Linux UAPI headers](https://github.com/astral-sh/python-build-standalone/commit/dd3980d718f48b1ab2588ece036e621987265415) of 2026-07-22 adds the function, and the release [`20260728`](https://github.com/astral-sh/python-build-standalone/releases/tag/20260728) is the first with that commit. The builds of 3.13.13 and 3.14.4 above are of `20260504` and `20260414`.

### What no probe shows

- No probe ran on macOS.
- On 3.14.4, the prototype imports `random` with or without the seed, because its code for debuggers imports `pdb`. So 3.13.13 is the control.
- The other option has no build. That it helps only such a module is a judgement.

<details><summary><code>probe.sh</code></summary>

```bash
#!/usr/bin/env bash
# probe.sh WHEEL PYTHON SCENARIO: 4 tests with 2 expectations each, one run of purba.
# WHEEL is `main` (69129938) or `seed` (a2c8fa57 with PURBA_PROTO_SEED=feed).
set -u
K=${K:?} w=$1 v=$2 s=$3; D=$(mktemp -d); cd "$D" || exit 1
printf '[tool.purba]\n' >pyproject.toml
draw='    got = random.random()\n' thread='import random\nimport threading\nimport time\nthreading.Thread(target=time.sleep, args=(0.15,)).start()\n'
case $s in
random) top='import random\n' act=$draw ;;
uuid4) top='import uuid\n' act='    got = uuid.uuid4().int\n' ;;
thread) top=$thread act="    time.sleep(0.3)\n$draw" ;;
own) top='DEVICE = open("/dev/urandom", "rb", buffering=0)\n' act='    got = len(DEVICE.read(4))\n' ;;
esac
{ printf "$top"'with open("loads", "a") as _f:\n    _f.write("x\\n")\n'
  for i in 1 2 3 4; do printf "def test_$i():\n    with open('bodies', 'a') as f:\n        f.write('x\\\\n')\n$act    assert got is not None\n    assert got != -1\n"; done; } >test_a.py
[[ $w = seed ]] && export PURBA_PROTO_SEED=feed
"$K/venv-$w-$v/bin/purba" test_a.py >out 2>/dev/null
printf '%-7s %-8s %-7s loads %s  bodies %s  %s\n' "$s" "$v" "$w" "$(wc -l <loads)" "$(wc -l <bodies)" "$(grep -m1 case out)"
rm -r "$D"
```

</details>

<details><summary>Its output, <code>probe.txt</code></summary>

```text
2026-12-28T18:10:02Z
own     3.12.15  main    loads 9  bodies 8  4 cases: 4 passed
own     3.12.15  seed    loads 9  bodies 8  4 cases: 4 passed
own     3.13.13  main    loads 9  bodies 8  4 cases: 4 passed
own     3.13.13  seed    loads 9  bodies 8  4 cases: 4 passed
own     3.14.4   main    loads 9  bodies 8  4 cases: 4 passed
own     3.14.4   seed    loads 9  bodies 8  4 cases: 4 passed
random  3.12.15  main    loads 1  bodies 4  4 cases: 4 passed
random  3.12.15  seed    loads 1  bodies 4  4 cases: 4 passed
random  3.13.13  main    loads 9  bodies 8  4 cases: 4 passed
random  3.13.13  seed    loads 1  bodies 4  4 cases: 4 passed
random  3.14.4   main    loads 9  bodies 8  4 cases: 4 passed
random  3.14.4   seed    loads 1  bodies 4  4 cases: 4 passed
thread  3.12.15  main    loads 5  bodies 4  4 cases: 4 passed
thread  3.12.15  seed    loads 5  bodies 4  4 cases: 4 passed
thread  3.13.13  main    loads 9  bodies 8  4 cases: 4 passed
thread  3.13.13  seed    loads 5  bodies 4  4 cases: 4 passed
thread  3.14.4   main    loads 9  bodies 8  4 cases: 4 passed
thread  3.14.4   seed    loads 5  bodies 4  4 cases: 4 passed
uuid4   3.12.15  main    loads 1  bodies 4  4 cases: 4 passed
uuid4   3.12.15  seed    loads 1  bodies 4  4 cases: 4 passed
uuid4   3.13.13  main    loads 1  bodies 8  4 cases: 4 passed
uuid4   3.13.13  seed    loads 1  bodies 4  4 cases: 4 passed
uuid4   3.14.4   main    loads 1  bodies 8  4 cases: 4 passed
uuid4   3.14.4   seed    loads 1  bodies 4  4 cases: 4 passed
```

</details>

<details><summary><code>holder.sh</code></summary>

```bash
#!/usr/bin/env bash
# holder.sh MODE PYTHON: two modules import one library, which imports `random`. On the wheel of a2c8fa57.
# MODE is PURBA_PROTO_SEED: `main` seeds nothing, `feed` is the agreed seed.
set -u
K=${K:?} m=$1 v=$2; D=$(mktemp -d); mkdir "$D/libs" "$D/p"; cd "$D/p" || exit 1
printf '[tool.purba]\n' >pyproject.toml
printf 'import random\nwith open("%s/lib", "a") as _f:\n    _f.write("x\\n")\nVALUE = 1\n' "$D" >"$D/libs/lib_random.py"
for n in a b; do printf 'import lib_random\ndef test_1():\n    got = lib_random.VALUE\n    assert got == 1\ndef test_2():\n    got = lib_random.VALUE\n    assert got == 1\n' >"test_$n.py"; done
PYTHONPATH=$D/libs PURBA_PROTO_SEED=$m PURBA_PROTO_SHARE=lead PURBA_PROTO_ALWAYS=1 PURBA_PROTO_FILTERS=import PURBA_PROTO_TOLD=1 "$K/venv-seed-$v/bin/purba" . >"$D/out" 2>"$D/err"
printf '%-8s %-5s loads of the library %s  %s\n' "$v" "$m" "$(wc -l <"$D/lib")" "$(grep -m1 holder "$D/err")"
rm -r "$D"
```

</details>

<details><summary>Its output, <code>holder.txt</code></summary>

```text
2026-12-28T18:10:02Z
3.12.15  feed  loads of the library 1  holder: holds lib_random
3.12.15  main  loads of the library 1  holder: holds lib_random
3.13.13  feed  loads of the library 1  holder: holds lib_random
3.13.13  main  loads of the library 7  holder: refuses lib_random: it leaves a file descriptor or a shared mapping
3.14.4   feed  loads of the library 1  holder: holds lib_random
3.14.4   main  loads of the library 3  holder: refuses lib_random: it leaves a file descriptor or a shared mapping
```

</details>

<details><summary><code>cost.sh</code></summary>

```bash
#!/usr/bin/env bash
# 20 tests of a module that only imports `random`: wall time, median of 5, one run at a time.
set -u
K=/tmp/claude-1832-25340d; D=$(mktemp -d "$K/runc.XXXXXX"); cd "$D" || exit 1
printf '[tool.purba]\n' >pyproject.toml
{ printf 'import random\nimport networkx\n'; for i in $(seq 20); do printf 'def test_%s():\n    got = 1\n    assert got == 1\n' "$i"; done; } >test_load.py
echo "$(date -u +%FT%TZ) load $(cut -d' ' -f1 /proc/loadavg)"
for v in 3.12.15 3.13.13; do for m in main feed; do
  all=$(for _ in 1 2 3 4 5; do s=$(date +%s%N); PYTHONPATH=/tmp/claude-t2-1778/venvs/networkx/lib/python3.13/site-packages:/tmp/claude-t2-1778/suites/networkx PURBA_PROTO_SEED=$m "$K/venv-seed-$v/bin/purba" test_load.py >out 2>&1; echo $((($(date +%s%N) - s) / 1000000)); done | sort -n | tr '\n' ' ')
  printf '%-8s %-5s median %5s ms (%s) %s\n' "$v" "$m" "$(cut -d' ' -f3 <<<"$all")" "$all" "$(grep -m1 case out)"
done; done
```

</details>

<details><summary>Its output, <code>cost.txt</code></summary>

```text
2026-12-28T18:07:24Z load 8.20
3.12.15  main  median   433 ms (306 357 433 444 739 ) 20 cases: 20 passed
3.12.15  feed  median   480 ms (465 468 480 481 498 ) 20 cases: 20 passed
3.13.13  main  median  3887 ms (3257 3623 3887 4524 5452 ) 20 cases: 20 passed
3.13.13  feed  median   347 ms (311 315 347 352 374 ) 20 cases: 20 passed
```

</details>

<details><summary>What the 610 modules leave</summary>

[`left.py` at `19267c5a`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/scripts/left.py), with `import random` before its first list:

```text
attrs all=26 loaded=26 urandom=0 other=0
click all=43 loaded=43 urandom=0 other=0
jinja2 all=24 loaded=24 urandom=0 other=0
networkx all=268 loaded=264 urandom=0 other=0
pydantic all=252 loaded=190 urandom=0 other=0
rich all=63 loaded=63 urandom=0 other=0
```

</details>

Assisted-by: Claude:claude-opus-5-6
