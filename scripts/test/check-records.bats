# scripts/check-records.sh against the records it refuses.
: "${BATS_TEST_DIRNAME:?set by bats}"

setup() {
  # shellcheck source=scripts/test/fixture.sh
  . "${BATS_TEST_DIRNAME}/fixture.sh"
  script="${BATS_TEST_DIRNAME}/../check-records.sh"
  make_repo
  mkdir -p docs/decisions
  record=docs/decisions/a-record-holds.md
  unwired="a Confirmation that admits an unwired gate and names no issue"
  unmatched="a pattern in a reach that matches no tracked file"
  reach="**Reach:** \`docs/decisions/*.md\`"
  area="**Area:** tooling"
  template_refused="A record that the template's comment names is a file beside the records, \
because a writer who follows the comment opens it. A record keeps the file name it was born \
with, so only a deleted record leaves its name dead."
  sections_refused="A record carries four sections, in order: Context and Problem Statement, \
Considered Options, Decision Outcome, Confirmation. They are a public Markdown convention cut to \
its minimum, and Confirmation keeps a record from going stale. Consequences is optional and sits \
between the outcome and the confirmation. Evidence is optional and sits last."
  evidence_refused="A record that links a copy of its evidence ends with an Evidence section. A \
fact row names only the lines that back its fact, and a caption says what each item is and how it \
was made."
  caption_refused="An Evidence section holds one caption for each item, in the form \
\`- **[<item>](../evidence/<record>/<item>/).**\`. The text of the link is the name of the folder \
of the item, so a command can match each item to its caption."
  held_refused="A caption links the folder of an item that holds a tracked copy, because a caption \
of a folder that holds no copy shows a reader nothing."
  uncaptioned_refused="Each folder of an item in docs/evidence/ has a caption in the Evidence \
section of its record, because only the caption says what the item is and how it was made. The \
folder of a record has the name of the record's file."
  misplaced_refused="A copy sits at docs/evidence/<record>/<item>/<file>, in one folder for each \
record and one in it for each item, so the files of different runs do not mix."
  comment_refused="A record reads as current state, so it carries no comment addressed to a \
reviewer. The template carries the drafting instructions, and a leading dot keeps it out of this \
glob."
  issue_refused="A record states what is true and an issue states what happened, so record prose \
carries no issue number. Title the link with the question its issue asks."
  emdash_refused="A record carries no em-dash, because an em-dash joins two ideas in one \
sentence. Use a full stop, a colon, a comma or a list. A code span and a fenced block are \
exempt, because quoting one is quoting an artifact."
  bold_refused="Bold opens a sentence and never sits inside one. A lead-in is what bold is for, \
and whether a bolded phrase is one is read by a reviewer rather than decided here."
  wrap_refused="A sentence stays on one line. A record is rewritten in place, and a wrapped \
paragraph reflows on a one word edit and buries the change in the diff. The line named is where \
the sentence breaks."
  long_refused="A sentence in descriptive text runs to 25 words, a limit borrowed from \
Simplified Technical English. A link counts as one word and so does a code span, because a \
reader reads each as one thing."
  step_refused="A sentence in a numbered list runs to 20 words, a limit borrowed from Simplified \
Technical English for a procedure. A record writes a procedure as a numbered list, so the limit \
reaches each of its items."
  para_refused="A paragraph runs to six sentences, a limit borrowed from Simplified Technical \
English. The line named is where the seventh lands, and a blank line splits the paragraph."
  ing_refused="An -ing form is a technical noun here and never a verb, a rule borrowed from \
Simplified Technical English. A gerund after a form of be, a preposition or a conjunction \
becomes a finite clause."
  tense_refused="A record uses the simple tenses, a rule borrowed from Simplified Technical \
English. A modal with the bare verb is one of them, so must be run stands and has run does not."
  math_refused="A formula in a record is a math fence, so \$ math is refused outside one. A \
record writes each kind of figure in one form."
  icon_refused="A mermaid fence in a record draws no icon. GitHub registers no icon pack and \
loads no FontAwesome, so an icon draws nothing and raises no error. The built-in icons of an \
architecture diagram are the exception: cloud, database, disk, internet and server."
  preamble_refused="A Downside label stands on its own line. Its costs are the list beneath it, \
so a preamble is a sentence the reader carries while reading them."
  counted_refused="A Downside label never counts its costs. A count is one more thing to keep \
true, and one record counted four costs where three rendered."
  listless_refused="A record states its costs as a list under a Downside label, because a \
decision without its cost is advocacy, not a record. A record with no label has no list either, \
so a missing Downside is refused here."
  leadins_refused="Bold marks every Downside lead-in, one for each cost. Fewer lead-ins than \
costs leaves a cost unmarked, and more means a cost opens mid-line and does not render."
  adr_refused="A number cannot be checked against the record it names, so a record cites another \
by its proposition."
  reach_refused="A Decision Outcome opens with a reach: a **Reach:** paragraph that names every \
location where a change makes the record apply, and holds nothing else. A record with no reach \
names no location, so no change can be matched to it, and the prose rules do not read a reach. \
Write a path as a gitattributes pattern in a code span, and a location with no path as its \
glossary word, linked to its CONTEXT.md entry."
  area_refused="A record names each area it decides something in, in an \`**Area:**\` paragraph \
after its reach. docs/README.md is written from these lines, so a record with no line is missing \
from it. An area is design, workflow, writing, tooling, or the name of a part or a concern in \
LANDSCAPE.md."
  chosen_refused="Considered Options holds only what lost, so no option there is marked Chosen. \
The bold decision sentence after the area is the winner, and its reason follows it. Each other \
winner that Decision Outcome does not already state is a list line under that sentence."
  decision_refused="A Decision Outcome opens, after its area, with the decision in one line that \
\`**\` wraps and whose words end with \`.\`, \`?\` or \`!\`. The decision sentence is the \
record's winner, so a reader finds the decision in one place. The line named is where the \
decision sentence stands."
  rejected_refused="A lost option states why it lost, with no mark, because Rejected marks \
nothing in a list of losers. \`mise run fmt:records\` strips Rejected., and the author rewrites \
any other form by hand."
  off_main_refused="A record links a commit only when \`main\` holds it, because a branch beside \
\`main\` can be deleted, and each link into it then dies. Copy what the record cites into \
\`docs/evidence/<record>/<item>/\`, caption the item under Evidence, and link the copy."
  github_refused="A record links a copy of a comment or of a CI log, never its page on GitHub. \
The page does not move with git to another host, and GitHub deletes a CI log. Copy the source \
into \`docs/evidence/<record>/<item>/\`, caption the item under Evidence, and link the copy. A \
record that \`.config/records-that-link-a-comment\` names may still link a comment."
  stale_refused="Each line of \`.config/records-that-link-a-comment\` names a record that still \
links a comment on GitHub. A line whose record links none would let that record link a comment \
again. Delete each line that is blank, names no record, or names a record with no link to a \
comment."
  waiting=.config/records-that-link-a-comment
  purba=https://github.com/kalonji-tools/purba
  landscape >LANDSCAPE.md
  template=docs/decisions/.template.md
  register >"${template}"
  compliant >"${record}"
  git add "${record}"
}

