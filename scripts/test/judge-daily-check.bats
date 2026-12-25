# .github/scripts/judge-daily-check.sh against the jobs and the runs that GitHub answers.
: "${BATS_TEST_DIRNAME:?set by bats}"

setup() {
  # shellcheck source=scripts/test/fixture.sh
  . "${BATS_TEST_DIRNAME}/fixture.sh"
  script="${BATS_TEST_DIRNAME}/../../.github/scripts/judge-daily-check.sh"
  isolate
  fake_gh
  export GH_REPO=owner/name
}

# Answers the jobs of run <id>, each as <attempt>:<kind>. A kind is passed,
# failed, broke (failed before a step), timed-out, lost (cancelled before a step),
# cut (cancelled after a step) or running.
jobs_of() {
  local id=$1 list="" each attempt kind
  shift
  for each in "$@"; do
    attempt=${each%%:*} kind=${each#*:}
    case "${kind}" in
      passed) each='"status":"completed","conclusion":"success","steps":[{"number":1}]' ;;
      failed) each='"status":"completed","conclusion":"failure","steps":[{"number":1}]' ;;
      broke) each='"status":"completed","conclusion":"failure","steps":[]' ;;
      timed-out) each='"status":"completed","conclusion":"timed_out","steps":[{"number":1}]' ;;
      lost) each='"status":"completed","conclusion":"cancelled","steps":[]' ;;
      cut) each='"status":"completed","conclusion":"cancelled","steps":[{"number":1}]' ;;
      running) each='"status":"in_progress","conclusion":null,"steps":[{"number":1}]' ;;
      *) return 1 ;;
    esac
    list+="${list:+,}{\"run_attempt\":${attempt},${each}}"
  done
  gh_answers "jobs-${id}" "{\"jobs\":[${list}]}"
}

# Answers the runs of daily.yml, newest first, each as <id>:<event>:<conclusion>:<sha>.
runs_are() {
  local list="" each id event conclusion sha
  for each in "$@"; do
    IFS=: read -r id event conclusion sha <<<"${each}"
    [[ -z "${conclusion}" ]] || conclusion="\"${conclusion}\""
    list+="${list:+,}{\"id\":${id},\"event\":\"${event}\",\"conclusion\":${conclusion:-null}"
    list+=",\"head_sha\":\"${sha}\"}"
  done
  gh_answers runs "{\"workflow_runs\":[${list}]}"
}

@test "an attempt whose jobs all passed is neither red nor a lost night" {
  jobs_of 7 1:passed 1:passed 1:passed 1:passed 1:passed 1:running
  runs_are 7:schedule::ccc 6:schedule:success:bbb

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=false
  output_has_line nights=false
}

@test "a failed job makes the attempt red, and since names the commits from the last green run" {
  jobs_of 7 1:passed 1:failed 1:running
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 5:workflow_dispatch:success:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
  output_has_line since=https://github.com/owner/name/compare/aaa...ccc
}

@test "a job cancelled after it ran a step is red" {
  jobs_of 7 1:passed 1:cut 1:running
  runs_are 7:schedule::ccc

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
}

@test "a job cancelled before it ran a step is lost, not red, and two nights are not three" {
  jobs_of 7 1:passed 1:lost 1:running
  jobs_of 6 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=false
  output_has_line nights=false
}

@test "with no green run, since names the commits up to this run" {
  jobs_of 7 1:failed 1:running
  runs_are 7:schedule::ccc 6:schedule:failure:bbb

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line since=https://github.com/owner/name/commits/ccc
}

@test "a job that timed out is red" {
  jobs_of 7 1:passed 1:timed-out 1:running
  runs_are 7:schedule::ccc

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
}

@test "a job that failed before it ran a step is red, not lost" {
  jobs_of 7 1:broke 1:running
  jobs_of 6 1:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
  output_has_line nights=false
}

@test "a run that main does not list, as on a pull request, names the commits up to its head" {
  jobs_of 7 1:failed 1:running
  runs_are

  run "${script}" 7 1 pull_request ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
  output_has_line nights=false
  output_has_line since=https://github.com/owner/name/commits/ccc
}

@test "a rerun of an older night takes the last green run before it, not a newer one" {
  jobs_of 7 1:passed 1:failed 2:passed 2:failed 2:running
  runs_are 9:schedule:success:eee 8:schedule:success:ddd 7:schedule::ccc \
    6:schedule:success:bbb

  run "${script}" 7 2 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
  output_has_line since=https://github.com/owner/name/compare/bbb...ccc
}

