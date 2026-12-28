#!/usr/bin/env bash
# the order of a set under one seed, with purba as it is and started again with the seed as the hash seed, and the time of each. Usage: again.sh <venv of purba>
set -u; venv=$1; here=$(cd "$(dirname "$0")" && pwd); Y=$venv/bin/python; O=$(mktemp -d); cd "$O" || exit 1; cp $here/again.py .; printf "[tool.purba]\n" >pyproject.toml; mkdir shop; : >shop/__init__.py
printf 'def names() -> list[str]:\n    return list({"Ann", "Ben", "Cas", "Dee", "Eve", "Fay"})\n' >shop/team.py
printf 'from shop.team import names\n\n\ndef test_first() -> None:\n    first = names()[0]\n    assert first == "nobody"\n' >test_set.py
export PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked PURBA_PROTO_FIXES=1 PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1
unset PYTHONHASHSEED
echo "as it is, --random-seed 81:"; for i in 1 2 3 4 5 6; do $venv/bin/purba test_set.py --random-seed 81 | grep reading; done
echo "started again, --random-seed 81:"; for i in 1 2 3 4 5 6; do $Y again.py test_set.py --random-seed 81 | grep reading; done
echo "no seed given │ then the printed command:"; for i in 1 2 3 4; do $Y again.py test_set.py >o; r=$(sed -n 's/^rerun.*: purba //p' o); echo "$(grep reading o) │ $($Y again.py $r | grep reading) │ $r"; done
t(){ s=$(date +%s%N); for i in $(seq 40); do "$@" >/dev/null 2>&1; done; e=$(date +%s%N); echo "$(( (e-s)/40000 )) us  $label"; }
for round in 1 2 3; do label=once t $venv/bin/purba test_set.py; label="started again" t $Y again.py test_set.py; done