# A template whose comment no rule refuses. The comment names one record, and
# a path and the glossary, which are no record names. Its comment ends on line
# 5, and the form below it is never read.
register() {
  cat <<'TEMPLATE'
<!--
Copy this file to docs/decisions/{the-proposition-as-a-slug}.md.
a-record-holds.md says why, and CONTEXT.md names each word.
docs/agents/a-guide.md is no record.
-->

# {the proposition}
TEMPLATE
}

# A record no rule refuses. Each test changes one thing in it.
compliant() {
  cat <<'RECORD'
# A record holds

## Context and Problem Statement

Something needs a decision.

## Considered Options

- **That.** It lost.

## Decision Outcome

**Reach:** `docs/decisions/*.md`

**Area:** tooling

**This is decided.**

**Downside:**

- **It costs something.** The cost is named.

## Confirmation

`mise run lint:records` reads this.
RECORD
}

# The landscape the area rule reads, two folders above the records. It names one
# part, one invariant and one concern.
landscape() {
  cat <<'LANDSCAPE'
# purba's landscape

## The parts and their dependencies

- **alpha.** Starts the run.

## The invariants

- **one parser.** No part but alpha parses the source.

## The cross-cutting concerns

- **the beta seam.** Carries a live object, in every part.
LANDSCAPE
}

# Replace one piece of a record, and fail when nothing was replaced. A test of
# what a record may hold would otherwise pass on a record it never changed.
#
# The replacement is quoted, because bash reads a bare `&` in one as the match.
swap_in() {
  local body
  body=$(<"$1")
  [[ "${body}" == *"$2"* ]]
  printf '%s\n' "${body/"$2"/"$3"}" >"$1"
}

swap() {
  swap_in "${record}" "$@"
}

# The one sentence of prose the compliant record holds.
prose() {
  swap "Something needs a decision." "$1"
}

# One word short of <count>, in `filler`, so a test adds the last one itself.
words() {
  printf -v filler '%*s' "$(($1 - 1))" ''
  filler=${filler// /word }
}

# A copy that git tracks, at <path> below the folder of the copies.
copy() {
  mkdir -p "$(dirname "docs/evidence/$1")"
  printf 'a result\n' >"docs/evidence/$1"
  git add "docs/evidence/$1"
}

# An Evidence section after the Confirmation, whose line 29 holds the first
# argument and each next line the next one.
evidence() {
  printf '\n## Evidence\n\n' >>"${record}"
  printf '%s\n' "$@" >>"${record}"
}

# The caption of the item <item> of the record, and its <text>, in `line`.
caption() {
  printf -v line -- '- **[%s](../evidence/a-record-holds/%s/).** %s' "$1" "$1" \
    "${2:-The log of one run. A script wrote it.}"
}

# The one sentence of prose links the copy out.txt of the item run.
cite() {
  prose "Something needs [a decision](../evidence/a-record-holds/run/out.txt)."
}

@test "a record that breaks no rule passes" {
  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "the directory is an argument" {
  mkdir -p elsewhere/decisions
  swap "## Considered Options" "## Options"
  mv "${record}" elsewhere/decisions/a-record-holds.md
  cp "${template}" elsewhere/decisions/

  run "${script}" elsewhere/decisions

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
  [[ "${output}" == *$'sits last.\n  elsewhere/decisions/a-record-holds.md'* ]]
}

@test "a record missing a section is refused and named" {
  swap $'## Considered Options\n' ""

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
  [[ "${output}" == *$'sits last.\n  '"${record}"* ]]
}

@test "sections out of order are refused" {
  swap "## Considered Options" "## Decision Outcome"
  swap $'**That.** It lost.\n\n## Decision Outcome' $'**That.** It lost.\n\n## Considered Options'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
}

@test "Consequences between the outcome and the confirmation passes" {
  swap "## Confirmation" $'## Consequences\n\nIt follows.\n\n## Confirmation'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "Consequences anywhere else is refused" {
  swap "## Considered Options" $'## Consequences\n\nIt follows.\n\n## Considered Options'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
}

@test "a comment addressed to a reviewer is refused" {
  prose "<!-- check this -->"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${comment_refused}"
  [[ "${output}" == *"${record}:5:"* ]]
}

@test "the template's comment obeys the prose rules, refused at the template's own line" {
  swap_in "${template}" "says why," "says why, as #45 said,"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${issue_refused}"
  [[ "${output}" == *"${template}:3:"* ]]
}

@test "only the template's comment is read, and never as a record" {
  printf '\nAs #45 said.\n' >>"${template}"

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" != *".template.md"* ]]
}

@test "a record that the template's comment names and no file holds is refused" {
  swap_in "${template}" "a-record-holds.md" "a-gone-record.md"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${template_refused}"
  [[ "${output}" == *"${template}:3: a-gone-record.md"* ]]
}

@test "a name with an underscore before it, or a letter after .md, is no record name" {
  swap_in "${template}" "is no record." "is no record, nor note_gone.md, nor a-gone-record.mdx."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a name after another name and a slash is part of a path, and no record name" {
  swap_in "${template}" "is no record." "is no record, nor a-record-holds.md/a-gone-record.md."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a name with a second extension is no record name" {
  swap_in "${template}" "is no record." "is no record, nor a-gone-record.md.bak."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a name before a full stop is a record name" {
  swap_in "${template}" "is no record." "is no record, and neither is a-gone-record.md."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"${template}:4: a-gone-record.md"* ]]
}

@test "a missing name written twice on one line is refused once" {
  swap_in "${template}" "is no record." "is no record, nor a-gone.md, nor a-gone.md again."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  found=$(grep -c "${template}:4: a-gone.md" <<<"${output}")
  [[ "${found}" -eq 1 ]]
}

@test "the first part of a path is no record name, though no file holds it" {
  swap_in "${template}" "is no record." "is no record, nor a-gone-record.md/a-record-holds.md."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a missing record name is refused once, though a longer name before it holds it" {
  swap_in "${template}" "is no record." "is no record, nor a-gone-record.mdx, nor a-gone-record.md"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  found=$(grep -c "${template}:4: a-gone-record.md" <<<"${output}")
  [[ "${found}" -eq 1 ]]
}

@test "a missing template cannot be decided" {
  rm "${template}"

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the comment of ${template} cannot be read"* ]]
}

@test "a missing template says the file is missing, and nothing of the two markers" {
  rm "${template}"

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"is missing"* ]]
  [[ "${output}" != *"stand alone"* ]]
}

