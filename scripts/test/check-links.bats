# scripts/check-links.sh against the links and the cited paths it refuses.
: "${BATS_TEST_DIRNAME:?set by bats}"

setup() {
  # shellcheck source=scripts/test/fixture.sh
  . "${BATS_TEST_DIRNAME}/fixture.sh"
  script="${BATS_TEST_DIRNAME}/../check-links.sh"
  make_repo
  # The comments cite paths in purba, and this repository holds none of them.
  # The settings are the `[tool.lychee]` table, wherever it sits in the file.
  awk '/^\[/ { inside = ($0 ~ /^\[tool\.lychee[].]/) } inside && !/^[[:space:]]*#/' \
    "${BATS_TEST_DIRNAME}/../../pyproject.toml" >lychee.part
  write b.md '# Title'
  write a.md '[the title](b.md#title)'
  write docs/decisions/record.md '# A record'
  write tasks.toml '#   the decision:  docs/decisions/record.md'
  write pyproject.toml '[project]' 'readme = "README.md"' "$(<lychee.part)"
  rm lychee.part
  write README.md '# purba'
  settle
  export PURBA_BASE=HEAD
  offline="A link to a file or a heading in this tree is refused when its target does not exist. \
A renamed file leaves every link to it dead."
  online="A link in a file this branch changes is refused unless it reaches its target as \
written, or its server does not answer in time or answers 503 or 429, because its reader must \
reach the address it names. A link in any other file is read only for a target in this tree."
  cited="A path that a comment cites is refused when git does not track it. A renamed file \
leaves every comment that cites it pointing nowhere."
  pypi="A link in the README is refused unless it names a full address or a heading of the \
README, because PyPI shows the README as purba's page, and any other link resolves to nothing \
there."
  slow="A link whose server does not answer in time, or answers 503 or 429, passes unchecked"
}

# The block of output that starts at a summary, up to the blank line after it.
block() {
  local rest=${output#*"$1"}
  [[ "${rest}" != "${output}" ]] || return 1
  printf '%s' "${rest%%$'\n\n'*}"
}

# Each file is written whole, one argument to a line.
write() {
  local file=$1
  shift
  mkdir -p "$(dirname "${file}")"
  printf '%s\n' "$@" >"${file}"
}

settle() {
  git add --all
  git commit --quiet --message "docs: settle"
}

# A fake that keeps what each leg was asked to read, and refuses nothing.
fake_lychee() {
  fake lychee <<'FAKE'
leg=online
[[ "$*" != *--offline* ]] || leg=offline
[[ "$*" != *--dump* ]] || leg=readme
cat >"${BATS_TEST_TMPDIR}/inputs.${leg}"
FAKE
}

@test "a tree whose links and cited paths all resolve passes" {
  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a dead link to a tracked file is refused, though the branch did not change that file" {
  git rm --quiet b.md
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${offline}"
  [[ "${output}" == "${offline}"$'\n'* ]]
  [[ "${output}" == *$'\n  [a.md]'* ]]
  [[ "${output}" == *"b.md#title"* ]]
}

@test "a dead link is named when FORCE_COLOR is set" {
  git rm --quiet b.md
  settle

  run env FORCE_COLOR=3 "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${offline}"
  [[ "${output}" == *"b.md#title"* ]]
}

@test "a link to a heading that does not exist is refused" {
  write a.md '[the title](b.md#nope)'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${offline}"
  [[ "${output}" == *"b.md#nope"* ]]
}

@test "a built URL, a fixture and an email address pass the online leg" {
  # shellcheck disable=SC2016 # the script's own expansion, written as it is in the tree
  write scripts/report.sh 'url="https://github.com/${GH_REPO}/issues/${issue}"' \
    'one=https://github.com/o/purba/issues/9' 'two=https://github.com/owner/name/issues/65' \
    'mail=42+owner@users.noreply.github.com'
  git add --all

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a dead link inside a code span is refused" {
  # Joined at run time, because the gate reads this file too.
  local dead
  dead="file:"///gone/nowhere.md
  write a.md "See \`${dead}\` here."
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${offline}"
  [[ "${output}" == *"${dead}"* ]]
}

@test "a file .gitattributes marks generated is not read for a link or a cited path" {
  # Joined at run time, because the gate reads this file too.
  local dead
  dead="file:"///gone/nowhere.md
  write .gitattributes 'made.txt linguist-generated'
  write made.txt "source = \"${dead}\"" '# docs/gone.md'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]

  cp made.txt read.txt
  git add read.txt

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"${dead}"* ]]
  [[ "${output}" == *"read.txt:2: docs/gone.md"* ]]
  [[ "${output}" != *"made.txt"* ]]
}

