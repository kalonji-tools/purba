#!/usr/bin/env bash
# shortcut: throwaway blind folders of #1911. Each rater gets four copies of the
# tests, W to Z, one for each runner, three refusals, L1 to L3, and four names, each in a drawn order.
# Usage: blind.sh <folder to build> <venv of purba> <venv of pytest, oxitest and pyte>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); to=$1 purba=$2/bin other=$3/bin
[ ! -e "$to" ] || { echo "$to exists"; exit 1; }
mkdir -p "$to/runners"; cp "$here/screen.py" "$to/runners/screen.py"; : >"$here/KEY.txt"
switches='PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked'
command_of() {
    case $1 in
        flag-only) echo "export $switches; default=(purba \"\$file\")" ;;
        flag-and-words) echo "export $switches PURBA_PROTO_WORDS=1; default=(purba \"\$file\")" ;;
        pytest) echo 'default=(pytest "$file")' ;;
        oxitest) echo 'default=(oxitest run --serial "$file")' ;;
        wrong-seed) echo "export $switches; default=(purba --seed abc)" ;;
        project-seed) echo "export $switches; default=(purba)" ;;
        pytest-wrong-seed) echo 'default=(pytest --randomly-seed=abc)' ;;
    esac
}
for rater in 1 2 3; do
    folder=$to/rater$rater; mkdir -p "$folder/_review"
    mapfile -t forms < <(shuf -e flag-only flag-and-words pytest oxitest)
    mapfile -t names < <(shuf -e seed random-seed randomly-seed hypothesis-seed)
    mapfile -t refusals < <(shuf -e wrong-seed project-seed pytest-wrong-seed)
    echo "rater$rater W X Y Z N1 N2 N3 N4 L1 L2 L3 = ${forms[*]} ${names[*]} ${refusals[*]}" >>"$here/KEY.txt"
    {
        echo "# One setting of a Python test runner, under four names"
        for index in 0 1 2 3; do printf '\n## N%s\n\n' $((index + 1)); cat "$here/names/${names[index]}.md"; done
    } >"$folder/NAMES.md"
    cp "$here/names/MEANING.md" "$folder/MEANING.md"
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
                pytest*) cp "$here/ported/pytest/"* "$copy/" ;;
                oxitest) cp "$here/ported/oxitest/"* "$copy/" ;;
                project-seed) cp "$here/refused/"* "$copy/" ;;
            esac
            echo "${letters[index]}) $(command_of "$form") ;;"
        done
        echo 'esac'
        echo '[ "$file" = -- ] && { shift 2; default=("$@"); }'
        echo "exec $other/python -I $to/runners/screen.py 10 \"\$(command -v \"\${default[0]}\")\" \"\${default[@]:1}\""
    } >"$runner"
    chmod +x "$runner"
done