@test "a template that exists and cannot be read says so, and not that it is missing" {
  chmod 000 "${template}"

  run "${script}"

  chmod 644 "${template}"
  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"cannot be opened"* ]]
  [[ "${output}" != *"is missing"* ]]
}

@test "a template that does not open with its comment cannot be decided" {
  printf '# {the proposition}\n' >"${template}"

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"the comment of ${template} cannot be read"* ]]
}

@test "a first line that holds more than the marker cannot be decided, and the message says why" {
  swap_in "${template}" $'<!--\nCopy' '<!-- Copy'

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"each stand alone on a line"* ]]
}

@test "a bare issue number is refused" {
  prose "Something needs a decision, as #45 said."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${issue_refused}"
  [[ "${output}" == *"${record}:5:"* ]]
}

@test "an em-dash in prose is refused" {
  prose "Something needs a decision — soon."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${emdash_refused}"
  [[ "${output}" == *"${record}:5"* ]]
}

@test "bold inside a sentence is refused" {
  prose "Something **really** needs a decision."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${bold_refused}"
  [[ "${output}" == *"${record}:5"* ]]
}

@test "a sentence wrapped across two lines is refused where it breaks" {
  prose $'The gate runs\non each record.'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${wrap_refused}"
  [[ "${output}" == *"${record}:5"* ]]
}

@test "a sentence of twenty-six words is refused" {
  words 26
  prose "${filler}end."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${long_refused}"
  [[ "${output}" == *"${record}:5: 26 words"* ]]
}

@test "a sentence of twenty-one words in a numbered list is refused" {
  words 21
  prose "1. ${filler}end."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${step_refused}"
  [[ "${output}" == *"${record}:5: 21 words"* ]]
}

@test "a sentence of twenty-one words in a bulleted list passes" {
  words 21
  prose "- ${filler}end."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a seventh sentence in a paragraph is refused once" {
  prose $'One.\nTwo.\nThree.\nFour.\nFive.\nSix.\nSeven.\nEight.'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${para_refused}"
  [[ "${output}" == *"${record}:11: 7 sentences"* ]]
  [[ "${output}" != *"${record}:12: 8 sentences"* ]]
}

@test "a gerund after a form of be is refused" {
  prose "The gate is running the checks."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${ing_refused}"
  [[ "${output}" == *"${record}:5: running"* ]]
}

@test "a perfect tense is refused" {
  prose "The gate has refused a record."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${tense_refused}"
  [[ "${output}" == *"${record}:5: has refused"* ]]
}

@test "a participle in the participle list is a tense" {
  prose "It has grown one workflow at a time."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"${record}:5: has grown"* ]]
}

@test "a Downside label followed by a sentence is refused" {
  swap "**Downside:**" "**Downside:** It costs."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${preamble_refused}"
  [[ "${output}" != *"A Downside label never counts its costs"* ]]
  [[ "${output}" == *"${record}:19"* ]]
}

@test "a Downside label that counts its costs is refused for both" {
  swap "**Downside:**" "**Downside:** Three costs."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${preamble_refused}"
  output_has_line "${counted_refused}"
}

@test "a record with no Downside label is refused" {
  swap $'**Downside:**\n\n' ""

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${listless_refused}"
  [[ "${output}" == *"${record}: no Downside label"* ]]
}

@test "a cost with no bold lead-in is refused" {
  swap "- **It costs something.** The cost is named." "- It costs something."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${leadins_refused}"
  [[ "${output}" == *"${record}:19: 0 lead-ins over 1 costs"* ]]
}

@test "a numbered citation is refused in a record and passes outside one" {
  citing=docs/decisions/a-second-record-holds.md
  compliant >"${citing}"
  swap_in "${citing}" "Something needs a decision." "Something needs a decision, as ADR-0019 says."
  printf 'oxitest recorded this as ADR-0019.\n' >NOTES.md
  git add NOTES.md

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${adr_refused}"
  [[ "${output}" == *"${citing}:5:"* ]]
  [[ "${output}" != *"NOTES.md"* ]]
}