@test "a copy of a record's evidence is not read for a link or a cited path" {
  # Joined at run time, because the gate reads this file too.
  local dead
  dead="file:"///gone/nowhere.md
  write docs/evidence/record/run.txt "source = \"${dead}\"" '# docs/gone.md'
  write docs/evidence/record/README.md '[the form](forms/FORM.md)'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]

  # A name that starts as the folder does, so a pathspec that leaves out more fails.
  cp docs/evidence/record/run.txt docs/evidence.txt
  git add docs/evidence.txt

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"${dead}"* ]]
  [[ "${output}" == *"docs/evidence.txt:2: docs/gone.md"* ]]
  [[ "${output}" != *"docs/evidence/"* ]]
}

@test "the online leg does not read a changed copy of a record's evidence" {
  fake_lychee
  write docs/evidence/record/run.txt 'changed'
  write c.md 'new'
  git add --all

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "$(<"${BATS_TEST_TMPDIR}/inputs.online")" == "c.md" ]]
}

@test "the online leg reads only the files changed since PURBA_BASE, and no deleted file" {
  fake_lychee
  write .gitattributes 'made.txt linguist-generated'
  write made.txt 'changed'
  write c.md 'new'
  git rm --quiet b.md
  git add --all

  run "${script}"

  [[ "${status}" -eq 0 ]]
  asked=$(calls lychee)
  mapfile -t legs <<<"${asked}"
  [[ ${#legs[@]} -eq 3 ]]
  [[ "${legs[0]}" == *"--offline"* && "${legs[0]}" != *"--dump"* ]]
  [[ "${legs[1]}" != *"--offline"* ]]
  [[ "${legs[2]}" == *"--dump"* ]]
  online_inputs=$(LC_ALL=C sort "${BATS_TEST_TMPDIR}/inputs.online")
  expected=$(printf '%s\n' .gitattributes c.md)
  [[ "${online_inputs}" == "${expected}" ]]
  offline_inputs=$(LC_ALL=C sort "${BATS_TEST_TMPDIR}/inputs.offline")
  expected=$(printf '%s\n' .gitattributes README.md a.md c.md chorestart \
    docs/decisions/record.md pyproject.toml tasks.toml)
  [[ "${offline_inputs}" == "${expected}" ]]
  [[ "$(<"${BATS_TEST_TMPDIR}/inputs.readme")" == "README.md" ]]
}

@test "on a laptop the base is the merge base with origin/main" {
  fake_lychee
  unset PURBA_BASE
  git update-ref refs/remotes/origin/main HEAD
  write c.md 'new'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "$(<"${BATS_TEST_TMPDIR}/inputs.online")" == "c.md" ]]

  git update-ref -d refs/remotes/origin/main

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"PURBA_BASE"* ]]
}

@test "a base git cannot read stops the check with exit 2" {
  run env PURBA_BASE=no-such-ref "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"what this branch changes against no-such-ref cannot be read"* ]]
}

@test "a base that looks like an option is not read as one" {
  run env PURBA_BASE="--output=${BATS_TEST_TMPDIR}/written" "${script}"

  [[ "${status}" -eq 2 ]]
  [[ ! -e "${BATS_TEST_TMPDIR}/written" ]]
}

@test "a dead link the online leg finds is refused" {
  fake lychee <<'FAKE'
cat >/dev/null
[[ "$*" != *--offline* ]] || exit 0
printf '[c.md]:\n[404] https://example.invalid/gone (at 1:1) | Rejected status code\n'
exit 2
FAKE
  write c.md 'new'
  git add --all

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${online}"
  [[ "${output}" == *"[404] https://example.invalid/gone"* ]]
  [[ "${output}" != *"${offline}"* ]]
}

