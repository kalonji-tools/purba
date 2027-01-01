#!/usr/bin/env bash
# PROTOTYPE (#1972): run.sh SCENARIOS VENV OUT [name...]: runs each project of a scenarios file, 8 at a time.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
scenarios=$1 venv=$2 out=$3
shift 3
rm -rf "$out" && mkdir -p "$out"
"$venv/bin/python" "$here/$scenarios.py" "$out/projects" || exit 1
one() {
    name=$1 out=$2 venv=$3
    cd "$out/projects/$name" || exit 1
    export PROJECT="$out/$name"
    timeout 100 "$venv/bin/purba" --random-seed 81 >"$out/$name.txt" 2>&1
    code=$?
    {
        echo "## $name"
        sed -E "s|$out/projects/$name/||g; s|$out||g; s/pid [0-9]+/pid N/g; s/subprocess [0-9]+ is/subprocess N is/g; s|/home/[^/]+/.local/share/uv/python/||g; s/[0-9]+ms|[0-9]+\.[0-9]+ ?s\b/T/g" "$out/$name.txt"
        echo "exit $code"
        [ -f "$PROJECT.log" ] && awk '{n[$1]++} END {for (w in n) printf "the server: %s %d\n", w, n[w]}' "$PROJECT.log" | sort
        echo
    } >"$out/$name.out"
}
export -f one
names=("$@")
[ ${#names[@]} -gt 0 ] || mapfile -t names < <(ls "$out/projects")
printf '%s\n' "${names[@]}" | xargs -P 8 -I{} bash -c 'one "$@"' _ {} "$out" "$venv"
for name in "${names[@]}"; do cat "$out/$name.out"; done