@test "a Confirmation that admits an unwired gate and names no issue is reported, not refused" {
  swap "\`mise run lint:records\` reads this." "The gate is not wired."

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == *"${unwired}"$'\n\n  '"${record}"* ]]
}

@test "on a runner an unwired gate writes no annotation" {
  swap "\`mise run lint:records\` reads this." "The gate is not wired."

  GITHUB_ACTIONS=true run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" != *"::error::"* ]]
  [[ "${output}" == *"${unwired}"* ]]
}

@test "every rule a record breaks is reported in one run" {
  prose "Something — as #45 said — **really** needs it."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${issue_refused}"
  output_has_line "${emdash_refused}"
  output_has_line "${bold_refused}"
}

@test "on a runner each rule a record breaks is one annotation" {
  prose "Something — as #45 said — needs it."

  GITHUB_ACTIONS=true run "${script}"

  [[ "${status}" -eq 1 ]]
  annotations=$(grep -c '^::error::' <<<"${output}" || true)
  [[ "${annotations}" -eq 2 ]]
  [[ "${output}" == *"::error::A record states what is true"*"%0A  ${record}:5:"* ]]
  [[ "${output}" == *"::error::A record carries no em-dash"*"%0A  ${record}:5"* ]]
}

@test "the passive voice and a formal word are reported and never refused" {
  prose "The gate is refused by nothing. We utilize it."

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == *"the borrowed rules a command reports and never refuses"* ]]
  [[ "${output}" == *"in the passive voice             3 of    10 sentences  30%"* ]]
  [[ "${output}" == *"the formal words found"*"utilize"* ]]
}

@test "evidence density is reported for each record and for all of them" {
  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == *" 80.0%    4 of   5  ${record}"* ]]
  [[ "${output}" == *"all records  80.0%  4 of 5"* ]]
}

@test "a record with no prose line is refused, and the report does not abort" {
  printf '# Nothing\n' >"${record}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"all records  no prose line to read"* ]]
  [[ "${output}" != *"division by 0"* ]]
}

@test "a directory holding no record exits 2" {
  run "${script}" docs/nowhere

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"no record found in docs/nowhere."* ]]
}

@test "a tag that check-records.sh does not know exits 2" {
  unset PURBA_CHECK_PROSE # it fakes cargo, which a built binary skips
  fake cargo <<'FAKE'
printf 'unheard\tdocs/decisions/a-record-holds.md:1\n'
FAKE

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"unheard"* ]]
}

@test "outside a git repository it reads the records" {
  swap "${reach}" "${reach} \`nowhere/**\`"
  mkdir -p "${BATS_TEST_TMPDIR}/bare/docs/decisions"
  cp "${record}" "${template}" "${BATS_TEST_TMPDIR}/bare/docs/decisions/"
  cp LANDSCAPE.md "${BATS_TEST_TMPDIR}/bare/"
  cd "${BATS_TEST_TMPDIR}/bare"

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" != *"${unmatched}"* ]]
}

@test "evidence density lists the barest record first" {
  second=docs/decisions/b-second-record.md
  compliant >"${second}"
  swap_in "${second}" "Something needs a decision." "\`This\` needs a decision."
  swap_in "${second}" "**This is decided.**" "**\`This\` is decided.**"

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == *" 80.0%    4 of   5  ${record}"*" 40.0%    2 of   5  ${second}"* ]]
}

@test "a fifth section after the Confirmation is refused" {
  printf '\n## Notes\n\nOne more thing.\n' >>"${record}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
  [[ "${output}" == *$'sits last.\n  '"${record}"* ]]
}

@test "a record that links a copy and has no Evidence is refused at the link" {
  local row='| it runs | [out.txt L1 at 1234abcd](../evidence/a-record-holds/run/out.txt#L1) |'
  prose $'Something needs a decision.\n\n| fact | source |\n|---|---|\n'"${row}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${evidence_refused}"
  output_has_line "  ${record}:9"
}

@test "an image of a copy in a record with no Evidence is refused at the image" {
  prose $'Something needs a decision.\n\n![a plot](../evidence/a-record-holds/run/plot.png)'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${evidence_refused}"
  output_has_line "  ${record}:7"
}

