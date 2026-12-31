#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1885, after proto/1789/blind.sh at da34b87f. Each rater gets five copies of the tests, U to Y, one for each runner, in a drawn order.
# It draws again until no form of the line comes before another one for all three raters.
# Each run starts from a fresh copy of the letter's folder.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"
letters=(U V W X Y) words=(names-the-line names-the-raiser names-raiser-or-step)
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
for rater in 1 2 3; do echo "rater$rater ${letters[*]} = ${forms[rater - 1]}"; done >"$here/KEY.txt"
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
        echo 'letter=$1 file=${2:-}; [ -d "'"$folder"'/$letter" ] || exit 9'
        echo 'fresh=$(mktemp -d); mkdir "$fresh/tmp"; cp -r "'"$folder"'/$letter" "$fresh/shop"; cd "$fresh/shop" || exit 9'
        echo 'trap '"'"'rm -rf "$fresh"'"'"' EXIT'
        echo 'unset COLUMNS NO_COLOR FORCE_COLOR; export TMPDIR=$fresh/tmp PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PATH="'"$purba:$other"':$PATH"'
        echo 'case $letter in'
        for index in "${!letters[@]}"; do
            copy=$folder/${letters[index]}; cp -r "$here/seeds" "$copy"
            case ${form[index]} in pytest | oxitest) kind=${form[index]} ;; *) kind=purba ;; esac
            cp "$here/config/$kind/pyproject.toml" "$copy/"
            echo "${letters[index]}) $(command_of "${form[index]}") ;;"
        done
        echo '*) exit 9 ;; esac'
        echo '[ "$file" = -- ] && { shift 2; default=("$@"); }'
        echo "$other/python -I $to/runners/screen.py 20 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\""
    } >"$runner"
    chmod +x "$runner"
done
