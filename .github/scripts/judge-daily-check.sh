#!/usr/bin/env bash
# Whether an attempt of the daily check is red, whether it is the third night in a
# row that lost a job, and the commits since the last green run.
#
#   the caller:    .github/workflows/daily.yml
#   the decision:  docs/decisions/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos.md
#
#   judge-daily-check.sh <run-id> <attempt> <event> <sha>
#
#   GH_REPO    the repository `gh` acts on
#   GH_TOKEN   a token that may read the runs of the repository
#
# Prints `red=`, `nights=` and `since=`, one to a line, for $GITHUB_OUTPUT.
# A job is judged once it completed, so the job that runs this script is not.
# A lost job is one that GitHub cancelled before it ran a step. Each other job
# that did not succeed makes the attempt red.
# A night is the first attempt of a scheduled run. `nights` is true on the
# third scheduled run in a row whose first attempt lost a job.
#
# Exits 0 when it judged the attempt, and 2 when it cannot run.
set -euo pipefail

# shellcheck source=scripts/report.sh
. "$(dirname "$0")/../../scripts/report.sh"

if [[ $# -ne 4 || ! "$1" =~ ^[0-9]+$ || ! "$2" =~ ^[0-9]+$ ]]; then
  echo "usage: judge-daily-check.sh <run-id> <attempt> <event> <sha>" >&2
  exit 2
fi

if [[ -z "${GH_REPO:-}" ]]; then
  echo "GH_REPO is set by the workflow env, and it is empty here." >&2
  exit 2
fi

run=$1
attempt=$2
event=$3
sha=$4

# shellcheck disable=SC2016 # jq's own variables, not the shell's
tally='[.jobs[] | select(.run_attempt == $attempt and .status == "completed")
    | (.conclusion == "cancelled" and (.steps | length) == 0) as $lost
    | {lost: $lost, red: (.conclusion != "success" and ($lost | not))}]
  | "\(map(select(.lost)) | length) \(map(select(.red)) | length)"'

# Prints `<lost> <red>`, the count of each among the completed jobs of one
# attempt of one run. A rerun copies each job that passed into its own attempt.
count() {
  local id=$1 which=$2 jobs counts
  if ! jobs=$(gh api "repos/${GH_REPO}/actions/runs/${id}/jobs?filter=all&per_page=100") ||
    ! counts=$(jq -er --argjson attempt "${which}" "${tally}" <<<"${jobs}" 2>/dev/null); then
    cannot "the jobs of run ${id} could not be read, so attempt ${attempt} was not judged."
  fi
  echo "${counts}"
}

# `read` would hide the exit of a command substitution it reads, so each count
# lands in a variable first.
# shellcheck disable=SC2310 # `count` ends each failure in `cannot`, which exits 2
counts=$(count "${run}" "${attempt}") || exit 2
read -r lost red <<<"${counts}"

# shortcut: reads the newest 100 runs on main; a green run older than those
# reads as none, and the link then names the commits up to this run.
if ! runs=$(gh api "repos/${GH_REPO}/actions/workflows/daily.yml/runs?branch=main&per_page=100") ||
  ! jq -e '.workflow_runs | type == "array"' >/dev/null 2>&1 <<<"${runs}"; then
  cannot "the runs of daily.yml could not be read, so attempt ${attempt} of run ${run} was not \
judged."
fi

# A rerun of an older night has newer runs above it, so each read below takes
# only the runs older than this one.
green=$(jq -r --argjson run "${run}" \
  '[.workflow_runs[] | select(.id < $run and .conclusion == "success")][0].head_sha // empty' \
  <<<"${runs}")
if [[ -n "${green}" ]]; then
  since="https://github.com/${GH_REPO}/compare/${green}...${sha}"
else
  since="https://github.com/${GH_REPO}/commits/${sha}"
fi

nights=false
if [[ "${event}" == schedule && "${attempt}" == 1 ]] && ((lost > 0)); then
  nights=true
  earlier=$(jq -r --argjson run "${run}" '[.workflow_runs[]
    | select(.event == "schedule" and .id < $run)][:2] | map(.id | tostring) | join(" ")' \
    <<<"${runs}")
  read -r -a ids <<<"${earlier}"
  ((${#ids[@]} == 2)) || nights=false
  for id in "${ids[@]}"; do
    # shellcheck disable=SC2310 # `count` ends each failure in `cannot`, which exits 2
    counts=$(count "${id}" 1) || exit 2
    read -r before _ <<<"${counts}"
    ((before > 0)) || nights=false
  done
fi

if ((red > 0)); then red=true; else red=false; fi
echo "red=${red}"
echo "nights=${nights}"
echo "since=${since}"
