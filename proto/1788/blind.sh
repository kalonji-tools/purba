#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1788. Each rater gets five copies of the tests, U to Y, one for each runner, in a drawn order.
# A copy of purba has one of three words of the line and one of three names of the put-back, in other pairs for each rater.
# It draws again until no word comes before another one for all three raters, and no name either.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"
lefts=(cannot-remove the-case-left way-out) backs=(not-put-back changed-in-reading reading-not-undone)
mixed() { # whether each form of $@ comes before each other one for one or two of the three
    local a b before order
    for a in "$@"; do for b in "$@"; do
        [ "$a" = "$b" ] && continue
        before=0; for order in "${forms[@]}"; do [[ $order == *$a*$b* ]] && before=$((before + 1)); done
        [ "$before" = 1 ] || [ "$before" = 2 ] || return 1
    done; done
}
while :; do
    forms=()
    for rater in 0 1 2; do
        pairs=(); for i in 0 1 2; do pairs+=("${lefts[i]}+${backs[(i + rater) % 3]}"); done
        forms+=("$(shuf -e "${pairs[@]}" pytest oxitest | paste -sd' ')")
    done
    mixed "${lefts[@]}" && mixed "${backs[@]}" && break
done
for rater in 1 2 3; do echo "rater$rater U V W X Y = ${forms[rater - 1]}"; done >"$here/KEY.txt"
command_of() {
    case $1 in
        pytest) echo 'default=(pytest -p no:randomly "$file")' ;;
        oxitest) echo 'default=(oxitest run --serial "$file")' ;;
        *) echo "export PURBA_PROTO_LOCKS=stay PURBA_PROTO_LEFT=${1%+*} PURBA_PROTO_BACK=${1#*+}; default=(purba \"\$file\")" ;;
    esac
}
for rater in 1 2 3; do
    folder=$to/rater$rater; mkdir -p "$folder/_review"; read -ra form <<<"${forms[rater - 1]}"
    letters=(U V W X Y); runner=$to/runners/$rater; cp -r "$here/bin" "$to/runners/bin$rater"
    {
        echo '#!/usr/bin/env bash'
        echo 'letter=$1 file=${2:-}; cd "'"$folder"'/$letter" || exit 9'
        echo 'unset COLUMNS NO_COLOR FORCE_COLOR; export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PATH="'"$to/runners/bin$rater:$purba:$other"':$PATH"'
        echo 'TMPDIR=$(mktemp -d); export TMPDIR; trap '"'"'chmod -R u+rwx "$TMPDIR"; rm -rf "$TMPDIR"'"'"' EXIT'
        echo 'case $letter in'
        for index in 0 1 2 3 4; do
            copy=$folder/${letters[index]}; cp -r "$here/seeds" "$copy"
            case ${form[index]} in pytest | oxitest) cp "$here/ported/${form[index]}/"* "$copy/" ;; esac
            echo "${letters[index]}) $(command_of "${form[index]}") ;;"
        done
        echo '*) exit 9 ;; esac'
        echo '[ "$file" = -- ] && { shift 2; default=("$@"); }'
        echo "$other/python -I $to/runners/screen.py 20 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\""
    } >"$runner"
    chmod +x "$runner"
done
