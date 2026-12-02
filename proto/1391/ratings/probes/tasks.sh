#!/usr/bin/env bash
# Run the two mistakes of criteria 8 and 9 on each version, as a rater makes
# them, and print what each runner says.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="${E}/.venv/bin"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
W="${E}/probe-tasks"

edit() { # $1 file, $2 old, $3 new, $4 line put at the top
  "${V}/python" - "$@" <<'EOF'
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
    pytest) (cd "$2" && "${V}/pytest" -q -rs -p no:cacheprovider >"$2.out" 2>&1) ;;
    oxitest) (cd "$2" && "${V}/oxitest" --color=never >"$2.out" 2>&1) ;;
    purba) (cd "$2" && "${V}/purba" tests >"$2.out" 2>&1) ;;
    *) return 2 ;;
  esac
  code=$?
  grep -v ' passed$' "$2.out" | tail -25
  echo "exit ${code}"
}

declare -A SKIP=(
  [pytest]='@pytest.mark.skipif(os.name == "nt", reason="Windows can'"'"'t delete file in use")'
  [oxitest]='@oxi.mark.skip(when=os.name == "nt", reason="Windows can'"'"'t delete file in use")'
  [purba]='@purba.skip_if(os.name == "nt", "Windows can'"'"'t delete file in use")'
)
declare -A NONE=(
  [pytest]='@pytest.mark.skipif(os.name == "nt", reason=REASONS.get("windows"))'
  [oxitest]='@oxi.mark.skip(when=os.name == "nt", reason=REASONS.get("windows"))'
  [purba]='@purba.skip_if(os.name == "nt", REASONS.get("windows"))'
)
declare -A VERSION=(
  [pytest]='reason="Template Strings not supported"'
  [oxitest]='reason="Template Strings not supported"'
  [purba]='"Template Strings not supported"'
)
declare -A EMPTY=(
  [pytest]='reason=os.environ.get("SKIP_REASON", "")'
  [oxitest]='reason=os.environ.get("SKIP_REASON", "")'
  [purba]='os.environ.get("SKIP_REASON", "")'
)

for v in pytest oxitest purba; do
  for task in none empty; do
    D="${W}/${v}-${task}"
    rm -rf "${D}"
    mkdir -p "${D}"
    (cd "${K}/${v}" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "${D}" && tar -xf -)
    case ${task} in
      none) edit "${D}/tests/test_filesink_watch.py" "${SKIP[${v}]}" "${NONE[${v}]}" 'REASONS = {"win": "Windows can'"'"'t delete file in use"}'$'\n' ;;
      empty) edit "${D}/tests/test_template_strings.py" "${VERSION[${v}]}" "${EMPTY[${v}]}" $'import os\n' ;;
      *) exit 2 ;;
    esac
    echo "=== ${v}, ${task}"
    env -u SKIP_REASON bash -c "$(declare -f run); V='${V}'; run '${v}' '${D}'"
  done
done