@test "a link that times out and a link that answers 503 pass, and a warning names each" {
  fake lychee <<'FAKE'
cat >/dev/null
[[ "$*" != *--offline* ]] || exit 0
printf '[c.md]:\n'
printf '[TIMEOUT] https://example.invalid/slow (at 1:1) | Request timed out\n'
printf '[503] https://example.invalid/busy (at 2:1) | Rejected status code: 503\n'
exit 2
FAKE
  write c.md 'new'
  git add --all

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == "${slow}"* ]]
  warning=$(block "${slow}")
  [[ "${warning}" == *"because the state of that server is no fault of this change"* ]]
  [[ "${warning}" == *$'\n  [c.md]:'* ]]
  [[ "${warning}" == *"[TIMEOUT] https://example.invalid/slow"* ]]
  [[ "${warning}" == *"[503] https://example.invalid/busy"* ]]
  [[ "${output}" != *"${online}"* ]]
}

@test "a dead link is refused beside a link that times out, and each is named under its own file" {
  fake lychee <<'FAKE'
cat >/dev/null
[[ "$*" != *--offline* ]] || exit 0
printf '[c.md]:\n'
printf '[TIMEOUT] https://example.invalid/slow (at 1:1) | Request timed out\n'
printf '[404] https://example.invalid/gone (at 2:1) | Rejected status code: 404\n'
printf '[d.md]:\n'
printf '[404] https://example.invalid/lost (at 1:1) | Rejected status code: 404\n'
exit 2
FAKE
  write c.md 'new'
  write d.md 'new'
  git add --all

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${online}"
  refusal=$(block "${online}")
  [[ "${refusal}" == *$'\n  [c.md]:'* && "${refusal}" == *$'\n  [d.md]:'* ]]
  [[ "${refusal}" == *"[404] https://example.invalid/gone"* ]]
  [[ "${refusal}" == *"[404] https://example.invalid/lost"* ]]
  [[ "${refusal}" != *"[TIMEOUT]"* ]]
  warning=$(block "${slow}")
  [[ "${warning}" == *$'\n  [c.md]:'* && "${warning}" != *"[d.md]"* ]]
  [[ "${warning}" == *"[TIMEOUT] https://example.invalid/slow"* ]]
  [[ "${warning}" != *"[404]"* ]]
}

@test "a link that answers 503 alone passes, with a warning" {
  fake lychee <<'FAKE'
cat >/dev/null
[[ "$*" != *--offline* ]] || exit 0
printf '[c.md]:\n[503] https://example.invalid/busy (at 1:1) | Rejected status code: 503\n'
exit 2
FAKE
  write c.md 'new'
  git add --all

  run "${script}"

  [[ "${status}" -eq 0 ]]
  warning=$(block "${slow}")
  [[ "${warning}" == *"[503] https://example.invalid/busy"* ]]
  [[ "${output}" != *"${online}"* ]]
}

@test "a link that answers 429 alone passes, with a warning" {
  fake lychee <<'FAKE'
cat >/dev/null
[[ "$*" != *--offline* ]] || exit 0
printf '[c.md]:\n[429] https://example.invalid/limited (at 1:1) | '
printf 'Rejected status code: 429 Too Many Requests\n'
exit 2
FAKE
  write c.md 'new'
  git add --all

  run "${script}"

  [[ "${status}" -eq 0 ]]
  warning=$(block "${slow}")
  [[ "${warning}" == *"[429] https://example.invalid/limited"* ]]
  [[ "${warning}" == *$'\n  [c.md]:'* ]]
  [[ "${output}" != *"${online}"* ]]
}

@test "a dead link to a file in a changed file is refused once" {
  write c.md '[gone](gone.md)'
  git add --all

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${offline}"
  [[ "${output}" != *"${online}"* ]]
}

@test "a lychee that cannot run stops the check with exit 2" {
  fake lychee <<'FAKE'
cat >/dev/null
printf 'Error while loading config\n'
exit 3
FAKE

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"lychee could not run"* ]]
  [[ "${output}" == *"Error while loading config"* ]]
}

