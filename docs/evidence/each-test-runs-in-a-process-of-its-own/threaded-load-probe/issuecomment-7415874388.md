## Probe: the time of a module whose load leaves a thread alive

On a dev-profile wheel of `main` at `73894a3b`, the cost of a test grows with the number of tests in its module when the load leaves a daemon thread alive: 5.44 ms at 100 tests, 9.72 ms at 250 and 18.05 ms at 500. Without the thread, a test costs 0.84 ms to 0.99 ms at 100, 250 and 500 tests. So the time of the module grows with the square of its tests. Each run printed the expected last line and exited 2, since every case skips.

**Command**, from a checkout of `main` at `73894a3b`, pinned to cores 0-11 by the script:

```console
$ bash probe-1407.sh
```

**Output**

```text
head: 73894a3bccc7d7ba903500f02665b62e1a1aeef8
python: 3.12.14 abiflags: ''
module  tests    median ms    ms per test  exit codes
none        1         23.1          23.09  2 2 2 2 2 2 2
        last line: 1 case: 1 skipped
none      100         99.5           0.99  2 2 2 2 2 2 2
        last line: 100 cases: 100 skipped
none      250        210.3           0.84  2 2 2 2 2 2 2
        last line: 250 cases: 250 skipped
none      500        451.2           0.90  2 2 2 2 2 2 2
        last line: 500 cases: 500 skipped
thread      1         26.4          26.41  2 2 2 2 2 2 2
        last line: 1 case: 1 skipped
thread    100        544.5           5.44  2 2 2 2 2 2 2
        last line: 100 cases: 100 skipped
thread    250       2429.5           9.72  2 2 2 2 2 2 2
        last line: 250 cases: 250 skipped
thread    500       9026.9          18.05  2 2 2 2 2 2 2
        last line: 500 cases: 500 skipped
--- thread-1/test_m.py
import os
import threading

import purba

threading.Thread(target=threading.Event().wait, daemon=True).start()


@purba.skip_if(os.name == "posix", "skipped")
def test_0():
    assert 1 == 1
```

<details><summary><b>probe-1407.sh</b></summary>

```bash
#!/usr/bin/env bash
# Probe of #1407: the time of a module of N skipped tests, with and without a
# daemon thread that its load leaves alive. Run from a purba checkout.
set -euo pipefail

repo=$PWD
job=$(mktemp -d /tmp/probe-1407.XXXXXX)
echo "head: $(git -C "$repo" rev-parse HEAD)"
mise run build >/dev/null 2>&1
mise exec -- python -m venv "$job/venv"
"$job/venv/bin/python" -m pip install --quiet --no-index --find-links "$repo/target/wheels" purba
"$job/venv/bin/python" -c 'import sys, sysconfig; print("python:", sys.version.split()[0], "abiflags:", repr(sysconfig.get_config_var("abiflags")))'

module() { # $1 = tests, $2 = thread or none
  local file="$job/$2-$1/test_m.py"
  mkdir -p "${file%/*}"
  printf '%s\n' '[tool.purba]' >"${file%/*}/pyproject.toml"
  {
    printf '%s\n' 'import os' 'import threading' '' 'import purba' ''
    [[ $2 == thread ]] && printf '%s\n' 'threading.Thread(target=threading.Event().wait, daemon=True).start()' ''
    for ((i = 0; i < $1; i++)); do
      printf '%s\n' '' "@purba.skip_if(os.name == \"posix\", \"skipped\")" "def test_$i():" '    assert 1 == 1'
    done
  } >"$file"
}

median() { sort -n | awk '{a[NR] = $1} END {print a[int((NR + 1) / 2)]}'; }

printf '%-7s %5s %12s %14s  %s\n' module tests 'median ms' 'ms per test' 'exit codes'
for kind in none thread; do
  for n in 1 100 250 500; do
    module "$n" "$kind"
    cd "$job/$kind-$n"
    last=$("$job/venv/bin/purba" test_m.py 2>&1 | tail -n 1) || true
    [[ $last == "$n case"*": $n skipped" ]] || { echo "unexpected: $last" >&2; exit 1; }
    times=() codes=()
    for _ in 1 2 3 4 5 6 7; do
      start=$(date +%s%N)
      code=0
      taskset -c 0-11 "$job/venv/bin/purba" test_m.py >/dev/null 2>&1 || code=$?
      times+=($((($(date +%s%N) - start) / 1000)))
      codes+=("$code")
    done
    us=$(printf '%s\n' "${times[@]}" | median)
    awk -v k="$kind" -v n="$n" -v us="$us" -v c="${codes[*]}" \
      'BEGIN {printf "%-7s %5d %12.1f %14.2f  %s\n", k, n, us / 1000, us / 1000 / n, c}'
    echo "        last line: $last"
  done
done
cd "$repo"
echo '--- thread-1/test_m.py'
cat "$job/thread-1/test_m.py"
rm -rf "$job"
```

</details>

Assisted-by: Claude:claude-opus-5-5
