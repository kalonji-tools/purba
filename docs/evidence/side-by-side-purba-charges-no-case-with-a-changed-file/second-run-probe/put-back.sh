#!/usr/bin/env bash
# Does a run at 1 name the test that changed the tree in a first run at 4, once the tester put the folder back as it was?
# Usage: again.sh <the purba of the prototype of #1859, a wheel of cb90301e>. Its walk after each case prints whom it names.
set -uo pipefail
work=$(mktemp -d)
module() { # the body of the test that acts
    printf 'import os\nimport pathlib\nimport time\n\nimport shop\n'
    for i in 0 1 2 3 4 5 6; do printf '\n\ndef test_quiet_%s() -> None:\n    time.sleep(0.02)\n    got = 1\n    assert got == 1\n' "$i"; done
    printf '\n\ndef test_acts() -> None:\n    %s\n    got = 1\n    assert got == 1\n' "$1"
}
try() { # what the test does, its body
    rm -rf "$work/project"
    mkdir "$work/project"
    cd "$work/project" || exit 1
    printf '[tool.purba]\n' > pyproject.toml
    echo keep > kept.txt
    printf 'import os\nimport pathlib\n\n\ndef cache() -> None:\n    if not os.path.exists("made.txt"):\n        pathlib.Path("made.txt").write_text("x")\n' > shop.py
    module "$2" > test_a.py
    printf '%s\n' "$1"
    for n in 4 1; do
        if [[ $n == 1 ]]; then
            rm -rf made made.txt
            echo keep > kept.txt
        fi
        out=$(PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=. PURBA_PROTO_CASES=$n PURBA_PROTO_WALK=case PURBA_PROTO_TIMES="$work/times" "$purba" test_a.py 2>&1)
        rm -f "$work/times"
        printf '   run at %s: %s; the walk names: %s\n' "$n" "$(tail -1 <<< "$out")" "$(sed -n 's/.*(between the walks: \(.*\))$/\1/p' <<< "$out" | paste -sd'|' | sed 's/^$/nobody/')"
    done
}
purba=$1
try 'appends to a file' $'with open("kept.txt", "a") as file:\n        file.write("row")'
try 'makes a file, and writes it again each time' 'pathlib.Path("made.txt").write_text("x")'
try 'makes a file only when it is not there' 'shop.cache()'
try 'makes a folder, and raises when it is there' 'os.mkdir("made"); pathlib.Path("made/f").write_text("x")'
try 'removes a file, and raises when it is not there' 'pathlib.Path("kept.txt").unlink()'
try 'removes a file if it is there' 'pathlib.Path("kept.txt").unlink(missing_ok=True)'
rm -r "$work"
