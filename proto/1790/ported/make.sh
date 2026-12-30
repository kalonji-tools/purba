#!/usr/bin/env bash
# make.sh: writes the ports to pytest and to oxitest from the seeds; a fixture of each stock, its cleanup after a yield
set -euo pipefail
cd "$(dirname "$0")"
stock() { # <decorator> <name> <class> <body of the cleanup>
  printf '\n\n%s\ndef %s() -> Iterator[%s]:\n    %s = %s(DATA / "%s")\n    yield %s\n    %s\n' "$1" "$2" "$3" "$2" "$3" "$4" "$2" "$5"
}
all() { # <decorator>
  stock "$1" orders Orders orders.db 'orders.run("delete from orders")'
  stock "$1" site Site site.json 'site.path.unlink()'
  stock "$1" feed Feed feed.txt 'feed.path.unlink()'
  stock "$1" ledger Ledger ledger.txt 'ledger.path.with_suffix(".old").unlink(missing_ok=True)'
  stock "$1" till Till till.json 'till.path.unlink()'
}
imports='from collections.abc import Iterator
from pathlib import Path
%s
from shop.feed import Feed
from shop.ledger import Ledger
from shop.orders import Orders
from shop.site import Site
from shop.till import Till

DATA = Path("data")'
# shellcheck disable=SC2059
{ printf "$imports" $'\nimport pytest\n'; all '@pytest.fixture'; } > pytest/conftest.py
# shellcheck disable=SC2059
{ printf "$imports" $'\nimport oxitest\n'; printf '\n\nfx = oxitest.Fixtures()'; all '@fx.fixture'; } > oxitest/conftest.py
for test in ../seeds/test_*.py; do
  name=$(basename "$test" .py); name=${name#test_}
  sed -E '/^from (purba|stocks) import/d; s/ = use\([A-Za-z]+\)//' "$test" | sed '1{/^$/d}' > "pytest/test_$name.py"
  { printf 'from conftest import %s\nfrom oxitest import Fixture\n\n' "$name"; sed -E "s/^(def .*\($name: )([A-Za-z]+)\)/\1Fixture[\2])/" "pytest/test_$name.py"; } > "oxitest/test_$name.py"
done
printf '[tool.pytest.ini_options]\naddopts = "-p no:cacheprovider"\n' > pytest/pyproject.toml
printf '[tool.oxitest]\n' > oxitest/pyproject.toml
