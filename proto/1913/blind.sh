#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1913. Each rater gets four copies of the
# tests, W to Z, one for each runner, and three refusals, L1 to L3, each in a drawn order.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"; : >"$here/KEY.txt"
switches='PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked'
command_of() {
    case $1 in
        as-picked) echo "export $switches; default=(purba \"\$file\")" ;;
        with-fixes) echo "export $switches PURBA_PROTO_FIXES=1; default=(purba \"\$file\")" ;;
        pytest) echo 'default=(pytest "$file")' ;;
        oxitest) echo 'default=(oxitest run --serial "$file")' ;;
        wrong-flag) echo "export $switches; default=(purba --random-seed abc)" ;;
        project-seed) echo "export $switches; default=(purba)" ;;
        wrong-variable) echo "export $switches PURBA_RANDOM_SEED=abc; echo '\$ PURBA_RANDOM_SEED=abc purba'; default=(purba)" ;;
    esac
}
# No two raters get one order, and neither form of purba comes before the other for all three.
while :; do
    orders=(); for _ in 1 2 3; do orders+=("$(shuf -e as-picked with-fixes pytest oxitest | tr '\n' ' ')"); done
    first=0; for order in "${orders[@]}"; do case $order in *as-picked*with-fixes*) first=$((first + 1)) ;; esac; done
    [ "$(printf '%s\n' "${orders[@]}" | sort -u | wc -l)" = 3 ] && [ $((first % 3)) != 0 ] && break
done
for rater in 1 2 3; do
    folder=$to/rater$rater; mkdir -p "$folder/_review"
    read -ra forms <<<"${orders[rater - 1]}"
    mapfile -t refusals < <(shuf -e wrong-flag project-seed wrong-variable)
    echo "rater$rater W X Y Z L1 L2 L3 = ${forms[*]} ${refusals[*]}" >>"$here/KEY.txt"
    letters=(W X Y Z L1 L2 L3); all=("${forms[@]}" "${refusals[@]}"); runner=$to/runners/$rater
    {
        echo '#!/usr/bin/env bash'
        echo 'letter=$1 file=${2:-}; cd "'"$folder"'/$letter" || exit 9'
        echo 'unset COLUMNS NO_COLOR FORCE_COLOR; export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PATH="'"$purba:$other"':$PATH"'
        echo 'case $letter in'
        for index in "${!letters[@]}"; do
            copy=$folder/${letters[index]}; form=${all[index]}
            cp -r "$here/seeds" "$copy"
            case $form in
                pytest) cp "$here/ported/pytest/"* "$copy/" ;;
                oxitest) cp "$here/ported/oxitest/"* "$copy/" ;;
                project-seed) printf '[tool.purba]\nrandom-seed = 81\n' >"$copy/pyproject.toml" ;;
            esac
            echo "${letters[index]}) $(command_of "$form") ;;"
        done
        echo 'esac'
        echo '[ "$file" = -- ] && { shift 2; default=("$@"); }'
        echo "exec $other/python -I $to/runners/screen.py 10 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\""
    } >"$runner"
    chmod +x "$runner"
    sed -n '/^```text$/,/^```$/p' "$here/RATER_PROMPT.md" | sed '1d;$d' | sed "s/<n>/$rater/g" >"$folder/PROMPT.md"
done
