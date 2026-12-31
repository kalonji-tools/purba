#!/usr/bin/env bash
# scen5.sh <file.py>...: the scenarios of proto/1967 on main and on proto5, on three versions
T=/tmp/claude-1967; S=~/purba.proto-1967-held-output/proto/1967/scenarios
one() { local d; d=$(mktemp -d); cp "$S/$2" "$d/"; echo '[tool.purba]' > "$d/pyproject.toml"; (cd "$d" || exit; PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_WORDS=names-raiser-or-step timeout 60 "$T/venv-$1/bin/purba" "$2" --random-seed 1 $ARGS </dev/null 2>"$T/e5.$1.$2"; echo "[exit $?]") | sed -E -e "s#$d/##g" > "$T/s5.$1.$2"; sed 's/^/stderr: /' "$T/e5.$1.$2" >> "$T/s5.$1.$2"; rm -rf "$d"; }
for f in "$@"; do for v in proto5 proto5-313 proto5-312 main; do one $v "$f" & done; done; wait
for f in "$@"; do echo "== $f"; cat -v "$T/s5.proto5.$f"; for v in 313 312; do cmp -s "$T/s5.proto5.$f" "$T/s5.proto5-$v.$f" || { echo "-- 3.$v differs"; diff "$T/s5.proto5.$f" "$T/s5.proto5-$v.$f"; }; done; done
