#!/usr/bin/env bash
# Build three blind rater folders, laid out as the 1341 rating was
# (proto/1341/ratings/build_blind.sh at 4eefc847), with three ports under the
# letters K, M and W: oxitest, purba with a tag on the decorator, and purba with
# a tag in a comment. The letters form a Latin square (KEY.txt).
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
B="$E/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1347/
K="$H/benchmark"
[ -x "$E/.venv/bin/python" ] || {
  echo "make $E/.venv first" >&2
  exit 1
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache -o -name .purba \) -prune -exec rm -rf {} +; }
copy() {
  (cd "$1" && tar --exclude=__pycache__ --exclude=.pytest_cache --exclude=.oxitest_cache --exclude=.purba --exclude=CHECKERS.txt.gz -cf - .) | (cd "$2" && tar -xf -)
  gzip -dc "$1/CHECKERS.txt.gz" >"$2/CHECKERS.txt"
}
pyright_config() { printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "include": ["tests"]\n}\n' "$E" >"$1/pyrightconfig.json"; }

original() { # $1 = the folder
  local O="$1"
  copy "$K/pytest" "$O"
  pyright_config "$O"
  cat >"$O/RUN.md" <<EOF
Run from this folder:

    $E/.venv/bin/pytest -v

Only the tests marked smoke:

    $E/.venv/bin/pytest -v -m smoke

Only the tests that failed in the last run:

    $E/.venv/bin/pytest -v --lf
EOF
  (cd "$O" && "$E/.venv/bin/pytest" -v -p no:cacheprovider >OUTPUT.txt 2>&1 || true)
  clean "$O"
}

oxitest_port() { # $1 = the folder
  local P="$1"
  copy "$K/oxitest" "$P"
  pyright_config "$P"
  cat >"$P/RUN.md" <<EOF
Run from this folder (strict = "abort" comes from \`pyproject.toml\`):

    $E/.venv/bin/oxitest -vv --color=never

Only the tests marked smoke:

    $E/.venv/bin/oxitest -vv --color=never -E 'mark(smoke)'

Only the tests that failed in the last run:

    $E/.venv/bin/oxitest -vv --color=never --lf

All options: \`$E/.venv/bin/oxitest --help\`.
EOF
  (cd "$P" && "$E/.venv/bin/oxitest" -vv --color=never >OUTPUT.txt 2>&1 || true)
  clean "$P"
}

purba_port() { # $1 = the folder, $2 = the form: decorator or comment
  local P="$1"
  copy "$K/purba-$2" "$P"
  mkdir -p "$P/rules"
  cp "$H"/rules/*.md "$H/rules-$2/TAGS.md" "$P/rules/"
  pyright_config "$P"
  cat >"$P/RUN.md" <<EOF
Run from this folder:

    $E/.venv/bin/purba tests

Only the tests tagged smoke:

    $E/.venv/bin/purba 'tag(smoke)'

Only the tests that failed: the command that the last line of a run names.

Rules of the runner: \`rules/\`, starting with \`rules/TESTS.md\`.
EOF
  (cd "$P" && "$E/.venv/bin/purba" tests >OUTPUT.txt 2>&1 || true)
  clean "$P"
}

port() { # $1 = the folder, $2 = the version
  case "$2" in
    oxitest) oxitest_port "$1" ;;
    decorator | comment) purba_port "$1" "$2" ;;
  esac
}

build() { # $1 rater, then the versions under K, M and W
  local R="$B/rater$1"
  rm -rf "$R"
  mkdir -p "$R/ORIGINAL_pytest" "$R/PORT_K" "$R/PORT_M" "$R/PORT_W" "$R/_review"
  original "$R/ORIGINAL_pytest"
  port "$R/PORT_K" "$2"
  port "$R/PORT_M" "$3"
  port "$R/PORT_W" "$4"
}
build 1 oxitest decorator comment
build 2 comment oxitest decorator
build 3 decorator comment oxitest
