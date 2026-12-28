#!/usr/bin/env bash
# PROTOTYPE (#1906), throwaway: what each candidate costs, with the candidates in turn in each round.
# usage: cost.sh <purba> <rounds>
set -euo pipefail
purba=$(realpath "${1:?purba}")
rounds=${2:?rounds}
home=$(mktemp -d)
trap 'rm -r "$home"' EXIT
write() {
  mkdir -p "$home/$1"
  printf '[tool.purba]\n' >"$home/$1/pyproject.toml"
  printf '%b' "$3" >"$home/$1/test_one.py"
  for ((i = 0; i < $2; i++)); do
    printf '\n\ndef test_%d() -> None:\n    got = 1\n    assert got == 1\n' "$i" >>"$home/$1/test_one.py"
  done
}
write "960 trivial tests" 960 ''
write "100 tests, numpy and Faker and factory_boy" 100 'import factory.random\nimport faker\nimport numpy as np\n\nFAKE = faker.Faker()\nDRAWN = np.random.random()\n'
export PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_SEED=7
for ((round = 0; round < rounds; round++)); do
  for folder in "$home"/*/; do
    cd "$folder"
    for n in 1 4; do
      for mode in main seed name feed; do
        start=$(date +%s%N)
        PURBA_PROTO_CASES=$n PURBA_PROTO_SEED=$mode "$purba" . >out 2>&1 || { tail -3 out; exit 1; }
        echo "$(basename "$folder"), N=$n, $mode: $((($(date +%s%N) - start) / 1000000))"
      done
    done
  done
done | awk -F': ' '{ took[$1] = took[$1] " " $2; if (!($1 in at)) { at[$1] = ++rows; name[rows] = $1 } }
  END { for (row = 1; row <= rows; row++) { n = split(took[name[row]], t, " "); for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++) if (t[j] + 0 < t[i] + 0) { s = t[i]; t[i] = t[j]; t[j] = s }
    printf "%-56s median %5d ms   from %d to %d\n", name[row], t[int((n + 1) / 2)], t[1], t[n] } }'
