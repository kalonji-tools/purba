#!/usr/bin/env bash
# Build three blind rater folders, laid out as the earlier round's were
# (proto/1293/ratings/build_blind.sh at ff39bb8d), with one project per version,
# and three purba ports that differ only in the build of purba.
# $1 = the eval folder. $2, $3 and $4 = the venvs of purba's builds A, B and C;
# each also holds pytest, oxitest, loguru and psutil.
set -euo pipefail
E="$1"
VA="$2"
VB="$3"
VC="$4"
B="$E/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1297/
K="$H/../1293/benchmark"              # the port of the earlier round
for v in "$VA" "$VB" "$VC"; do
  [ -x "$v/bin/purba" ] || {
    echo "no purba in $v" >&2
    exit 1
  }
done
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache -o -name .purba \) -prune -exec rm -rf {} +; }
copy() {
  (cd "$1" && tar --exclude=__pycache__ --exclude=.pytest_cache --exclude=.oxitest_cache --exclude=.purba --exclude=CHECKERS.txt.gz -cf - .) | (cd "$2" && tar -xf -)
  gzip -dc "$1/CHECKERS.txt.gz" >"$2/CHECKERS.txt"
}
# A venv under a neutral name, so that a path does not tell the builds apart.
link() { # $1 = the folder of the link, $2 = the venv
  mkdir -p "$(dirname "$1")"
  ln -sfn "$2" "$1"
}
pyright_config() { # $1 = the folder, $2 = the venv
  printf '{\n  "venvPath": "%s",\n  "venv": "%s",\n  "include": ["tests"]\n}\n' \
    "$(dirname "$2")" "$(basename "$2")" >"$1/pyrightconfig.json"
}

original() { # $1 = the folder, $2 = the venv
  local O="$1" V="$2"
  copy "$K/pytest" "$O"
  pyright_config "$O" "$V"
  cat >"$O/RUN.md" <<EOF
Run from this folder:

    $V/bin/pytest -v

All options: \`$V/bin/pytest --help\`.
EOF
  (cd "$O" && "$V/bin/pytest" -v -p no:cacheprovider >OUTPUT.txt 2>&1 || true)
  clean "$O"
}

oxitest_port() { # $1 = the folder, $2 = the venv
  local P="$1" V="$2"
  copy "$K/oxitest" "$P"
  pyright_config "$P" "$V"
  cat >"$P/RUN.md" <<EOF
Run from this folder (strict = "abort" comes from \`pyproject.toml\`):

    $V/bin/oxitest -vv --color=never

All options: \`$V/bin/oxitest --help\`.
EOF
  (cd "$P" && "$V/bin/oxitest" -vv --color=never >OUTPUT.txt 2>&1 || true)
  clean "$P"
}

purba_port() { # $1 = the folder, $2 = the venv, $3 = the rules (a, b or c)
  local P="$1" V="$2"
  copy "$K/purba" "$P"
  mkdir -p "$P/rules"
  cp "$H/rules-$3"/*.md "$P/rules/"
  pyright_config "$P" "$V"
  cat >"$P/RUN.md" <<EOF
Run from this folder:

    $V/bin/purba

Rules of the runner: \`rules/\`, starting with \`rules/TESTS.md\`.
EOF
  (cd "$P" && "$V/bin/purba" >OUTPUT.txt 2>&1 || true)
  clean "$P"
}

build() { # $1 rater; $2 $3 $4 $5 = the letters of oxitest, purba A, B and C
  local R="$B/rater$1" L="$E/venvs/rater$1"
  rm -rf "$R" "$L"
  mkdir -p "$R/ORIGINAL_pytest" "$R/PORT_$2" "$R/PORT_$3" "$R/PORT_$4" "$R/PORT_$5" "$R/_review"
  link "$L/ORIGINAL" "$VA"
  link "$L/$2" "$VA"
  link "$L/$3" "$VA"
  link "$L/$4" "$VB"
  link "$L/$5" "$VC"
  original "$R/ORIGINAL_pytest" "$L/ORIGINAL"
  oxitest_port "$R/PORT_$2" "$L/$2"
  purba_port "$R/PORT_$3" "$L/$3" a
  purba_port "$R/PORT_$4" "$L/$4" b
  purba_port "$R/PORT_$5" "$L/$5" c
}
# The letters come from ratings/KEY.txt.
build 1 Q S T R
build 2 R Q S T
build 3 T Q S R
