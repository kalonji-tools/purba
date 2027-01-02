#!/usr/bin/env bash
# edges.sh: what an early import could change, with (purba) and without (off) it, on 3.14, 3.13 and 3.12.
# For each scene: same, or both outputs.
T=/tmp/claude-1799
W=$(mktemp -d $T/edges-XXXX); cd "$W" || exit 1; export PURBA_RANDOM_SEED=81 XDG_CONFIG_HOME=$W/none
pass='def test_a():\n    got = 1\n    assert got == 1\n'
scene() { mkdir -p "$1"; printf '[tool.purba]\n' >"$1/pyproject.toml"; printf "$pass" >"$1/test_a.py"; }
for name in inspect ast token dis tokenize annotationlib; do scene "hides-$name"; printf 'X = 1\n' >"hides-$name/$name.py"; done
scene tests-in-inspect; rm tests-in-inspect/test_a.py; printf "$pass" >tests-in-inspect/inspect.py
scene package; mkdir package/pkg; touch package/pkg/__init__.py; printf "$pass" >package/pkg/inspect.py; printf 'from pkg import inspect\n\n\n'"$pass" >package/test_a.py
scene broken; mkdir broken-path; printf 'raise RuntimeError("my own inspect")\n' >broken-path/inspect.py
scene other; mkdir other-path; printf 'X = 1\n' >other-path/inspect.py
scene warns-error
scene bytes; printf 'import sys\n\nGONE = sys.modules.pop("inspect", None)\n\n\n'"$pass" >bytes/test_a.py
scene no-name; printf 'def test_a():\n    got = inspect\n    assert got == 1\n' >no-name/test_a.py
scene submodule; printf 'import importlib\n\n\ndef test_a():\n    got = importlib.machinery.__name__\n    assert got == "importlib.machinery"\n' >submodule/test_a.py
scene body-sees; printf 'import sys\n\n\ndef test_a():\n    got = str("inspect" in sys.modules)\n    assert got == "True"\n' >body-sees/test_a.py
scene load-sees; printf 'import sys\n\nHELD = "inspect" in sys.modules\n\n\ndef test_a():\n    got = HELD\n    assert not got\n' >load-sees/test_a.py
run() {
  v=$1 R=$W/out-$1; mkdir "$R"
  for s in */; do s=${s%/}; [[ -e $s/pyproject.toml ]] || continue
    for way in off purba; do
      cp -R "$s" "$R/$s-$way"
      ( cd "$R/$s-$way" || exit
        file=; [[ $s == tests-in-inspect ]] && file=inspect.py
        case $s in broken | other) export PYTHONPATH=$W/$s-path ;; warns-error) export PYTHONWARNINGS=error ;; esac
        PURBA_PROTO_AT=$way timeout 20 "$T/venv-proto-$v/bin/purba" $file >"$R/$s.$way" 2>&1; echo "exit $?" >>"$R/$s.$way" )
    done
    if cmp -s "$R/$s.off" "$R/$s.purba"; then echo "$v same    $s: $(head -1 "$R/$s.off" | cut -c1-120) | $(tail -1 "$R/$s.off")"
    else echo "$v DIFFERS $s"; sed 's/^/        off   | /' "$R/$s.off"; sed 's/^/        purba | /' "$R/$s.purba"; fi
  done >"$R.txt"
}
for v in 3.14 3.13 3.12; do run $v & done; wait; cat out-*.txt