@test "a link to a copy in a code span links no copy" {
  prose "Something needs \`[a decision](../evidence/a-record-holds/run/out.txt)\`."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a record that ends with Evidence, whose caption links the item of its copy, passes" {
  copy a-record-holds/run/out.txt
  cite
  caption run
  evidence 'Each item below holds one run.' '' "${line}"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "Consequences, then the Confirmation, then Evidence passes" {
  copy a-record-holds/run/out.txt
  cite
  swap "## Confirmation" $'## Consequences\n\nIt follows.\n\n## Confirmation'
  caption run
  evidence "${line}"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "Evidence before the Confirmation is refused for its sections" {
  copy a-record-holds/run/out.txt
  cite
  caption run
  swap "## Confirmation" $'## Evidence\n\n'"${line}"$'\n\n## Confirmation'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
  [[ "${output}" == *$'sits last.\n  '"${record}"* ]]
  [[ "${output}" != *"${evidence_refused}"* ]]
}

@test "a line of Evidence that is not the caption of an item of its record is refused at its line" {
  copy a-record-holds/run/out.txt
  cite
  caption run
  evidence "${line}" \
    '- [run](../evidence/a-record-holds/run/). It has no bold.' \
    '- **[run](../evidence/another-record/run/).** It names another record.' \
    '- **[the run](../evidence/a-record-holds/run/).** Its text is not the folder.' \
    '- **[run](../evidence/a-record-holds/run/out.txt).** It links a file.'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${caption_refused}"
  [[ "${output}" != *"  ${record}:29"* ]]
  output_has_line "  ${record}:30"
  output_has_line "  ${record}:31"
  output_has_line "  ${record}:32"
  output_has_line "  ${record}:33"
}

@test "an Evidence that holds no caption is refused at its heading" {
  printf '\n## Evidence\n\nNothing is here.\n' >>"${record}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${caption_refused}"
  output_has_line "  ${record}:27"
}

@test "a caption whose folder holds no tracked copy is refused" {
  caption run
  evidence "${line}"
  mkdir -p docs/evidence/a-record-holds/run
  printf 'a result\n' >docs/evidence/a-record-holds/run/out.txt

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${held_refused}"
  output_has_line "  ${record}:29: run"
}

@test "an item that no caption links is refused, also in a folder that names no record" {
  copy a-record-holds/run/out.txt
  copy a-record-holds/other/out.txt
  copy gone/run/out.txt
  mkdir -p docs/evidence/a-record-holds/stray
  printf 'a result\n' >docs/evidence/a-record-holds/stray/out.txt
  caption run
  evidence "${line}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${uncaptioned_refused}"
  output_has_line "  docs/evidence/a-record-holds/other/"
  output_has_line "  docs/evidence/gone/run/"
  [[ "${output}" != *"  docs/evidence/a-record-holds/run/"* ]]
  [[ "${output}" != *"stray"* ]]
}

@test "a tracked copy that does not sit in the folder of an item is refused" {
  copy loose.txt
  copy a-record-holds/loose.txt
  copy a-record-holds/run/deep/out.txt
  printf 'a result\n' >docs/evidence/a-record-holds/stray.txt

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${misplaced_refused}"
  output_has_line "  docs/evidence/loose.txt"
  output_has_line "  docs/evidence/a-record-holds/loose.txt"
  output_has_line "  docs/evidence/a-record-holds/run/deep/out.txt"
  [[ "${output}" != *"${uncaptioned_refused}"* ]]
  [[ "${output}" != *"stray"* ]]
}

@test "two Evidence sections are refused for their sections" {
  copy a-record-holds/run/out.txt
  caption run
  evidence "${line}"
  evidence "${line}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
  [[ "${output}" == *$'sits last.\n  '"${record}"* ]]
}

@test "with the directory as an argument, it reads the copies beside it" {
  mkdir -p elsewhere/decisions elsewhere/evidence
  mv "${record}" elsewhere/decisions/a-record-holds.md
  cp "${template}" elsewhere/decisions/
  printf 'a result\n' >elsewhere/evidence/loose.txt
  git add elsewhere/evidence/loose.txt
  copy loose.txt

  run "${script}" elsewhere/decisions

  [[ "${status}" -eq 1 ]]
  output_has_line "${misplaced_refused}"
  output_has_line "  elsewhere/evidence/loose.txt"
  [[ "${output}" != *"docs/evidence/loose.txt"* ]]
}

@test "outside a git repository it reads no copy" {
  local bare="${BATS_TEST_TMPDIR}/bare"
  caption run
  evidence "${line}"
  mkdir -p "${bare}/docs/decisions" "${bare}/docs/evidence/a-record-holds/run" \
    "${bare}/docs/evidence/a-record-holds/other"
  cp "${record}" "${template}" "${bare}/docs/decisions/"
  cp LANDSCAPE.md "${bare}/"
  printf 'a result\n' >"${bare}/docs/evidence/loose.txt"
  printf 'a result\n' >"${bare}/docs/evidence/a-record-holds/run/out.txt"
  printf 'a result\n' >"${bare}/docs/evidence/a-record-holds/other/out.txt"
  cd "${bare}"

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" != *"${misplaced_refused}"* ]]
  [[ "${output}" != *"${held_refused}"* ]]
  [[ "${output}" != *"${uncaptioned_refused}"* ]]
}

@test "an issue number with no space before it is refused" {
  prose "Something needs a decision(#45)."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${issue_refused}"
}

@test "the report counts the articles and the words it read" {
  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == *"articles                         2 in    23 words"* ]]
  [[ "${output}" == *"formal words                     0 in    23 words"* ]]
}

@test "a Decision Outcome that does not open with a reach is refused" {
  swap "${reach}"$'\n\n' ""

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${reach_refused}"
  [[ "${output}" == *"${record}:13"* ]]
}

@test "a reach below the first line of the Decision Outcome is refused" {
  swap "${reach}"$'\n\n'"${area}"$'\n\n**This is decided.**' \
    $'**This is decided.**\n\n'"${reach}"$'\n\n'"${area}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${reach_refused}"
  [[ "${output}" == *"${record}:13"* ]]
}

