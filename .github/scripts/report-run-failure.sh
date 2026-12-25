#!/usr/bin/env bash
# Say that a run broke, where somebody reads it.
#
#   the callers:   .github/workflows/bump.yml
#                  .github/workflows/release.yml
#                  .github/workflows/publish.yml
#                  .github/workflows/daily.yml
#
#   report-run-failure.sh <run> <run-url> <issue>
#
#   <run>      bump, release, publish or daily, the workflow that failed, or
#              daily-lost, the daily check that lost a job 3 nights in a row
#   GH_REPO    the repository `gh` acts on
#   GH_TOKEN   a token that may open and comment on an issue
#   SINCE      for daily, the link to the commits since the last green run
#
# Exits 0 when the failure is recorded, and 2 when it cannot run.
set -euo pipefail

# shellcheck source=scripts/report.sh
. "$(dirname "$0")/../../scripts/report.sh"

if [[ $# -ne 3 ]]; then
  echo "usage: report-run-failure.sh <run> <run-url> <issue>" >&2
  exit 2
fi

if [[ -z "${GH_REPO:-}" ]]; then
  echo "GH_REPO is set by the workflow env, and it is empty here." >&2
  exit 2
fi

workflow=$1
run=$2
issue=$3
again="It failed again"

# The title is one half of the deduplication key, so it carries no date and no number.
case "${workflow}" in
  bump)
    title="The nightly bump failed"
    body=$(
      cat <<BODY
A scheduled run of \`.github/workflows/bump.yml\` failed before it proposed anything.

| | |
|---|---|
| the run | ${run} |
| what it does | proposes a newer nightly for a person to sign |
| what its failing means | ⚠️ **the pinned toolchain stops moving, and nothing else says so** |

**This is not a red pull request.** A scheduled run has no pull request, so no gate refuses it and \
nothing else reports it. That is why this issue exists.

Two other things look identical from outside and are not this:

- the week had no newer nightly, which exits 0 and opens nothing
- a proposal is already open, which stands down on purpose

Later failures are added to this issue as comments rather than opening another. Close it once the \
bump runs clean.

[#${issue}](https://github.com/${GH_REPO}/issues/${issue}) owns the workflow.
BODY
    )
    ;;
  release)
    title="The release run failed"
    body=$(
      cat <<BODY
A run of \`.github/workflows/release.yml\` failed.

| | |
|---|---|
| the run | ${run} |
| what it does | tags a merged release, or proposes the next one |
| what its failing means | ⚠️ **a merged release stays untagged, or the next one is never \
proposed, and nothing else says so** |

**This is not a red pull request.** A scheduled run has no pull request, so no gate refuses it and \
nothing else reports it. That is why this issue exists.

Two other things look identical from outside and are not this:

- nothing since the tag reaches the changelog, which exits 0 and opens nothing
- a release pull request is already open, which stands down on purpose

Later failures are added to this issue as comments rather than opening another. Close it once a \
release run passes.

[#${issue}](https://github.com/${GH_REPO}/issues/${issue}) owns the workflow.
BODY
    )
    ;;
  publish)
    title="The publish run failed"
    body=$(
      cat <<BODY
A run of \`.github/workflows/publish.yml\` on a release tag failed.

| | |
|---|---|
| the run | ${run} |
| what it does | builds the wheels of a release tag and uploads them to PyPI |
| what its failing means | ⚠️ **the tag exists, and PyPI holds none of its wheels, or \
only some** |

**This is not a red pull request.** No pull request runs this workflow, and GitHub notifies \
nobody of a run that a bot started. That is why this issue exists.

Re-run the failed jobs of the run, or start a new run on the tag:

\`\`\`sh
gh workflow run publish.yml --ref v<version>
\`\`\`

⚠️ PyPI refuses a file it already has. If the run uploaded some of the wheels, a second upload \
fails on those.

Later failures are added to this issue as comments rather than opening another. Close it once a \
publish run passes.

[#${issue}](https://github.com/${GH_REPO}/issues/${issue}) owns the workflow.
BODY
    )
    ;;
  daily)
    if [[ -z "${SINCE:-}" ]]; then
      echo "SINCE is set by the workflow env, and it is empty here." >&2
      exit 2
    fi
    title="The daily check failed"
    body=$(
      cat <<BODY
A run of \`.github/workflows/daily.yml\`, the daily check of macOS on \`main\`, failed.

| | |
|---|---|
| the run | ${run} |
| the commits since the last green run | ${SINCE} |
| what it does | runs each macOS job on \`main\` once a day, and refuses no merge |
| what its failing means | ⚠️ **\`main\` breaks on macOS, and no gate says so** |

**This is not a red pull request.** No gate runs on macOS, so only this issue says that \`main\` \
broke there.

A job that GitHub cancelled before it ran a step is lost. A run that only lost jobs is not red, \
so it adds nothing here, and the next day runs them again.

Later failures are added to this issue as comments rather than opening another. Close it once a \
daily check passes.

[#${issue}](https://github.com/${GH_REPO}/issues/${issue}) owns the workflow.
BODY
    )
    ;;
  daily-lost)
    title="The daily check lost its jobs 3 nights in a row"
    again="It lost its jobs again"
    body=$(
      cat <<BODY
On each of the last 3 scheduled runs of \`.github/workflows/daily.yml\`, GitHub cancelled at \
least one macOS job before it ran a step.

| | |
|---|---|
| the last run | ${run} |
| what it does | runs each macOS job on \`main\` once a day, and refuses no merge |
| what its losing means | ⚠️ **a job it lost checked nothing on macOS, 3 nights in a row** |

Rerun the jobs it lost, or start a daily check by hand:

\`\`\`sh
gh run rerun <run-id> --failed
gh workflow run daily.yml
\`\`\`

Later nights that lose a job are added to this issue as comments rather than opening another. \
Close it once a night runs each of its jobs.

[#${issue}](https://github.com/${GH_REPO}/issues/${issue}) owns the workflow.
BODY
    )
    ;;
  *)
    echo "<run> is bump, release, publish, daily or daily-lost, and it is ${workflow} here." >&2
    exit 2
    ;;
esac

# `gh` reads the author that `GITHUB_TOKEN` writes as `app/github-actions`.
# ⚠️ Never use `--search` here.
if ! issues=$(gh issue list --repo "${GH_REPO}" --state open --limit 200 \
  --json number,title,author) ||
  ! existing=$(jq -r --arg title "${title}" --arg author app/github-actions \
    '[.[] | select(.title == $title and .author.login == $author)] | first | .number // empty' \
    <<<"${issues}"); then
  cannot "the open issues could not be read, so the failure of ${workflow} was not recorded."
fi

if [[ -n "${existing}" ]]; then
  if ! gh issue comment "${existing}" --repo "${GH_REPO}" --body "${again}: ${run}"; then
    cannot "#${existing} could not be commented on, so the failure of ${workflow} was not recorded."
  fi
  echo "commented on #${existing} rather than opening a second issue"
  exit 0
fi

if ! number=$(gh issue create --repo "${GH_REPO}" --title "${title}" \
  --label bug --label wayfinder:task --body "${body}"); then
  cannot "the issue could not be opened, so the failure of ${workflow} was not recorded."
fi
echo "opened ${number}"
