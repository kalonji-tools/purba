#!/usr/bin/env bash
# shortcut: throwaway probes of #637 round 4; paths are this machine's scratch.
# 1. which import loads calendar first under pytest 9.2.0, on seed 2 of proto/1849
# 2. what the wheel of main at e7075189 prints for a key under [tool.purba]
set -uo pipefail
d=$(mktemp -d)
cp -r /tmp/claude-637/r1849/seeds/pytest/s2/. "$d/" && rm -f "$d/OUTPUT.txt"
echo '$ PYTHONPROFILEIMPORTTIME=1 pytest -q -p no:cacheprovider   # in seed 2'
(cd "$d" && PYTHONPROFILEIMPORTTIME=1 /tmp/claude-637/r1849/venv-ref/bin/pytest -q -p no:cacheprovider 2>imp.txt | tail -1)
n=$(grep -n '| *calendar$' "$d/imp.txt" | head -1 | cut -d: -f1)
m=$(awk -v n="$n" 'NR > n && /\| +importlib\.metadata$/ { print NR; exit }' "$d/imp.txt")
echo "first import of calendar: line $n of $(wc -l <"$d/imp.txt") lines of -X importtime; lines $n to $m, up to importlib.metadata:"
sed -n "${n},${m}p" "$d/imp.txt"
rm -rf "$d"
d=$(mktemp -d) && cd "$d" && git init -q && mkdir tests
printf 'def test_a():\n    assert 1 == 1, "one"\n' >tests/test_a.py
for k in 'test-fils = ["test_*.py"]' 'import-rots = ["src"]'; do
  printf '[tool.purba]\n%s\n' "$k" >pyproject.toml
  echo "\$ purba tests/test_a.py   # pyproject.toml: [tool.purba] $k; wheel of e7075189"
  /tmp/claude-637/venv312/bin/purba tests/test_a.py
  echo "exit $?"
done
cd / && rm -rf "$d"
