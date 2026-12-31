#!/usr/bin/env bash
# cost.sh <commit> <bin folder of its wheel> <commit> <bin folder of its wheel>
#
# Times 40 trivial tests in trees of three sizes, on the wheel of a commit with no walk and
# on that of a commit with it, in turn. Each wheel runs 5 times in each tree, after one run
# that does not count. A tree has 40 files in a folder.
trees=$(mktemp -d)
declare -A bin=(["$1"]=$2 ["$3"]=$4)
echo "cost.sh, on Linux $(uname -r), $("$4/python" -V): milliseconds of 40 trivial tests, 5 runs each, sorted"
for files in 800 20000 60000; do
  mkdir "${trees}/${files}" && cd "${trees}/${files}" || exit
  printf '[tool.purba]\n' >pyproject.toml
  for ((test = 1; test <= 40; test++)); do
    printf 'def test_%d() -> None:\n    total = 1 + 1\n    assert total == 2\n\n\n' "${test}"
  done >test_forty.py
  for ((folder = 0; folder < files / 40; folder++)); do
    mkdir -p "src/${folder}" && touch "src/${folder}/"{1..40}.py
  done
  for commit in "$1" "$3"; do "${bin[${commit}]}/purba" test_forty.py >out || exit; done
  for _ in 1 2 3 4 5; do
    for commit in "$1" "$3"; do
      start=$(date +%s%N)
      "${bin[${commit}]}/purba" test_forty.py >out
      echo "${commit} $((($(date +%s%N) - start) / 1000000))"
    done
  done >"${trees}/${files}.ms"
  for commit in "$1" "$3"; do
    echo "${files} files, ${commit}: $(sed -n "s/^${commit} //p" "${trees}/${files}.ms" | sort -n | paste -sd' ')"
  done
done
rm -r "${trees}"
