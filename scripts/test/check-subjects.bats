# .github/scripts/check-subjects.sh against the subjects that the hooks of `prek.toml` refuse.
: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  # shellcheck source=scripts/test/fixture.sh
  . "${BATS_TEST_DIRNAME}/fixture.sh"
  script="${BATS_TEST_DIRNAME}/../../.github/scripts/check-subjects.sh"
  refused="Each commit has a subject like \`fix: stop the run at the first error (#12)\`, with a \
type that prek.toml names, a lower-case letter after the colon, at most 72 characters and no \
\`.\`, \`!\` or \`?\` before the number, because the subject is the entry of the changelog, and \
the number leads a later reader to the issue."
  make_repo
  git switch --quiet --create work
}

@test "a branch whose every subject has the form passes, whatever its bodies say" {
  longest="fix: $(printf 'a%.0s' {1..62}) (#3)"
  [[ ${#longest} -eq 72 ]]
  commit "fix: one (#1)" "The run stops. (#9)"
  commit "feat(execution)!: two (#2)" "A sentence of the body." "" "Assisted-by: Claude:a-model"
  commit "${longest}"

  run "${script}" main work

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a commit whose subject breaks the form is refused, and only that commit is named" {
  commit "fix: kept (#1)"
  commit "guard publish refs" "fix: the form stands in the body (#2)"
  commit "fix: also kept (#3)"

  run "${script}" main work

  [[ "${status}" -eq 1 ]]
  named=$(git log -1 --format='%h %s' work~1)
  [[ "${output}" == "${refused}"$'\n  '"${named}" ]]
}

# Each subject breaks one rule and keeps the others, so a hook that does not run
# leaves its subject out.
@test "each rule of the subject refuses the commit that breaks it" {
  long="fix: $(printf 'a%.0s' {1..63}) (#4)"
  [[ ${#long} -eq 73 ]]
  local -a subjects=(
    "stop the run (#1)"
    "fix: Stop the run (#2)"
    "fix: stop the run"
    "${long}"
    "fix: stop the run. (#5)"
    "wip: stop the run (#6)"
    "fix(Scope): stop the run (#7)"
  )
  for subject in "${subjects[@]}"; do
    commit "${subject}"
  done

  run "${script}" main work

  [[ "${status}" -eq 1 ]]
  for subject in "${subjects[@]}"; do
    [[ $'\n'"${output}"$'\n' == *" ${subject}"$'\n'* ]]
  done
}

# `%s` joins the lines above the first empty one, and the hook reads only the first.
@test "a subject that runs onto a second line is refused" {
  commit $'fix: one\nline two (#1)'

  run "${script}" main work

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == "${refused}"$'\n  '*" fix: one line two (#1)" ]]
}

@test "a merge commit is refused, and so is a wrong subject behind it" {
  git switch --quiet --create side main
  commit "guard publish refs"
  git switch --quiet work
  commit "fix: mine (#1)"
  git merge --quiet --no-ff side --message "Merge branch side"

  run "${script}" main work

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *" Merge branch side"* ]]
  [[ "${output}" == *" guard publish refs"* ]]
  [[ "${output}" != *"fix: mine"* ]]
}

@test "a commit the base gained since the branch left it is not read" {
  commit "fix: one (#1)"
  git switch --quiet main
  commit "guard publish refs"

  run "${script}" main work

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "on a runner the refusal is one annotation, and each commit keeps its line" {
  commit "guard publish refs"
  commit "load each wheel"

  GITHUB_ACTIONS=true run "${script}" main work

  [[ "${status}" -eq 1 ]]
  [[ "${#lines[@]}" -eq 1 ]]
  [[ "${output}" == "::error::${refused}%0A"* ]]
  [[ "${output}" == *"%0A"*" guard publish refs"* ]]
  [[ "${output}" == *"%0A"*" load each wheel"* ]]
}

@test "a branch that holds no commit of its own passes" {
  run "${script}" main main

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a range that git cannot read exits 2, and names the range" {
  run "${script}" main nowhere

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == "the subject check could not read the range main..nowhere."* ]]
}

@test "a message that git cannot read exits 2, and refuses no commit" {
  commit "guard publish refs"
  git_fails_on log

  run "${script}" main work

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the subject check could not read the message of "* ]]
  [[ "${output}" != *"${refused}"* ]]
}

@test "a prek that cannot run exits 2, says why, and refuses no commit" {
  commit "guard publish refs"
  fake prek <<'FAKE'
echo "error: Failed to parse prek.toml"
exit 2
FAKE

  run "${script}" main work

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == "the subject check could not run the hooks of prek.toml."* ]]
  [[ "${output}" == *"error: Failed to parse prek.toml"* ]]
  [[ "${output}" != *"${refused}"* ]]
}

# A shell exits 127 for a command that it does not find.
@test "a prek that is not installed exits 2, and neither passes nor refuses a commit" {
  commit "fix: one (#1)"
  fake prek <<'FAKE'
exit 127
FAKE

  run "${script}" main work

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == "the subject check could not run the hooks of prek.toml."* ]]
  [[ "${output}" != *"${refused}"* ]]
}

# On macOS, `mktemp -d` reads TMPDIR only when the system gives no temporary folder, so a
# wrong TMPDIR does not make it fail:
# https://github.com/apple-oss-distributions/shell_cmds/blob/298787009e/mktemp/mktemp.c#L144-L155
@test "a scratch directory that cannot be made exits 2, and refuses no commit" {
  commit "guard publish refs"
  fake mktemp <<'FAKE'
exit 1
FAKE

  run "${script}" main work

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the scratch directory of the subject check could not be made."* ]]
  [[ "${output}" != *"${refused}"* ]]
}

@test "a call without a base and a head exits 2 with the usage" {
  run "${script}" main

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"usage: check-subjects.sh <base> <head>"* ]]
}
