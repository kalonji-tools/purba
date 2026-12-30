#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1790. Each rater gets five copies of the tests, U to Y, one for each runner, in a drawn order.
# A copy of purba has one of three forms of each of the two lines, in other pairs for each rater.
# It draws again until no form of a line comes before another one for all three raters.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"
letters=(U V W X Y) key=$here/KEY.txt
words=(names-the-reading names-the-moment states-the-rule)
mixed() { # <0: the changed line, 1: the raised line>: whether each form comes before each other one for one or two of the three
    local a b before order at="$1" place_a place_b index form
    for a in "${words[@]}"; do for b in "${words[@]}"; do
        [ "$a" = "$b" ] && continue
        before=0
        for order in "${forms[@]}"; do
            index=0 place_a=0 place_b=0
            for form in $order; do
                index=$((index + 1))
                [[ $form == *+* ]] || continue
                if [ "$at" = 0 ]; then form=${form%+*}; else form=${form#*+}; fi
                if [ "$form" = "$a" ]; then place_a=$index; fi
                if [ "$form" = "$b" ]; then place_b=$index; fi
            done
            if [ "$place_a" -lt "$place_b" ]; then before=$((before + 1)); fi
        done
        [ "$before" = 1 ] || [ "$before" = 2 ] || return 1
    done; done
}
while :; do
    forms=()
    for rater in 0 1 2; do
        pairs=(); for i in 0 1 2; do pairs+=("${words[i]}+${words[(i + rater) % 3]}"); done
        forms+=("$(shuf -e "${pairs[@]}" pytest oxitest | paste -sd' ')")
    done
    mixed 0 && mixed 1 && break
done
for rater in 1 2 3; do echo "rater$rater ${letters[*]} = ${forms[rater - 1]}"; done >"$key"
command_of() {
    case $1 in
        pytest) echo 'default=(pytest -p no:randomly "$file")' ;;
        oxitest) echo 'default=(oxitest run --serial "$file")' ;;
        *) echo "export PURBA_PROTO_CHANGED=${1%+*} PURBA_PROTO_RAISED=${1#*+}; default=(purba \"\$file\")" ;;
    esac
}
for rater in 1 2 3; do
    folder=$to/rater$rater; mkdir -p "$folder/_review"; read -ra form <<<"${forms[rater - 1]}"
    runner=$to/runners/$rater
    {
        echo '#!/usr/bin/env bash'
        echo 'letter=$1 file=${2:-}; cd "'"$folder"'/$letter" || exit 9'
        echo 'unset COLUMNS NO_COLOR FORCE_COLOR; export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PATH="'"$purba:$other"':$PATH"'
        echo 'case $letter in'
        for index in "${!letters[@]}"; do
            copy=$folder/${letters[index]}; cp -r "$here/seeds" "$copy"
            case ${form[index]} in pytest | oxitest) rm "$copy/stocks.py"; cp "$here/ported/${form[index]}/"* "$copy/" ;; esac
            echo "${letters[index]}) $(command_of "${form[index]}") ;;"
        done
        echo '*) exit 9 ;; esac'
        echo '[ "$file" = -- ] && { shift 2; default=("$@"); }'
        echo "$other/python -I $to/runners/screen.py 20 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\""
    } >"$runner"
    chmod +x "$runner"
done
