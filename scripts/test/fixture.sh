# shellcheck shell=bash
# The repository a test builds, and the fake commands a script finds on PATH.
#
#   the decision:  docs/decisions/purba-writes-its-scripts-in-bash-until-purba-can-test-them.md
#   the task:      mise run test:shell
#
#   isolate                        nothing from the machine, and nothing from the
#                                  repository this suite is run in
#   make_repo                      a repository whose `main` holds one commit and
#                                  one file, `chorestart`
#   commit <subject> [<line>...]   a commit whose message ends with each line
#   fake <command>                 a fake first on PATH, its body on standard input
#   calls <command>                each call that fake received, its arguments
#                                  joined by spaces, and nothing if it received none
#   output_has_line <line>         succeeds when one line of the output of `run`
#                                  is the whole of <line>, and <line> is not
#                                  empty
#   git_fails_on <word>            a fake git that exits 128 on a call with the
#                                  argument <word>, and runs every other
#   fake_gh                        a fake `gh` that answers each read <call> with
#                                  the JSON of `gh_answers <call>`. <call> is
#                                  `issue-list`, or the last segment of an API path
#                                  that is not a number. A write is answered with a
#                                  URL, and is `post-<call>`, `issue-create` or
#                                  `issue-comment`. It also fakes `sleep`, so a
#                                  pause costs a test no time
#   gh_answers <call> <json>       what that fake answers <call> with
#   gh_refuses <call>              that fake fails <call> with exit 1, as gh does.
#                                  <call> may be `post-check-runs-<name>`, a post
#                                  of the check run <name> alone
#   gh_refuses_once <call>         that fake fails <call> once, as gh does when
#                                  GitHub answers with no body, then answers it
#   check_runs [<run>...]          `gh_answers check-runs`, one run for each
#                                  `<name>=<conclusion>[@<day>][~<source>]`. An
#                                  empty conclusion is a run still going. It also
#                                  answers `runs` with the workflow run behind
#                                  each check run that one made, and `jobs` with
#                                  the job behind it. <source> is:
#                                    own     the job of the gate's own workflow,
#                                            on this pull request (the default)
#                                    suite   a post into that same run, listed
#                                            as a job that ran on no runner
#                                    api     a post, which no workflow run made
#                                    push    the gate's workflow, on a push
#                                    branch  the gate's workflow, on a pull
#                                            request from another branch
#                                    file    another workflow file, on this pull
#                                            request
#                                    sign    a post by `purba-sign`
#                                  Each workflow run it makes holds the artifact
#                                  `gate-token-1`, a token that `gate` signed. Its
#                                  claims name that run, its job, `PR` and
#                                  `BASE_REF` (7 and `main` when unset). A fake
#                                  `curl` answers with the key set. A file that
#                                  calls it makes the keys in `setup_file`, with
#                                  `make_gate_keys` of `gate-keys.sh`
#   gate_token <run> <filter> [<key> [<alg> [<kid>]]]
#                                  signs that token of <run> again, with its claims
#                                  passed through the jq <filter>. <key> is `gate`,
#                                  `other`, which no key set holds, or `short`, of
#                                  1024 bits. An <alg> of `none` signs nothing.
#                                  <kid> is the key that the header names.
#                                  Without it, the header names <key>
#
# An answer of `gh_answers <call>-<id>` goes to a call whose path holds the
# number <id>. The answer of `gh_answers <call>` goes to every other call.
: "${BATS_TEST_TMPDIR:?set by bats}"
: "${BATS_FILE_TMPDIR:?set by bats}"
: "${BATS_TEST_DIRNAME:?set by bats}"
# shellcheck source=scripts/test/gate-keys.sh
. "${BATS_TEST_DIRNAME}/gate-keys.sh"

# ⚠️ git hands a hook, and a command under `rebase --exec`, the repository it
# runs in. A test that keeps those variables commits into that repository.
#
# A signing key, a hook or an ignore file on the machine changes what git does
# in a test as well, so git reads nothing from outside it and cannot climb out
# of it. A script's own scratch directory lands inside it too.
#
# `report` writes an annotation on a runner and plain text everywhere else, so a
# test that leaves the variable alone reads a different message in CI. A tool
# can print a different line when FORCE_COLOR is set, and no workflow sets it.
# prek leaves out each hook that SKIP or PREK_SKIP names.
isolate() {
  local names
  local -a handed
  names=$(git rev-parse --local-env-vars)
  mapfile -t handed <<<"${names}"
  unset "${handed[@]}"

  export HOME="${BATS_TEST_TMPDIR}/home" TMPDIR="${BATS_TEST_TMPDIR}/tmp"
  export XDG_CONFIG_HOME="${HOME}/.config"
  mkdir -p "${HOME}" "${TMPDIR}"
  export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
  export GIT_CEILING_DIRECTORIES="${BATS_TEST_TMPDIR}"
  export GIT_AUTHOR_NAME=writer GIT_AUTHOR_EMAIL=writer@example.invalid
  export GIT_COMMITTER_NAME=writer GIT_COMMITTER_EMAIL=writer@example.invalid
  unset GITHUB_ACTIONS PURBA_REPORT FORCE_COLOR SKIP PREK_SKIP
}

