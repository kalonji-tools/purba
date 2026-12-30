#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1912 and #1847. Each rater gets five copies of one project,
# V to Z, one for each form, and six copies of another, L1 to L6, each in a drawn order.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"; : >"$here/KEY.txt"
switches='PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked PURBA_PROTO_FIXES=1'
command_of() {
    case $1 in
        failures | silent) echo "export $switches; default=(purba)" ;;
        count | passed) echo "export $switches PURBA_PROTO_RERUN=$1; default=(purba)" ;;
        says | newer | both) echo "export $switches PURBA_PROTO_STALE=$1; default=(purba)" ;;
        pytest*) echo 'default=(pytest)' ;;
        oxitest*) echo 'default=(oxitest run --serial)' ;;
    esac
}
# Draws an order for each rater, until no two raters get one order, and no two forms of purba
# stand in the same order for all three. Usage: draw <forms of purba, with +> <other forms>
draw() {
    local forms=() ours=() one two before
    IFS=+ read -ra ours <<<"$1"; read -ra forms <<<"${1//+/ } $2"
    while :; do
        orders=(); for _ in 1 2 3; do orders+=("$(shuf -e "${forms[@]}" | tr '\n' ' ')"); done
        [ "$(printf '%s\n' "${orders[@]}" | sort -u | wc -l)" = 3 ] || continue
        for one in "${ours[@]}"; do for two in "${ours[@]}"; do
            [ "$one" != "$two" ] || continue
            before=0; for order in "${orders[@]}"; do case " $order" in *" $one "*" $two "*) before=$((before + 1)) ;; esac; done
            [ $((before % 3)) != 0 ] || continue 3
        done; done
        return
    done
}
draw failures+count+passed 'pytest oxitest'; ends=("${orders[@]}")
draw silent+says+newer+both 'pytest-older oxitest-older'; older=("${orders[@]}")
letters=(V W X Y Z L1 L2 L3 L4 L5 L6)
for rater in 1 2 3; do
    folder=$to/rater$rater; mkdir -p "$folder/_review"
    read -ra all <<<"${ends[rater - 1]} ${older[rater - 1]}"
    echo "rater$rater ${letters[*]} = ${all[*]}" >>"$here/KEY.txt"
    runner=$to/runners/$rater
    {
        echo '#!/usr/bin/env bash'
        echo 'letter=$1; shift; cd "'"$folder"'/$letter" || exit 9'
        echo 'unset COLUMNS NO_COLOR FORCE_COLOR; export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PATH="'"$purba:$other"':$PATH"'
        echo 'case $letter in'
        for index in "${!letters[@]}"; do
            copy=$folder/${letters[index]}; form=${all[index]}
            case $form in
                failures | count | passed) cp -r "$here/ends/purba" "$copy" ;;
                pytest | oxitest) cp -r "$here/ends/$form" "$copy" ;;
                *) cp -r "$here/older" "$copy"; rm -r "$copy/ported" ;;
            esac
            case $form in *-older) cp "$here/older/ported/${form%-older}.toml" "$copy/pyproject.toml" ;; esac
            echo "${letters[index]}) $(command_of "$form") ;;"
        done
        echo 'esac'
        echo 'if [ "${1:-}" = -- ]; then shift; default=("$@"); else default+=("$@"); fi'
        echo 'echo "\$ ${default[*]}"'
        echo "exec $other/python -I $to/runners/screen.py 20 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\""
    } >"$runner"
    chmod +x "$runner"
    sed -n '/^```text$/,/^```$/p' "$here/RATER_PROMPT.md" | sed '1d;$d' | sed "s/<n>/$rater/g" >"$folder/PROMPT.md"
done
