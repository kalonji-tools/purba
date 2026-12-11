#!/usr/bin/env bash
# Seed the three breaches of the rating in fresh copies of each form's port, run the whole port
# and then the seeded file alone, and print what the runner said and its exit code. Then run
# pytest's reader file alone on a fresh install and after a whole run.
# $1 = the eval folder; $2 = the oxitest wheel. Run from anywhere:
#   bash redteam.sh <eval> <wheel> > redteam.txt 2>&1
set -u
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1470/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${H}/benchmark"
V="${E}/venv-redteam"
rm -rf "${V}" && bash "${H}/ratings/mkvenv.sh" "${V}" "$2"
W="$(mktemp -d)"
trap 'rm -rf "${W}"' EXIT
fold() { sed -E "s#${W}/[a-z]+#.#g; s#${V}#<venv>#g; s/seed [0-9]+/seed N/; s/ · slowest .*//; s/pid=[0-9]+/pid=N/"; }

form() { # form <one|any>: a fresh copy of the port, with its runner and cases.py
  rm -rf "${W}/$1" && cp -r "${K}/$1" "${W}/$1"
  cp "${F}/run.py" "${W}/$1/run.py"
  cp "${H}/rules/cases_$1.py" "${W}/$1/cases.py"
}
go() { # go <one|any> <seed> <file…>
  local f="$1" seed="$2"
  shift 2
  echo "\$ [$f, seed $seed] python run.py $*"
  (cd "${W}/${f}" && "${V}/bin/python" run.py "$@" >"${W}/out" 2>&1)
  local rc=$?
  grep -E '^(── | [a-z_]+  \(|   [!⊘✗]|       \[|       [a-z]|══)' "${W}/out" | fold
  echo "exit ${rc}"
  echo
}

for f in one any; do
  # (a) a case of a test of another module
  form "${f}"
  cat >"${W}/${f}/tests/loguru/test_more.py" <<'EOF'
from cases import case, use
from test_add_option_format import test_format, writer

format_question = case(test_format, message="h", format="{message}?", expected="h?\n", writer=use(writer))
EOF
  go "${f}" a tests
  go "${f}" a tests/loguru/test_more.py

  # (b) a test that takes a stage of another module
  form "${f}"
  if [[ "${f}" == one ]]; then
    cat >"${W}/${f}/tests/openfisca/test_more.py" <<'EOF'
from pathlib import Path

import pandas as pd
from cases import use
from test_write_parquet import one_file_per_entity


def test_household_rows(location: Path = use(one_file_per_entity)) -> None:
    table = pd.read_parquet(
        Path(location) / "openfisca_survey_manager/tests/data_files/test_parquet_collection/household.parquet"
    )
    assert len(table) == 4
EOF
  else
    cat >"${W}/${f}/tests/openfisca/test_more.py" <<'EOF'
from pathlib import Path

import pandas as pd
from cases import use
from test_write_parquet import one_file_per_entity


def test_household_rows(parquet_dir: str = use(one_file_per_entity)) -> None:
    table = pd.read_parquet(Path(parquet_dir) / "household.parquet")
    assert len(table) == 4
EOF
  fi
  go "${f}" b tests
  go "${f}" b tests/openfisca/test_more.py

  # (c) a case that names a fixture
  form "${f}"
  printf '\nwriter_case = case(writer)\n' >>"${W}/${f}/tests/loguru/test_add_option_format.py"
  go "${f}" c tests/loguru/test_add_option_format.py
done

# rater 3's probe: a stage that leaves a file in the run folder fails, and the later stage runs.
# The runner at 7d7d4d03 does the same, so the fault is older than this rating.
for which in 7d7d4d03 this; do
  rm -rf "${W}/tree" && mkdir -p "${W}/tree/tests"
  if [[ "${which}" == this ]]; then
    cp "${F}/run.py" "${H}/rules/cases_any.py" "${W}/tree/" && mv "${W}/tree/cases_any.py" "${W}/tree/cases.py"
  else
    git -C "${F}" show 7d7d4d03:prototypes/1015-form/run.py >"${W}/tree/run.py"
    git -C "${F}" show 7d7d4d03:prototypes/1015-form/cases.py >"${W}/tree/cases.py"
  fi
  cat >"${W}/tree/tests/test_infolder.py" <<'EOF'
import pandas as pd
from cases import case, use


def test_write() -> str:
    pd.DataFrame({"x": [1, 2]}).to_parquet("two.parquet")
    assert len(pd.read_parquet("two.parquet")) == 2
    return "two.parquet"


written = case(test_write)


def test_read(path: str = use(written)) -> None:
    assert len(pd.read_parquet(path)) == 2
EOF
  echo "\$ [runner at ${which}] FORM_DEFAULTS=none python run.py tests"
  (cd "${W}/tree" && FORM_DEFAULTS=none "${V}/bin/python" run.py tests >"${W}/out" 2>&1)
  rc=$?
  grep -E '^( [a-z_]+  \(|   [!⊘✗✓]|       what|══)' "${W}/out" | fold
  echo "exit ${rc}"
  echo
done

# pytest: the reader file alone on a fresh install, then a whole run, then the reader file alone
D="${V}/lib/python3.12/site-packages/openfisca_survey_manager/tests/data_files"
rm -rf "${D}/test_parquet_collection"
rm -rf "${W}/pytest" && cp -r "${K}/pytest" "${W}/pytest"
for args in "tests/openfisca/test_add_survey_to_collection.py" "tests" "tests/openfisca/test_add_survey_to_collection.py"; do
  echo "\$ [pytest] pytest -q -p no:cacheprovider ${args}"
  # shellcheck disable=SC2086 # args is one path, or "tests"
  (cd "${W}/pytest" && "${V}/bin/pytest" -q -p no:cacheprovider ${args} >"${W}/out" 2>&1)
  rc=$?
  grep -E 'passed|failed|FileNotFound|ignoring the marker' "${W}/out" | tail -n 3 | fold
  echo "exit ${rc}"
  echo
done