make_repo() {
  isolate
  git init --quiet --initial-branch=main "${BATS_TEST_TMPDIR}/repo"
  cd "${BATS_TEST_TMPDIR}/repo" || return 1
  commit "chore: start"
}

# Each commit appends its subject to a file named after it, so two commits never
# collide and none is empty.
commit() {
  local subject=$1 message=$1 file
  shift
  [[ $# -eq 0 ]] || message+=$'\n\n'$(printf '%s\n' "$@")
  file=${subject//[^a-z]/}
  printf '%s\n' "${subject}" >>"${file}"
  git add -- "${file}"
  git commit --quiet --message "${message}"
}

fake() {
  mkdir -p "${BATS_TEST_TMPDIR}/bin"
  {
    printf '#!/usr/bin/env bash\n'
    # The fake expands these when a script runs it, and this function must not.
    # shellcheck disable=SC2016
    printf 'printf "%%s\\n" "$*" >>"${BATS_TEST_TMPDIR}/calls.%s"\n' "$1"
    cat
  } >"${BATS_TEST_TMPDIR}/bin/$1"
  chmod +x "${BATS_TEST_TMPDIR}/bin/$1"
  PATH="${BATS_TEST_TMPDIR}/bin:${PATH}"
}

calls() {
  [[ ! -e "${BATS_TEST_TMPDIR}/calls.$1" ]] || cat "${BATS_TEST_TMPDIR}/calls.$1"
}

output_has_line() {
  # shellcheck disable=SC2154 # bats sets output in run
  [[ -n "$1" && $'\n'"${output}"$'\n' == *$'\n'"$1"$'\n'* ]]
}

git_fails_on() {
  local git
  git=$(command -v git)
  fake git <<FAKE
for argument in "\$@"; do
  [[ "\${argument}" != "$1" ]] || { echo "fatal: git cannot $1" >&2; exit 128; }
done
exec "${git}" "\$@"
FAKE
}

fake_gh() {
  fake gh <<'FAKE'
call="$1-$2"
if [[ "$1" == api ]]; then
  write="" path="" named="" id=""
  for argument in "$@"; do
    case "${argument}" in
      -f | --method) write=post- ;;
      repos/*) path=${argument%%\?*} ;;
      name=*) named=${argument#name=} ;;
      *) ;;
    esac
  done
  [[ ! "${path}" =~ /([0-9]+)(/[^/]*[^/0-9][^/]*)?$ ]] || id=${BASH_REMATCH[1]}
  [[ "${path##*/}" == *[!0-9]* ]] || path=${path%/*}
  call=${write}${path##*/}
  [[ "${path}" != */commits/*/pulls ]] || call=${write}commit-pulls
fi
answers="${BATS_TEST_TMPDIR}/gh"
if [[ -e "${answers}/${call}.refused" || -e "${answers}/${call}-${named:-}.refused" ]]; then
  echo "HTTP 502: ${call}" >&2
  exit 1
fi
for once in "${answers}/${call}.refused-once" "${answers}/${call}-${named:-}.refused-once"; do
  if [[ -e "${once}" ]]; then
    rm "${once}"
    echo "unexpected end of JSON input" >&2
    exit 1
  fi
done
case "${call}" in
  post-* | issue-create | issue-comment) echo "https://example.invalid/${call}" ;;
  *)
    answer="${answers}/${call}.json"
    keyed="${answers}/${call}-${id:-}.json"
    [[ -z "${id:-}" || ! -e "${keyed}" ]] || answer=${keyed}
    if [[ ! -e "${answer}" ]]; then
      echo "the fake does not answer ${call}: $*" >&2
      exit 9
    fi
    cat "${answer}"
    ;;
esac
FAKE
  fake sleep <<<''
}

gh_answers() {
  mkdir -p "${BATS_TEST_TMPDIR}/gh"
  printf '%s\n' "$2" >"${BATS_TEST_TMPDIR}/gh/$1.json"
}

gh_refuses() {
  mkdir -p "${BATS_TEST_TMPDIR}/gh"
  touch "${BATS_TEST_TMPDIR}/gh/$1.refused"
}

gh_refuses_once() {
  mkdir -p "${BATS_TEST_TMPDIR}/gh"
  touch "${BATS_TEST_TMPDIR}/gh/$1.refused-once"
}

check_runs() {
  local run name conclusion day source file event branch app runner suite=0 one made \
    job all="" workflows="" jobs=""
  for run in "$@"; do
    name=${run%%=*}
    conclusion=${run#*=}
    source=own
    if [[ "${conclusion}" == *~* ]]; then
      source=${conclusion#*~}
      conclusion=${conclusion%~*}
    fi
    day=2026-01-01
    if [[ "${conclusion}" == *@* ]]; then
      day=${conclusion#*@}
      conclusion=${conclusion%@*}
    fi
    suite=$((suite + 1))
    file=${name%%-*}
    file=${file,,}.yml
    app=github-actions
    made=""
    runner=1
    case "${source}" in
      own) made="${file} pull_request ${HEAD_REF:-}" ;;
      suite)
        made="${file} pull_request ${HEAD_REF:-}"
        runner=null
        ;;
      push) made="${file} push other" ;;
      branch) made="${file} pull_request other" ;;
      file) made="forge.yml pull_request ${HEAD_REF:-}" ;;
      api) ;;
      sign) app=purba-sign ;;
      *) return 1 ;;
    esac
    if [[ -n "${made}" ]]; then
      read -r file event branch <<<"${made}"
      printf -v one '{"id":%d,"check_suite_id":%d,"path":".github/workflows/%s",' \
        "$((100 + suite))" "${suite}" "${file}"
      printf -v one '%s"event":"%s","head_branch":"%s"}' "${one}" "${event}" "${branch}"
      workflows+="${workflows:+,}${one}"
    fi
    if [[ -n "${conclusion}" ]]; then
      printf -v one '"name":"%s","conclusion":"%s","completed_at":"%sT00:00:00Z"' \
        "${name}" "${conclusion}" "${day}"
    else
      printf -v one '"name":"%s","conclusion":null,"completed_at":null' "${name}"
    fi
    # A job's id is the id of its check run. Every run's read of its jobs gets
    # them all here, so a job names its run.
    if [[ -n "${made}" ]]; then
      printf -v job '{"id":%d,"run_id":%d,"run_attempt":1,%s,"runner_id":%s}' \
        "$((1000 + suite))" "$((100 + suite))" "${one}" "${runner}"
      jobs+="${jobs:+,}${job}"
      gate_token_for "$((100 + suite))" "$((1000 + suite))"
    fi
    printf -v one '{"id":%d,%s,"app":{"slug":"%s"},"check_suite":{"id":%d}}' \
      "$((1000 + suite))" "${one}" "${app}" "${suite}"
    all+="${all:+,}${one}"
  done
  gh_answers check-runs "{\"check_runs\":[${all}]}"
  gh_answers runs "{\"workflow_runs\":[${workflows}]}"
  gh_answers jobs "{\"jobs\":[${jobs}]}"
}

gate_keys() {
  local dir="${BATS_FILE_TMPDIR}/gate-keys"
  if [[ ! -e "${dir}/jwks.json" ]]; then
    echo "The key set is made once for each file, because the tests of one file run at once." \
      "Call \`make_gate_keys\` in \`setup_file\`." >&2
    return 1
  fi
  fake curl <<FAKE
cat "${dir}/jwks.json"
FAKE
  # An artifact reaches the script as a zip. Here it is the token itself.
  fake unzip <<'FAKE'
cat "$2"
FAKE
}

# gate_token_for <run> <job>
#
# Signs the token of the job <job> of the workflow run <run> by `gate`. It also
# makes the fake `gh` answer with the artifact `gate-token-1` of that run, whose
# id is <run> + 5000.
# `gate_token` changes the claims.
gate_token_for() {
  local claims
  gate_keys
  claims=$(jq -nc --arg repo "${GH_REPO:-}" --arg ref "refs/pull/${PR:-7}/merge" \
    --arg base "${BASE_REF:-main}" --arg run "$1" --arg job "$2" '{
      iss: "https://token.actions.githubusercontent.com", aud: "purba-gate",
      repository: $repo, event_name: "pull_request", ref: $ref, base_ref: $base,
      run_id: $run, run_attempt: "1", check_run_id: $job}')
  printf '%s\n' "${claims}" >"${BATS_TEST_TMPDIR}/claims-$1"
  gh_answers "artifacts-$1" \
    "{\"artifacts\":[{\"id\":$((5000 + $1)),\"name\":\"gate-token-1\",\"expired\":false}]}"
  gate_sign "$1" gate RS256
}

gate_token() {
  local claims
  claims=$(jq -c "$2" "${BATS_TEST_TMPDIR}/claims-$1")
  printf '%s\n' "${claims}" >"${BATS_TEST_TMPDIR}/claims-$1"
  gate_sign "$1" "${3:-gate}" "${4:-RS256}" "${5:-${3:-gate}}"
}

gate_sign() {
  local header payload signature="" key="${BATS_FILE_TMPDIR}/gate-keys/$2.pem"
  local dir="${BATS_TEST_TMPDIR}/jwt-$1"
  mkdir -p "${dir}"
  printf '{"alg":"%s","kid":"%s","typ":"JWT"}' "$3" "${4:-$2}" >"${dir}/header"
  tr -d '\n' <"${BATS_TEST_TMPDIR}/claims-$1" >"${dir}/payload"
  header=$(gate_b64url "${dir}/header")
  payload=$(gate_b64url "${dir}/payload")
  if [[ "$3" != none ]]; then
    printf '%s.%s' "${header}" "${payload}" >"${dir}/signed"
    openssl dgst -sha256 -sign "${key}" -out "${dir}/signature" "${dir}/signed"
    signature=$(gate_b64url "${dir}/signature")
  fi
  gh_answers "zip-$((5000 + $1))" "${header}.${payload}.${signature}"
}