@test "a pattern that matches no tracked file is listed, and refused nowhere" {
  swap "${reach}" "${reach} \`nowhere/**\`"
  mkdir nowhere
  printf 'untracked\n' >nowhere/file

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" == *"${unmatched}"$'\n\n  '"${record}: nowhere/**"* ]]
  [[ "${output}" != *": docs/decisions/*.md"* ]]
}

@test "on a runner a pattern that matches nothing writes no annotation" {
  swap "${reach}" "${reach} \`nowhere/**\`"

  GITHUB_ACTIONS=true run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" != *"::error::"* ]]
  [[ "${output}" == *"${unmatched}"* ]]
}

@test "a reach that names no location is refused" {
  swap "${reach}" "**Reach:** each location where a change makes this record apply"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${reach_refused}"
  [[ "${output}" == *"${record}:13"* ]]
}

@test "a reach is not prose, so its length and its words are not counted" {
  printf -v many "\`p%d/**\` " {1..30}
  swap "${reach}" "${reach} ${many% }"

  run "${script}"

  [[ "${status}" -eq 0 ]]
  [[ "${output}" != *"runs to 25 words"* ]]
  [[ "${output}" == *"articles                         2 in    23 words"* ]]
}

@test "a paragraph that opens with Reach outside the Decision Outcome is prose" {
  words 26
  prose "**Reach:** ${filler}end."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${long_refused}"
}

@test "a reach that holds prose beside its locations is refused" {
  swap "${reach}" "${reach}"$'\n'"It has never read the records."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${reach_refused}"
  [[ "${output}" == *"${record}:13"* ]]
}

@test "a reach of words and patterns across two lines passes" {
  swap "${reach}" "${reach} [commit message](../../CONTEXT.md#commit-message)"$'\n'"\`chorestart\`"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "an area that the landscape names passes" {
  swap "${area}" "**Area:** the beta seam"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "the four areas outside the landscape pass, a comma between two" {
  swap "${area}" "**Area:** design, workflow, writing, tooling, alpha"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a record with no area line is refused where the line belongs" {
  swap "${area}"$'\n\n' ""

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${area_refused}"
  [[ "${output}" == *"${record}:15"* ]]
}

@test "an area line below the decision is refused" {
  swap "${area}"$'\n\n**This is decided.**' $'**This is decided.**\n\n'"${area}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${area_refused}"
  [[ "${output}" == *"${record}:15"* ]]
}

@test "an area line with no area is refused" {
  swap "${area}" "**Area:**"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${area_refused}"
  [[ "${output}" == *"${record}:15"* ]]
}

@test "an area outside the list is refused and named" {
  swap "${area}" "**Area:** bugs, tooling"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${area_refused}"
  [[ "${output}" == *"${record}:15: bugs"* ]]
  [[ "${output}" != *": tooling"* ]]
}

@test "an invariant of the landscape is no area" {
  swap "${area}" "**Area:** one parser"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"${record}:15: one parser"* ]]
}

@test "a landscape that names no part cannot be decided" {
  printf '# purba\x27s landscape\n' >LANDSCAPE.md

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"LANDSCAPE.md names no part"* ]]
}

@test "math outside a math fence is refused" {
  prose "Something needs a decision at \$x\$ now."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${math_refused}"
  [[ "${output}" == *"${record}:5"* ]]
}

@test "an icon in a mermaid fence is refused" {
  prose $'Something needs a decision.\n\n```mermaid\nflowchart LR\n  A[fa:fa-twitter Tweet]\n```'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${icon_refused}"
  [[ "${output}" == *"${record}:9"* ]]
}

@test "a record whose fence holds a ## line passes" {
  prose $'Something needs a decision.\n\n```sh\n## not a heading\n```'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a record whose fence holds a <!-- passes" {
  prose $'Something needs a decision.\n\n```html\n<!-- quoted -->\n```'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a record whose fence holds a #12 passes" {
  prose $'Something needs a decision.\n\n```sh\ngh issue view #12\n```'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a record whose fence holds an ADR-12 passes" {
  prose $'Something needs a decision.\n\n```text\nADR-12\n```'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a #12 on the line after a closing fence is refused" {
  prose $'Something needs a decision.\n\n```sh\ngh issue view\n```\nIt waits on #12.'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${issue_refused}"
  [[ "${output}" == *"${record}:10:"* ]]
}

@test "a paragraph line followed by --- is refused for its sections" {
  prose $'Something needs a decision.\n---'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${sections_refused}"
  [[ "${output}" == *$'sits last.\n  '"${record}"* ]]
}

@test "a winner marked Chosen in Considered Options is refused where it stands" {
  swap "- **That.** It lost." "- **That.** Chosen. It won."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${chosen_refused}"
  [[ "${output}" == *"${record}:9"* ]]
}

@test "a lost option that opens with Rejected. is refused, and the refusal names the fixer" {
  swap "- **That.** It lost." "- **That.** Rejected. It lost."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${rejected_refused}"
  [[ "${output}" == *"${record}:9"* ]]
}

@test "another form of Rejected that opens a lost option is refused" {
  swap "- **That.** It lost." "- **That.** Rejected on measurement. It lost."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${rejected_refused}"
  [[ "${output}" == *"${record}:9"* ]]
}

@test "Rejected later in the reason of a lost option passes" {
  swap "- **That.** It lost." "- **That.** It lost. A review Rejected it."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "an option marked Chosen inside a fence in Considered Options passes" {
  swap "- **That.** It lost." $'- **That.** It lost.\n\n```text\n- **This.** Chosen.\n```'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a lead-in with Chosen after it outside Considered Options passes" {
  swap "**This is decided.**" $'**This is decided.**\n\n- **This.** Chosen. Rejected.'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "an option marked Chosen inside a tilde fence in Considered Options passes" {
  swap "- **That.** It lost." $'- **That.** It lost.\n\n~~~text\n- **This.** Chosen.\n~~~'

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a plain decision sentence after the area is refused where it stands" {
  swap "**This is decided.**" "This is decided."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${decision_refused}"
  [[ "${output}" == *"${record}:17"* ]]
}

@test "a decision sentence bold in part is refused where it stands" {
  swap "**This is decided.**" "**This is decided**, for now."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${decision_refused}"
  [[ "${output}" == *"${record}:17"* ]]
}

@test "a decision that opens with a list item is refused" {
  swap "**This is decided.**" "- **This is decided.**"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${decision_refused}"
  [[ "${output}" == *"${record}:17"* ]]
}

@test "a decision that opens with a fence is refused" {
  swap "**This is decided.**" $'```text\nThis is decided.\n```'

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${decision_refused}"
  [[ "${output}" == *"${record}:17"* ]]
}

@test "a gerund after beside is refused" {
  prose "The gate sits beside checking the records."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  [[ "${output}" == *"${record}:5: checking"* ]]
}

@test "a bold label straight after the area is refused where it stands" {
  swap "**This is decided.**" "**Note:**"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${decision_refused}"
  [[ "${output}" == *"${record}:17"* ]]
}

@test "a bold line that ends no sentence is refused where it stands" {
  swap "**This is decided.**" "**This is decided (for now)**"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${decision_refused}"
  [[ "${output}" == *"${record}:17"* ]]
}

@test "a decision sentence that holds ** in a code span passes" {
  swap "**This is decided.**" "**The reach \`**\` is decided.**"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a decision sentence with a space after it passes" {
  swap "**This is decided.**" "**This is decided.** "

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a decision sentence that ends in an emphasis passes" {
  swap "**This is decided.**" "**This is decided *for now*.**"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a decision sentence that ends in a quote passes" {
  swap "**This is decided.**" "**The word is \"done.\"**"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a decision sentence that ends in a parenthesis passes" {
  swap "**This is decided.**" "**This is decided (for now.)**"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a decision sentence that ends in a single quote passes" {
  swap "**This is decided.**" "**The word is 'done.'**"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a built binary that PURBA_CHECK_PROSE names reads the prose, and no cargo starts" {
  fake cargo <<'FAKE'
exit 1
FAKE
  fake check-prose </dev/null
  export PURBA_CHECK_PROSE="${BATS_TEST_TMPDIR}/bin/check-prose"

  run "${script}"

  started=$(calls cargo)
  ran=$(calls check-prose)
  [[ -z "${started}" ]]
  [[ "${ran}" == *"participles.txt ${record}"* ]]
}

@test "a link in a record to a commit that only another branch holds is refused" {
  tree=$(git rev-parse 'HEAD^{tree}')
  side=$(git commit-tree -m "proto: a result" "${tree}")
  git branch side "${side}"
  link="${purba}/blob/${side}/result.md"
  prose "The result shows it in [a result](${link})."

  run env PURBA_BASE=main "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${off_main_refused}"
  output_has_line "  ${record}:5: ${link}"
}

@test "a link in a record to a commit of its own branch, after the base, is refused" {
  base=$(git rev-parse HEAD)
  commit "docs: a result"
  link="${purba}/blob/$(git rev-parse --short=8 HEAD)/result.md?plain=1#L3"
  prose "The result shows it in [a result](${link})."

  run env PURBA_BASE="${base}" "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:5: ${link}"
}

@test "a link in a record to a commit that the base holds passes" {
  start=$(git rev-parse HEAD)
  prose "The tree holds it in [the start](${purba}/tree/${start}/docs)."

  run env PURBA_BASE=main "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "the two links that keep their SHA link pass without their commit, and no other does" {
  zygote="${purba}/tree/eff7a9d/research/macos-start/zygote"
  wheel="${purba}/commit/de826d5060c00d3769c6a235a3bc0c69295e34e3"
  inside="${zygote}/run.sh"
  prose "The folder [zygote](${zygote}) and the build [de826d50](${wheel}) hold it."
  swap "- **That.** It lost." "- **That.** It lost, as [a script](${inside}) shows."

  run env PURBA_BASE=main "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:9: ${inside}"
  # errexit ignores a command that `!` negates, so `|| false` makes it fail the test.
  ! output_has_line "  ${record}:5: ${zygote}" || false
  ! output_has_line "  ${record}:5: ${wheel}" || false
}

@test "in a shallow clone, a record with a link to a commit cannot be checked" {
  start=$(git rev-parse HEAD)
  prose "The tree holds it in [the start](${purba}/tree/${start}/docs)."
  git add --all
  commit "docs: a record"
  git clone --quiet --depth 1 "file://${PWD}" "${BATS_TEST_TMPDIR}/shallow"
  cd "${BATS_TEST_TMPDIR}/shallow"

  run env PURBA_BASE=HEAD "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"whole history"* ]]
}

@test "with no base, a link to a commit cannot be checked, and a record with none passes" {
  unset PURBA_BASE

  run "${script}"

  [[ "${status}" -eq 0 ]]

  start=$(git rev-parse HEAD)
  prose "The tree holds it in [the start](${purba}/tree/${start}/docs)."

  run "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"PURBA_BASE"* ]]
}

@test "a link to the page of a commit outside main is refused, second on its line" {
  tree=$(git rev-parse 'HEAD^{tree}')
  side=$(git commit-tree -m "proto: a result" "${tree}")
  git branch side "${side}"
  start=$(git rev-parse HEAD)
  held="${purba}/tree/${start}/docs"
  link="${purba}/commit/${side}"
  prose "The tree holds it in [the start](${held}) and [a result](${link})."

  run env PURBA_BASE=main "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:5: ${link}"
  ! output_has_line "  ${record}:5: ${held}" || false
}

@test "with no PURBA_BASE, the base is the merge base of HEAD with origin/main" {
  unset PURBA_BASE
  git update-ref refs/remotes/origin/main HEAD
  commit "docs: a result"
  head=$(git rev-parse HEAD)
  link="${purba}/blob/${head}/result.md"
  prose "The result shows it in [a result](${link})."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:5: ${link}"
}

@test "outside a git repository, a link in a record to a commit is not read" {
  unknown=0123456789abcdef0123456789abcdef01234567
  prose "The result shows it in [a result](${purba}/commit/${unknown})."
  mkdir -p "${BATS_TEST_TMPDIR}/bare/docs/decisions"
  cp "${record}" "${template}" "${BATS_TEST_TMPDIR}/bare/docs/decisions/"
  cp LANDSCAPE.md "${BATS_TEST_TMPDIR}/bare/"
  cd "${BATS_TEST_TMPDIR}/bare"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a PURBA_BASE that git cannot read cannot be checked" {
  start=$(git rev-parse HEAD)
  prose "The tree holds it in [the start](${purba}/tree/${start}/docs)."

  run env PURBA_BASE=no-such-base "${script}"

  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"no-such-base"* ]]
}

@test "a short SHA that the base holds passes, and a link to another repository is not read" {
  short=$(git rev-parse --short=8 HEAD)
  other=https://github.com/owner/repo/blob/0123456789abcdef0123456789abcdef01234567/a.md
  prose "The start holds it in [its commit](${purba}/commit/${short}) and [another](${other})."

  run env PURBA_BASE=main "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a link to a comment on an issue or on a pull request is refused, in a code span too" {
  issue="${purba}/issues/12#issuecomment-34"
  pull="${purba}/pull/56#issuecomment-78"
  prose "The result shows it in [a comment](${issue}) and \`${pull}\`."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${github_refused}"
  output_has_line "  ${record}:5: ${issue}"
  output_has_line "  ${record}:5: ${pull}"
}

@test "a link in a record to a CI run, or to a job of one, is refused" {
  page="${purba}/actions/runs/123"
  job="${purba}/actions/runs/123/job/456"
  prose "The run shows it in [a run](${page}) and [a job](${job})."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${github_refused}"
  output_has_line "  ${record}:5: ${page}"
  output_has_line "  ${record}:5: ${job}"
}

@test "each other form of a comment or a CI run on GitHub is refused, in any repository" {
  other=https://github.com/owner/repo
  # Built from `host`, so lint:links visits none of these addresses as written.
  host=github.com
  www=www.${host}
  gist=gist.${host}
  api_host=api.${host}
  api="https://${api_host}/repos/owner/repo"
  sources=(
    "${purba}/pull/56#discussion_r90"
    "${purba}/pull/56#pullrequestreview-91"
    "${purba}/pull/56/files#r96"
    "${purba}/pull/56/files#discussion_r97"
    "${other}/pull/56/commits/abc1234#r98"
    "${other}/commit/abc1234#commitcomment-99"
    "${other}/discussions/7#discussioncomment-92"
    "${other}/issues/8#issuecomment-94"
    "http://${host}/kalonji-tools/purba/issues/9#issuecomment-100"
    "https://${www}/kalonji-tools/purba/issues/9#issuecomment-101"
    "https://${gist}/someone/abc123#gistcomment-102"
    "${api}/issues/comments/103"
    "${purba}/runs/93"
    "${other}/actions/runs/95"
    "${purba}/pull/56/checks?check_run_id=104"
    "${other}/commit/abc1234/checks/105"
    "${api}/actions/runs/106"
    "${api}/actions/jobs/107"
  )
  text=''
  for link in "${sources[@]}"; do
    text+="[a source](${link}), "
  done
  prose "The result shows it in ${text}and more."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${github_refused}"
  for link in "${sources[@]}"; do
    output_has_line "  ${record}:5: ${link}"
  done
}

@test "the five links to a CI run that the check keeps pass, and no other does" {
  ids=(43061327780 43074911472 50033805608 50180924810 50340539688)
  links=''
  for id in "${ids[@]}"; do
    links+="[a rerun](${purba}/actions/runs/${id}), "
  done
  sixth="${purba}/actions/runs/43074911473"
  inside="${purba}/actions/runs/43061327780/job/456"
  prose "The reruns are ${links}[a job](${inside}) and [another](${sixth})."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:5: ${sixth}"
  output_has_line "  ${record}:5: ${inside}"
  for id in "${ids[@]}"; do
    # errexit ignores a command that `!` negates, so `|| false` makes it fail the test.
    ! output_has_line "  ${record}:5: ${purba}/actions/runs/${id}" || false
  done
}

@test "a link in a record to a whole issue or a whole pull request passes" {
  issue="${purba}/issues/12"
  pull="${purba}/pull/56"
  prose "The question is [an issue](${issue}), and [a change](${pull}) answers it."

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a record on the list may link a comment but no CI run, and one off it may link neither" {
  comment="${purba}/issues/12#issuecomment-34"
  review="${purba}/pull/56/files#r78"
  page="${purba}/actions/runs/123"
  prose "It shows in [a comment](${comment}), [a review](${review}) and [a run](${page})."
  other=docs/decisions/another-record-holds.md
  compliant >"${other}"
  swap_in "${other}" "Something needs a decision." "It shows in [a comment](${comment})."
  mkdir -p .config
  printf '%s\n' a-record-holds.md >"${waiting}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:5: ${page}"
  output_has_line "  ${other}:5: ${comment}"
  ! output_has_line "  ${record}:5: ${comment}" || false
  ! output_has_line "  ${record}:5: ${review}" || false
  ! output_has_line "  ${waiting}:1: a-record-holds.md" || false
}

@test "a line of the list is refused when its record links no comment, or names no record" {
  mkdir -p .config
  printf '%s\n' a-record-holds.md no-such-record.md >"${waiting}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${stale_refused}"
  output_has_line "  ${waiting}:1: a-record-holds.md"
  output_has_line "  ${waiting}:2: no-such-record.md"
}

@test "a line of the list is refused when its record links only a CI run and a whole issue" {
  prose "It shows in [a run](${purba}/actions/runs/123) and [an issue](${purba}/issues/12)."
  mkdir -p .config
  printf '%s\n' a-record-holds.md >"${waiting}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${waiting}:1: a-record-holds.md"
}

@test "a blank line of the list is refused" {
  prose "It shows in [a comment](${purba}/issues/12#issuecomment-34)."
  mkdir -p .config
  printf '%s\n' a-record-holds.md '' >"${waiting}"

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "${stale_refused}"
  output_has_line "  ${waiting}:2: "
}

@test "a list that exists and cannot be read exits 2" {
  prose "It shows in [a comment](${purba}/issues/12#issuecomment-34)."
  mkdir -p .config
  printf '%s\n' a-record-holds.md >"${waiting}"
  chmod 000 "${waiting}"

  run "${script}"

  chmod 644 "${waiting}"
  [[ "${status}" -eq 2 ]]
  [[ "${output}" == *"${waiting} cannot be read."* ]]
}

@test "a line of the list passes when its record links only a review comment" {
  prose "It shows in [a review](${purba}/pull/56/files#r78)."
  mkdir -p .config
  printf '%s\n' a-record-holds.md >"${waiting}"

  run "${script}"

  [[ "${status}" -eq 0 ]]
}

@test "a review comment and a commit comment through the API are refused" {
  # Built from `host`, so lint:links visits neither address as written.
  host=api.github.com
  api="https://${host}/repos/owner/repo"
  prose "It shows in [one](${api}/pulls/comments/108) and [two](${api}/comments/109)."

  run "${script}"

  [[ "${status}" -eq 1 ]]
  output_has_line "  ${record}:5: ${api}/pulls/comments/108"
  output_has_line "  ${record}:5: ${api}/comments/109"
}
