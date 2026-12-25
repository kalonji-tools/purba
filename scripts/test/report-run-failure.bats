# .github/scripts/report-run-failure.sh when it cannot run, and the issue it opens for each run.
: "${BATS_TEST_DIRNAME:?set by bats}"

setup() {
  # shellcheck source=scripts/test/fixture.sh
  . "${BATS_TEST_DIRNAME}/fixture.sh"
  script="${BATS_TEST_DIRNAME}/../../.github/scripts/report-run-failure.sh"
  isolate
  fake_gh
  gh_answers issue-list "[]"
  export GH_REPO=owner/name
  export SINCE=https://example.invalid/since
}

runs=(
  "bump=The nightly bump failed"
  "release=The release run failed"
  "publish=The publish run failed"
  "daily=The daily check failed"
  "daily-lost=The daily check lost its jobs 3 nights in a row"
)

@test "each run opens its issue with its own title, and carries bug and wayfinder:task" {
  for pair in "${runs[@]}"; do
    each=${pair%%=*}
    rm -f "${BATS_TEST_TMPDIR}/calls.gh"

    run "${script}" "${each}" https://example.invalid/run 43

    [[ "${status}" -eq 0 ]]
    asked=$(calls gh)
    [[ "${asked}" == *"issue create"*"--title ${pair#*=}"* ]]
    [[ "${asked}" == *"issue create"*"--label bug"* ]]
    [[ "${asked}" == *"issue create"*"--label wayfinder:task"* ]]
    [[ "${asked}" == *".github/workflows/${each%-lost}.yml"* ]]
    [[ "${asked}" == *"https://example.invalid/run"* ]]
  done
}

@test "for each run, an open issue with the same title gets a comment, and no second issue opens" {
  for pair in "${runs[@]}"; do
    each=${pair%%=*}
    gh_answers issue-list "[{\"number\":6,\"title\":\"Another\"},
      {\"number\":7,\"title\":\"${pair#*=}\",\"author\":{\"login\":\"app/github-actions\"}}]"
    rm -f "${BATS_TEST_TMPDIR}/calls.gh"

    run "${script}" "${each}" https://example.invalid/run 43

    [[ "${status}" -eq 0 ]]
    asked=$(calls gh)
    again="It failed again"
    [[ "${each}" != daily-lost ]] || again="It lost its jobs again"
    said="issue comment 7 --repo owner/name --body ${again}: https://example.invalid/run"
    [[ "${asked}" == *"${said}"* ]]
    [[ "${asked}" != *"issue create"* ]]
  done
}

@test "for each run, an open issue with the same title that Actions did not open gets no comment" {
  for pair in "${runs[@]}"; do
    each=${pair%%=*}
    gh_answers issue-list "[{\"number\":7,\"title\":\"${pair#*=}\",
      \"author\":{\"login\":\"stranger\"}}]"
    rm -f "${BATS_TEST_TMPDIR}/calls.gh"

    run "${script}" "${each}" https://example.invalid/run 43

    [[ "${status}" -eq 0 ]]
    asked=$(calls gh)
    [[ "${asked}" == *"issue create"*"--title ${pair#*=}"* ]]
    [[ "${asked}" != *"issue comment"* ]]
  done
}

@test "an open issue with another title gets no comment, and the failure opens its own issue" {
  gh_answers issue-list '[{"number":7,"title":"The release run failed"}]'

  run "${script}" bump https://example.invalid/run 43

  [[ "${status}" -eq 0 ]]
  asked=$(calls gh)
  [[ "${asked}" == *"issue create"*"--title The nightly bump failed"* ]]
  [[ "${asked}" != *"issue comment"* ]]
}

@test "an answer that is not a list of issues exits 2, and says the failure was not recorded" {
  gh_answers issue-list "<html>502</html>"

  run "${script}" bump https://example.invalid/run 43

  [[ "${status}" -eq 2 ]]
  said="the open issues could not be read, so the failure of bump was not recorded."
  [[ "${output}" == *"${said}"* ]]
  asked=$(calls gh)
  [[ "${asked}" != *"issue c"* ]]
}

@test "for each run, the wrong arguments exit 2 before it calls the API" {
  for each in "${runs[@]%%=*}"; do
    run "${script}" "${each}" https://example.invalid/run

    [[ "${status}" -eq 2 ]]
    [[ "${output}" == *"usage: report-run-failure.sh <run> <run-url> <issue>"* ]]
  done
  asked=$(calls gh)
  [[ -z "${asked}" ]]
}

@test "for each run, an empty repository name exits 2 before it calls the API" {
  export GH_REPO=

  for each in "${runs[@]%%=*}"; do
    run "${script}" "${each}" https://example.invalid/run 43

    [[ "${status}" -eq 2 ]]
    [[ "${output}" == *"GH_REPO is set by the workflow env, and it is empty here."* ]]
  done
  asked=$(calls gh)
  [[ -z "${asked}" ]]
}

@test "a run it does not know exits 2 before it calls the API" {
  run "${script}" nightly https://example.invalid/run 43

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"<run> is bump, release, publish, daily or daily-lost, and it is nightly \
here."* ]]
  asked=$(calls gh)
  [[ -z "${asked}" ]]
}

@test "the issue of a red daily check links the commits since its last green run" {
  run "${script}" daily https://example.invalid/run 43

  [[ "${status}" -eq 0 ]]
  asked=$(calls gh)
  [[ "${asked}" == *"issue create"*"| the commits since the last green run | ${SINCE} |"* ]]
}

@test "bump, release and publish open their issue with no SINCE" {
  unset SINCE
  for each in bump release publish; do
    run "${script}" "${each}" https://example.invalid/run 43

    [[ "${status}" -eq 0 ]]
  done
}

@test "a red daily check with no SINCE exits 2 before it calls the API" {
  export SINCE=

  run "${script}" daily https://example.invalid/run 43

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"SINCE is set by the workflow env, and it is empty here."* ]]
  asked=$(calls gh)
  [[ -z "${asked}" ]]
}

@test "a failed read of the open issues exits 2, and says the failure was not recorded" {
  gh_refuses issue-list

  run "${script}" bump https://example.invalid/run 43

  [[ "${status}" -eq 2 ]]
  said="the open issues could not be read, so the failure of bump was not recorded."
  [[ "${output}" == *"${said}"* ]]
}

@test "a failed comment on the open issue exits 2, and says the failure was not recorded" {
  gh_answers issue-list '[{"number":7,"title":"The nightly bump failed",
    "author":{"login":"app/github-actions"}}]'
  gh_refuses issue-comment

  run "${script}" bump https://example.invalid/run 43

  [[ "${status}" -eq 2 ]]
  said="#7 could not be commented on, so the failure of bump was not recorded."
  [[ "${output}" == *"${said}"* ]]
}

@test "a failed issue create exits 2, and says the failure was not recorded" {
  gh_refuses issue-create

  run "${script}" bump https://example.invalid/run 43

  [[ "${status}" -eq 2 ]]
  said="the issue could not be opened, so the failure of bump was not recorded."
  [[ "${output}" == *"${said}"* ]]
}
