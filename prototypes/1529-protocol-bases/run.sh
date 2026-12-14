#!/usr/bin/env bash
# PROTOTYPE, throwaway: run pyright and ty on both variants, then the run-time script, into OUTPUT.txt.
set -u
P=$(cd "$(dirname "$0")" && pwd)
TY=$(cd "$P" && mise which ty)
OUT=$P/OUTPUT.txt
: >"$OUT"

tags() { # file: print "line tag" for each tagged line
  grep -n -o '\[[A-Z][0-9]*\]' "$1" | tr -d '[]'
}

for v in nominal protocol; do
  cd "$P/$v" || exit 1
  {
    echo "=== $v: pyright $(npx -y pyright@1.1.414 --version 2>/dev/null | tail -1)"
    npx -y pyright@1.1.414 -p pyrightconfig.json probe.py 2>&1 | grep -E 'probe.py:[0-9]+' | sed -E 's#^.*probe.py:([0-9]+):[0-9]+ - #L\1 #'
    echo "=== $v: $("$TY" --version)"
    # The variant's own purba/ must win over the repository's purba.pyi.
    "$TY" check --extra-search-path . --output-format concise probe.py 2>&1 | grep -E 'probe.py:[0-9]+' | sed -E 's#^.*probe.py:([0-9]+):[0-9]+: #L\1 #'
    echo "=== $v: tags"
    tags probe.py | sed -E 's#^([0-9]+):#L\1 #'
  } >>"$OUT"
done

cd "$P" || exit 1
for py in 3.12.15 3.14.4; do
  echo "=== run time on $py" >>"$OUT"
  uv run --no-project --python "$py" python -I runtime.py >>"$OUT" 2>&1
done
echo "wrote $OUT"