@test "the jobs are read with every attempt, and the runs are those of daily.yml on main" {
  jobs_of 7 1:lost 1:running
  jobs_of 6 1:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  asked=$(calls gh)
  for id in 7 6 4; do
    [[ "${asked}" == *"api repos/owner/name/actions/runs/${id}/jobs?filter=all&per_page=100"* ]]
  done
  [[ "${asked}" == *"api repos/owner/name/actions/workflows/daily.yml/runs?branch=main&"* ]]
}

@test "the third scheduled night in a row that lost a job is a lost night" {
  jobs_of 7 1:passed 1:lost 1:running
  # A person reran the lost job of this night, and the rerun passed.
  jobs_of 6 1:lost 1:passed 2:passed 2:passed
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:success:bbb 5:workflow_dispatch:success:bbb \
    4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=false
  output_has_line nights=true
}

@test "a lost night after a night that lost no job is not the third" {
  jobs_of 7 1:lost 1:running
  jobs_of 6 1:passed 1:passed
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:success:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line nights=false
}

@test "only the last 3 nights count, so 3 lost nights out of 4 are not in a row" {
  jobs_of 7 1:lost 1:running
  jobs_of 6 1:passed
  jobs_of 4 1:lost
  jobs_of 3 1:lost
  runs_are 7:schedule::ccc 6:schedule:success:bbb 4:schedule:failure:aaa \
    3:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line nights=false
}

@test "two lost nights before a night that lost no job make no lost night" {
  jobs_of 7 1:failed 1:running
  jobs_of 6 1:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
  output_has_line nights=false
}

@test "an earlier night counts by its first attempt, not by a rerun that lost a job" {
  jobs_of 7 1:lost 1:running
  jobs_of 6 1:passed 1:failed 2:passed 2:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line nights=false
}

@test "an earlier night that is red and lost counts as a lost night" {
  jobs_of 7 1:lost 1:running
  jobs_of 6 1:failed 1:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line nights=true
}

@test "an attempt that lost a job is no night when a person started the run" {
  jobs_of 7 1:lost 1:running
  jobs_of 6 1:lost
  jobs_of 4 1:lost
  runs_are 7:workflow_dispatch::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 workflow_dispatch ccc

  [[ "${status}" -eq 0 ]]
  output_has_line nights=false
}

@test "a rerun that lost a job again is no night" {
  jobs_of 7 1:lost 1:passed 2:passed 2:lost 2:running
  jobs_of 6 1:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 2 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=false
  output_has_line nights=false
}

@test "a night that is red and lost is red, and counts as a lost night" {
  jobs_of 7 1:failed 1:lost 1:running
  jobs_of 6 1:lost
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=true
  output_has_line nights=true
}

@test "a rerun is judged by its own attempt" {
  jobs_of 7 1:failed 1:passed 2:passed 2:passed 2:running
  runs_are 7:schedule::ccc 6:schedule:success:bbb

  run "${script}" 7 2 schedule ccc

  [[ "${status}" -eq 0 ]]
  output_has_line red=false
}

@test "the wrong arguments exit 2 before it calls the API" {
  run "${script}" 7 1 schedule

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"usage: judge-daily-check.sh <run-id> <attempt> <event> <sha>"* ]]
  asked=$(calls gh)
  [[ -z "${asked}" ]]
}

@test "an empty repository name exits 2 before it calls the API" {
  export GH_REPO=

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"GH_REPO is set by the workflow env, and it is empty here."* ]]
  asked=$(calls gh)
  [[ -z "${asked}" ]]
}

@test "a failed read of the jobs exits 2, and says the attempt was not judged" {
  gh_refuses jobs
  runs_are 7:schedule::ccc

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the jobs of run 7 could not be read, so attempt 1 was not judged."* ]]
}

@test "an answer that is not a list of jobs exits 2, and says the attempt was not judged" {
  gh_answers jobs-7 "<html>502</html>"
  runs_are 7:schedule::ccc

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the jobs of run 7 could not be read, so attempt 1 was not judged."* ]]
}

@test "a failed read of the runs exits 2, and says the attempt was not judged" {
  jobs_of 7 1:passed 1:running
  gh_refuses runs

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the runs of daily.yml could not be read, so attempt 1 of run 7 was not \
judged."* ]]
}

@test "an answer that is not a list of runs exits 2, and says the attempt was not judged" {
  jobs_of 7 1:passed 1:running
  gh_answers runs "<html>502</html>"

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the runs of daily.yml could not be read, so attempt 1 of run 7 was not \
judged."* ]]
}

@test "a failed read of an earlier night exits 2, and says the attempt was not judged" {
  jobs_of 7 1:lost 1:running
  gh_answers jobs-6 "<html>502</html>"
  jobs_of 4 1:lost
  runs_are 7:schedule::ccc 6:schedule:failure:bbb 4:schedule:failure:aaa

  run "${script}" 7 1 schedule ccc

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the jobs of run 6 could not be read, so attempt 1 was not judged."* ]]
}
