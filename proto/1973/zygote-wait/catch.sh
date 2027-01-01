#!/usr/bin/env bash
# catch.sh <i> <venv>: one run; where it still runs after 2.5 s, what each of its processes waits for
here=$(cd "$(dirname "$0")" && pwd); d=$(mktemp -d /tmp/claude-1973/z-XXXXXX); cp -r "$here/run" "$d/run"; cd "$d/run" || exit; printf "[tool.purba]\n" >pyproject.toml
sed -i "s/time.sleep(6)/time.sleep(${3:-6})/" leave.py
s=$(date +%s%N); "/tmp/claude-1973/venv-$2-3.14/bin/purba" --random-seed 81 test_held.py >out 2>&1 & p=$!
sleep 2.5
if kill -0 $p 2>/dev/null; then
  { echo "run $1: after 2.5 s, out holds $(wc -l <out) lines"
    for q in $p $(pgrep -P $p) ; do echo "  pid $q $([ $q = $p ] && echo purba) state $(awk '/^State/{print $2}' /proc/$q/status) in $(cat /proc/$q/wchan) $(cat /proc/$q/syscall | cut -d' ' -f1-4) held=$(cat ../held)"; done; } >../caught
fi
wait $p; e=$((($(date +%s%N) - s) / 1000000))
[ -f ../caught ] && { cat ../caught; echo "  ended after $e ms"; }
exit 0
