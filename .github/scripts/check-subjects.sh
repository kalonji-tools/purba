#!/usr/bin/env bash
# Name each commit of a branch whose subject the hooks of `prek.toml` refuse.
#
#   the caller:    .github/workflows/commits.yml
#   the rules:     prek.toml, each hook of the stage `commit-msg`
#   the decision:  docs/decisions/a-commit-outlives-its-review.md
#
#   check-subjects.sh <base> <head>
#
# `prek` must be on PATH.
#
# Exits 1 when a hook refuses a commit, and 2 when this script cannot run.
set -euo pipefail

root=$(dirname "$0")/../..
# shellcheck source=scripts/report.sh
. "${root}/scripts/report.sh"

[[ $# -eq 2 ]] || cannot "usage: check-subjects.sh <base> <head>"

scratch=$(mktemp -d) || cannot "the scratch directory of the subject check could not be made."
trap 'rm -r "${scratch}"' EXIT

commits=$(git rev-list "$1".."$2" 2>"${scratch}/stderr") ||
  cannot "the subject check could not read the range $1..$2." "$(<"${scratch}/stderr")"

broken=()
while read -r sha; do
  [[ -n "${sha}" ]] || continue
  git log -1 --format=%B "${sha}" >"${scratch}/message" ||
    cannot "the subject check could not read the message of ${sha}."

  # prek exits 1 when a hook refuses the message.
  code=0
  said=$(prek run --color never --config "${root}/prek.toml" --stage commit-msg \
    --commit-msg-filename "${scratch}/message" 2>&1) || code=$?
  case "${code}" in
    0) ;;
    1)
      named=$(git log -1 --format='%h %s' "${sha}") ||
        cannot "the subject check could not read the subject of ${sha}."
      broken+=("${named}")
      ;;
    *) cannot "the subject check could not run the hooks of prek.toml." "${said}" ;;
  esac
done <<<"${commits}"

if [[ ${#broken[@]} -gt 0 ]]; then
  refuse "Each commit has a subject like \`fix: stop the run at the first error (#12)\`, with a \
type that prek.toml names, a lower-case letter after the colon, at most 72 characters and no \
\`.\`, \`!\` or \`?\` before the number, because the subject is the entry of the changelog, and \
the number leads a later reader to the issue." "${broken[@]}"
fi

finish
