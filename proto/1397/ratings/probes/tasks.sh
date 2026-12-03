#!/usr/bin/env bash
# Run the two mistakes of criteria 8 and 9 on each version, as a rater makes
# them, and print what each runner says: a known failure beside a skip whose
# condition holds (8), and beside one whose condition does not hold (9).
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="${E}/.venv/bin"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
W="${E}/probe-tasks"

edit() { # $1 file, $2 the line to put a mark above
  "${V}/python" - "$@" <<'EOF'
import sys
path, old, mark = sys.argv[1:4]
text = open(path).read()
assert old in text, (path, old)
open(path, "w").write(text.replace(old, mark + "\n" + old, 1))
EOF
}

run() { # $1 version, $2 folder
  local code
  case "$1" in
    pytest) (cd "$2" && "${V}/pytest" -q -rsxX -p no:cacheprovider >"$2.out" 2>&1) ;;
    oxitest) (cd "$2" && "${V}/oxitest" --color=never >"$2.out" 2>&1) ;;
    purba) (cd "$2" && "${V}/purba" tests >"$2.out" 2>&1) ;;
    *) return 2 ;;
  esac
  code=$?
  grep -v ' passed$' "$2.out" | tail -25
  echo "exit ${code}"
}

declare -A MARK=(
  [pytest]='@pytest.mark.xfail(reason="loguru #1300")'
  [oxitest]='@oxi.mark.xfail(reason="loguru #1300")'
  [purba]='# purba: known_failure[loguru #1300]'
)
declare -A HOLDS=(
  [pytest]='@pytest.mark.skipif(sys.version_info'
  [oxitest]='@oxi.mark.skip(when=sys.version_info'
  [purba]='@purba.skip_if(sys.version_info'
)
declare -A FAILS=(
  [pytest]='@pytest.mark.skipif(os.name'
  [oxitest]='@oxi.mark.skip(when=os.name'
  [purba]='@purba.skip_if(os.name'
)

for v in pytest oxitest purba; do
  for task in holds fails; do
    D="${W}/${v}-${task}"
    rm -rf "${D}"
    mkdir -p "${D}"
    (cd "${K}/${v}" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "${D}" && tar -xf -)
    case ${task} in
      holds) edit "${D}/tests/test_template_strings.py" "${HOLDS[${v}]}" "${MARK[${v}]}" ;;
      fails) edit "${D}/tests/test_filesink_watch.py" "${FAILS[${v}]}" "${MARK[${v}]}" ;;
      *) exit 2 ;;
    esac
    echo "=== ${v}, ${task}"
    run "${v}" "${D}"
  done
done
