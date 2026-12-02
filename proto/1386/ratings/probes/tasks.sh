#!/usr/bin/env bash
# Run the three mistakes of criteria 8, 9 and 10 on each version, as a rater
# makes them, and print what each runner says.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
W="$E/probe-tasks"

edit() { # $1 file, $2 old, $3 new, $4 line put at the top
  "$V/python" - "$@" <<'EOF'
import sys
path, old, new, top = sys.argv[1:5]
text = open(path).read()
assert old in text, (path, old)
open(path, "w").write(top + text.replace(old, new, 1))
EOF
}

run() { # $1 version, $2 folder
  local code
  case "$1" in
    pytest) (cd "$2" && "$V/pytest" -q -rs -p no:cacheprovider >"$2.out" 2>&1) ;;
    oxitest) (cd "$2" && "$V/oxitest" --color=never >"$2.out" 2>&1) ;;
    purba) (cd "$2" && "$V/purba" tests >"$2.out" 2>&1) ;;
  esac
  code=$?
  grep -v ' passed$' "$2.out" | tail -25
  echo "exit $code"
}

declare -A SKIP=(
  [pytest]='@pytest.mark.skipif(os.name == "nt", reason="Windows can'"'"'t delete file in use")'
  [oxitest]='@oxi.mark.skip(when=os.name == "nt", reason="Windows can'"'"'t delete file in use")'
  [purba]='@purba.skip_if(os.name == "nt", "Windows can'"'"'t delete file in use")'
)
declare -A NAMED=(
  [pytest]='@pytest.mark.skipif(os.name == "nt", reason=REASON)'
  [oxitest]='@oxi.mark.skip(when=os.name == "nt", reason=REASON)'
  [purba]='@purba.skip_if(os.name == "nt", REASON)'
)
declare -A SECOND=(
  [pytest]='@pytest.mark.skipif(sys.version_info < (3, 8), reason="needs Python 3.8")'
  [oxitest]='@oxi.mark.skip(when=sys.version_info < (3, 8), reason="needs Python 3.8")'
  [purba]='@purba.skip_if(sys.version_info < (3, 8), "needs Python 3.8")'
)
declare -A VERSION=(
  [pytest]='skipif(sys.version_info < (3, 14), reason="Template Strings not supported")'
  [oxitest]='skip(when=sys.version_info < (3, 14), reason="Template Strings not supported")'
  [purba]='skip_if(sys.version_info < (3, 14), "Template Strings not supported")'
)
declare -A CI=(
  [pytest]='skipif(os.environ.get("CI"), reason="not on CI")'
  [oxitest]='skip(when=os.environ.get("CI"), reason="not on CI")'
  [purba]='skip_if(os.environ.get("CI"), "not on CI")'
)

for v in pytest oxitest purba; do
  for task in name twice ci; do
    D="$W/$v-$task"
    rm -rf "$D"
    mkdir -p "$D"
    (cd "$K/$v" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$D" && tar -xf -)
    case $task in
      name) edit "$D/tests/test_filesink_watch.py" "${SKIP[$v]}" "${NAMED[$v]}" 'REASON = "Windows can'"'"'t delete file in use"'$'\n' ;;
      twice) edit "$D/tests/test_filesink_watch.py" "${SKIP[$v]}" "${SKIP[$v]}"$'\n'"${SECOND[$v]}" $'import sys\n' ;;
      ci) edit "$D/tests/test_template_strings.py" "${VERSION[$v]}" "${CI[$v]}" $'import os\n' ;;
    esac
    echo "=== $v, $task"
    run "$v" "$D"
    if [ "$task" = ci ]; then
      echo "=== $v, $task, CI=true"
      CI=true run "$v" "$D"
    fi
  done
done
