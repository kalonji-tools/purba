#!/usr/bin/env bash
# what prints when a module is refused, raises as it loads, or does not parse. Usage: unrun.sh <venv of purba>
venv=$1; O=$(mktemp -d); cd "$O" || exit 1
printf '[tool.purba]\n' >pyproject.toml
printf 'def test_a() -> None:\n    value = 1\n    other = 2\n    assert value == other\n' >test_refused.py
printf 'import random\n\nprice = random.randint(1, 1000)\nraise RuntimeError(f"price {price}")\n\n\ndef test_a() -> None:\n    value = 1\n    assert value == 1\n' >test_load.py
printf 'def test_a() -> None\n    value = 1\n    assert value == 1\n' >test_syntax.py
export PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked PURBA_PROTO_FIXES=1 PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1
for file in test_refused.py test_syntax.py "test_load.py --random-seed 81" "test_load.py --random-seed 81"; do echo "\$ purba $file"; $venv/bin/purba $file; echo "[exit $?]"; done