@test "a comment that cites a missing path is refused, with its file, line and path" {
  write tasks.toml '[tasks]' '#   the decision:  docs/decisions/gone.md'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${cited}"
  [[ "${output}" == *"tasks.toml:2: docs/decisions/gone.md"* ]]
}

@test "a cited directory that holds a tracked file passes, and a glob is skipped" {
  write .github/workflows/x.yml '# .github/workflows/ docs/decisions/ .github/** docs/gone/*.md'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a path outside a comment, or in Markdown, is not read" {
  write tasks.toml 'run = "scripts/gone.sh"'
  write README.md '# See docs/gone.md'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a comment in a file with no extension, and a // comment, are read" {
  write CODEOWNERS '# docs/gone.md'
  write src/lib.rs '// scripts/gone.sh'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"CODEOWNERS:1: docs/gone.md"* ]]
  [[ "${output}" == *"src/lib.rs:1: scripts/gone.sh"* ]]
}

@test "a path that a comment cites under crates/ is checked" {
  write crates/purba/Cargo.toml '[package]'
  write crates/purba/src/lib.rs '// crates/purba/gone.rs' '// crates/purba/Cargo.toml'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${cited}"
  [[ "${output}" == *"crates/purba/src/lib.rs:1: crates/purba/gone.rs"* ]]
  [[ "${output}" != *"crates/purba/src/lib.rs:2:"* ]]
}

@test "a cited path on disk that git does not track is refused" {
  write docs/untracked.md '# Not tracked'
  write tasks.toml '# docs/untracked.md'
  git add tasks.toml
  git commit --quiet --message "docs: cite it"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"tasks.toml:1: docs/untracked.md"* ]]
}

@test "a relative link in the README is refused" {
  write LICENSE 'MIT'
  write README.md '# purba' '[MIT License](LICENSE)'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${pypi}"
  [[ "${output}" == *"README.md: LICENSE"* ]]
  [[ "${output}" != *"${offline}"* ]]
}

@test "a relative image in the README is refused" {
  write docs/logo.png 'png'
  write README.md '# purba' '![the logo](docs/logo.png)'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"README.md: docs/logo.png"* ]]
}

@test "a relative reference definition and a relative HTML link in the README are refused" {
  write CONTRIBUTING.md '# Contributing'
  write README.md '# purba' '[the guide][guide]' '' '[guide]: CONTRIBUTING.md' \
    '<a href="b.md">b</a>'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"README.md: CONTRIBUTING.md"* ]]
  [[ "${output}" == *"README.md: b.md"* ]]
}

@test "a link to a heading of the README passes" {
  write README.md '# purba' '## Building' '[Building](#building)'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "a relative link in a file PyPI does not show passes" {
  write LICENSE 'MIT'
  write a.md '[MIT License](LICENSE)'
  settle

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ -z "${output}" ]]
}

@test "the README is the file pyproject.toml names" {
  write LICENSE 'MIT'
  write README.md '# purba' '[MIT License](LICENSE)'
  write pyproject.toml '[project]' 'readme = "docs/page.md"'
  write docs/page.md '# A page' '[the record](decisions/record.md)'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"docs/page.md: docs/decisions/record.md"* ]]
  [[ "${output}" != *"README.md:"* ]]
}

@test "a pyproject.toml that names no readme stops the check with exit 2" {
  write pyproject.toml '[project]' 'name = "purba"'
  settle

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"names no readme"* ]]
}

@test "every refusal is reported in one run" {
  git rm --quiet b.md
  write tasks.toml '# docs/gone.md'
  settle

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${offline}"
  output_has_line "${cited}"
}

@test "a run from a subdirectory reads the whole tree" {
  write tasks.toml '# docs/gone.md'
  settle
  mkdir -p deep/er

  cd deep/er
  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"tasks.toml:1: docs/gone.md"* ]]
}

@test "outside a git repository the check stops with exit 2" {
  mkdir -p "${BATS_TEST_TMPDIR}/plain"

  cd "${BATS_TEST_TMPDIR}/plain"
  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"git repository"* ]]
}
