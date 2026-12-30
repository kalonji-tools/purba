#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1789. Each rater gets five copies of the tests, U to Y, one for each runner, in a drawn order.
# It draws again until no form of the line comes before another one for all three raters.
# Each run starts from a fresh copy of the letter's folder, so a file that one run leaves does not reach the next.
# Round 2 has other forms and one more test file, and its runner can run a file twice in one folder.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte> [2]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"
letters=(U V W X Y) words=(says-what says-way-out says-kept) round=$here
if [ "${4:-1}" = 2 ]; then words=(says-way-out temporary-only put-back-first) round=$here/round-2; fi
mixed() { # whether each form of $@ comes before each other one for one or two of the three
    local a b before order
    for a in "$@"; do for b in "$@"; do
        [ "$a" = "$b" ] && continue
        before=0; for order in "${forms[@]}"; do [[ $order == *$a*$b* ]] && before=$((before + 1)); done
        [ "$before" = 1 ] || [ "$before" = 2 ] || return 1
    done; done
}
while :; do
    forms=(); for _ in 1 2 3; do forms+=("$(shuf -e "${words[@]}" pytest oxitest | paste -sd' ')"); done
    mixed "${words[@]}" && break
done
for rater in 1 2 3; do echo "rater$rater ${letters[*]} = ${forms[rater - 1]}"; done >"$round/KEY.txt"
command_of() {
    case $1 in
        pytest) echo 'default=(pytest -p no:randomly "$file")' ;;
        oxitest) echo 'default=(oxitest run --serial "$file")' ;;
        *) echo "export PURBA_PROTO_WORDS=$1; default=(purba \"\$file\")" ;;
    esac
}
for rater in 1 2 3; do
    folder=$to/rater$rater; mkdir -p "$folder/_review"; read -ra form <<<"${forms[rater - 1]}"
    runner=$to/runners/$rater
    {
        echo '#!/usr/bin/env bash'
        echo 'twice=; [ "$2" = twice ] && { twice=yes; set -- "$1" "$3"; }'
        echo 'letter=$1 file=${2:-}; [ -d "'"$folder"'/$letter" ] || exit 9'
        echo 'fresh=$(mktemp -d); mkdir "$fresh/tmp"; cp -r "'"$folder"'/$letter" "$fresh/shop"; cd "$fresh/shop" || exit 9'
        echo 'trap '"'"'rm -rf "$fresh"'"'"' EXIT'
        echo 'unset COLUMNS NO_COLOR FORCE_COLOR; export TMPDIR=$fresh/tmp PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PATH="'"$purba:$other"':$PATH"'
        echo 'case $letter in'
        for index in "${!letters[@]}"; do
            copy=$folder/${letters[index]}; cp -r "$round/seeds" "$copy"
            case ${form[index]} in pytest | oxitest) cp "$here/ported/${form[index]}/"* "$copy/" ;; esac
            echo "${letters[index]}) $(command_of "${form[index]}") ;;"
        done
        echo '*) exit 9 ;; esac'
        echo '[ "$file" = -- ] && { shift 2; default=("$@"); }'
        echo "run() { $other/python -I $to/runners/screen.py 20 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\"; }"
        echo 'run; [ -n "$twice" ] && { echo; echo "[the same file again, in the same folder]"; run; }; exit 0'
    } >"$runner"
    chmod +x "$runner"
done
