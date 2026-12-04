#!/usr/bin/env bash
# Probe the raters' load-bearing claims in fresh copies of rater 1's ports (KEY.txt: K = nest,
# Q = tune, M = oxitest). Each probe appends to the port's tests/test_unix.py and runs it.
# $1 = the eval folder, after build_blind.sh. Output: redteam.txt beside this script.
set -uo pipefail
E="$1"
here="$(cd "$(dirname "$0")" && pwd)"
py="${E}/.venv/bin/python"
work="$(mktemp -d)"
out="${here}/redteam.txt"
: >"${out}"

# probe <name> <port letter> <claim> <python to append>: run the port with the snippet appended
probe() {
  local name="$1" port="$2" claim="$3" code="$4" dir="${work}/$1"
  cp -r "${E}/blind/rater1/PORT_$2" "${dir}"
  rm -rf "${dir}/_review"
  printf '\n\n%s\n' "${code}" >>"${dir}/tests/test_unix.py"
  # shellcheck disable=SC2016 # the backticks are Markdown
  {
    printf '## %s (PORT_%s)\nclaim: %s\n```python\n%s\n```\n' "${name}" "${port}" "${claim}" "${code}"
    if [[ "${port}" == M ]]; then
      (cd "${dir}" && "${E}/.venv/bin/oxitest" --color=never tests/test_unix.py 2>&1 | tail -n 4)
    else
      (cd "${dir}" && "${py}" run.py tests/test_unix.py 2>&1 | grep -vE '^ +✓ ' | tail -n 12)
    fi
    printf 'exit %s\n\n' "${PIPESTATUS[0]}"
  } | sed "s#${work}/##g" >>"${out}"
}

dirs='def dirs(uid: int = use(uid)) -> Unix:
    return Unix(appname="foo", use_site_for_root=True)


def test_data_dir(expected: str, dirs: Unix = use(dirs)) -> None:
    os.environ["XDG_DATA_HOME"] = "/xdg/home"
    os.environ["XDG_DATA_DIRS"] = "/xdg/site"
    assert dirs.user_data_dir == expected'

probe c8-nest K "criterion 8: nesting sets uid through dirs; both cases pass" "${dirs}

root = case(test_data_dir, expected=\"/xdg/site/foo\", dirs=use(dirs, uid=use(uid, value=0)))
user = case(test_data_dir, expected=\"/xdg/home/foo\", dirs=use(dirs, uid=use(uid, value=1000)))"
probe c8-tune Q "criterion 8: tune sets uid through dirs; both cases pass" "${dirs}

root = case(test_data_dir, expected=\"/xdg/site/foo\", tune=[use(uid, value=0)])
user = case(test_data_dir, expected=\"/xdg/home/foo\", tune=[use(uid, value=1000)])"
probe c8-nest-under-tune Q "the tune variant refuses the nested form" "${dirs}

root = case(test_data_dir, expected=\"/xdg/site/foo\", dirs=use(dirs, uid=use(uid, value=0)))"
probe fail-inputs-nest K "a failure's inputs line hides the uid: uid=use(uid, value=…)" "${dirs}

user = case(test_data_dir, expected=\"/xdg/HOME/foo\", dirs=use(dirs, uid=use(uid, value=1000)))"
probe fail-inputs-tune Q "a failure's inputs line leaves the tune out" "${dirs}

user = case(test_data_dir, expected=\"/xdg/HOME/foo\", tune=[use(uid, value=1000)])"
probe twice-one-line-tune Q "two values on one line name the same line twice" "${dirs}

both = case(test_data_dir, expected=\"/xdg/site/foo\", tune=[use(uid, value=0), use(uid, value=1000)])"
probe case-of-fixture-tune Q "the hint for a case of a fixture shows x=use(…), never tune" \
  'uid_zero = case(uid, value=0)'
probe input-named-tune Q "a test input named tune breaks the import of the file" 'def test_t(tune: int) -> None:
    assert tune == 3


t3 = case(test_t, tune=3)'
probe positional-tune Q "a positional value becomes the tune, with no refusal" "${dirs}

root = case(test_data_dir, [use(uid, value=0)], expected=\"/xdg/site/foo\")"
probe positional-nest K "the nest variant refuses a positional value" "${dirs}

root = case(test_data_dir, [use(uid, value=0)], expected=\"/xdg/site/foo\")"
probe wrong-type-nest K "a fixture input of the wrong type is not refused" "${dirs}

root = case(test_data_dir, expected=\"/xdg/site/foo\", dirs=use(dirs, uid=use(uid, value=\"0\")))"
probe case-of-fixture-oxitest M "oxitest runs a parametrize on a fixture with no word, exit 0" '@dataclass(frozen=True)
class UidCase:
    value: int


@oxi.parametrize(zero=UidCase(value=0), one=UidCase(value=1000))
@oxi.fixture(lifetime="function")
def uid_bad(value: int) -> int:
    return value'

rm -rf "${work}"
grep -E '^## |^exit ' "${out}" | paste - -
