## Resolved

**A blind rating is owed before an answer picks or changes a form that a tester writes or reads.**
Three fresh agents score the form on a real test, beside pytest and oxitest, and the person decides.
The rule goes in a new record, draft title "a form that a tester meets is rated blind before it is decided".

### 1. Which choices owe a blind rating

- **A form that a tester writes:** the syntax of a test, such as its signature, its cases and its fixtures.
  [What is the Python form of an experiment?](https://github.com/kalonji-tools/purba/issues/967#issuecomment-6878863553) and [What does a tester write to name an input and its role…?](https://github.com/kalonji-tools/purba/issues/700#issuecomment-6469302973) rated forms of this kind.
- **A form that a tester reads:** the report of a run.
- **An answer that changes a form** owes a new rating when one line of the port differs.
  [How does a test reuse an arrange, an act and an assert?](https://github.com/kalonji-tools/purba/issues/1010#issuecomment-6901755382) changed a form with no rating, was reopened, and [its rating flipped two of its decisions](https://github.com/kalonji-tools/purba/issues/1010#issuecomment-6902837623).
- **A form decided before the record** is rated when an answer next changes it. The record rates no form on `main` now.
- The rest of the [public surface](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md#public-surface), such as an exit code, owes no rating.

### 2. What the raters are blind to, how many there are, and what they read

The way of #967, rounds 2 to 5:

- **A fresh agent that reads only the rules sheet ports the test.** The port then tests the sheet too.
- **A form that no runner executes gets a throwaway prototype first,** so that the raters can run it.
- **The test is loguru's [`test_add_option_format.py`](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/test_add_option_format.py),** and one more real test that shows the change. #1010 added flaskr's `test_blog.py`, whose fixtures form a pipeline.
- **Three fresh agents rate.** They do not see the issue, the design history or an earlier score. The forms are under shuffled letters, so a rater does not know which form is new.
- **Each rater runs every form,** adds a case and a test to each, writes the smallest passing test in each, and seeds failures.
- **pytest and oxitest are scored again in each round.** The raters of [prototype 2](https://github.com/kalonji-tools/purba/issues/967#issuecomment-6876537645) scored the same two files 0.28 and 0.43 lower than the raters of an earlier round.

### 3. What the answer reports of the rating

- **A score for each form, beside pytest and oxitest,** and the sentence "A round compares only with itself."
- **A link to each rater's scores, to the prompt word for word, and to the benchmark folder at a commit.** A rating is a claim, so it links what decides it, as [What does a claim in a spec or a resolution carry…?](https://github.com/kalonji-tools/purba/issues/1053#issuecomment-6953460757) decided.
- **The person decides.** The rating does not. An answer that picks a form below the top score says why. [The person owns the Decision Outcome](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/the-person-owns-the-decision-outcome.md).

### 4. Which record holds the rule

- **A new record,** draft title "a form that a tester meets is rated blind before it is decided". It holds the trigger and the way of rating.
- **The claim record of #1053 holds what the answer reports,** with no new section. A rating is one more claim.
- **Two terms in `CONTEXT.md`.**
  **Form:** the text that a tester writes in a test, or reads in the report of a run, apart from what it means. Two forms can mean the same thing.
  **Blind rating:** it links Form. It is not "blind reader", because [Reader](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/CONTEXT.md#reader) is an actor.
  A record defines no word, as [`AGENTS.md` L61](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/AGENTS.md#L61) says, and the record's title uses both.
- **One line in `AGENTS.md`,** under "When you write on an issue". Draft: "Before an answer picks or changes a form that a tester writes or reads, have it rated blind."

### Facts this answer rests on

| fact | source |
|---|---|
| two records on `main` cite a blind rating, both from #700 | the probe below |
| no record says when a blind rating is owed | the same, read by hand: the third hit is "blind spot" |
| `CONTEXT.md` has no entry for a rating, a rater or a form | the same |
| the workflow record already lists three artifacts that are "owed" | the same |
| each round of #967 scored pytest and oxitest again, and the scores moved | [#967, prototype 2](https://github.com/kalonji-tools/purba/issues/967#issuecomment-6876537645) |

<details><summary>Probe, on <code>main</code> at <code>ee8ac27</code></summary>

```
$ git grep -l -i -E 'blind|rater' ee8ac2725ae76f8ca233c4e926be03332b577770 -- docs/decisions CONTEXT.md AGENTS.md
ee8ac2725ae76f8ca233c4e926be03332b577770:docs/decisions/a-test-names-the-fixture-of-each-input.md
ee8ac2725ae76f8ca233c4e926be03332b577770:docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md
ee8ac2725ae76f8ca233c4e926be03332b577770:docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md
$ git grep -n -i -E '^### (blind|rating|rater|form)' ee8ac2725ae76f8ca233c4e926be03332b577770 -- CONTEXT.md
(no output, exit 1)
$ git grep -n -E '^\*\*.* is owed' ee8ac2725ae76f8ca233c4e926be03332b577770 -- docs/decisions/a-change-is-specified-before-it-is-built.md
…:71:**An [implementation plan](../../CONTEXT.md#implementation-plan) is owed before the implementation.**
…:78:**The [post pass](../../CONTEXT.md#post-pass) is owed on work an agent wrote.**
…:97:**A [debrief](../../CONTEXT.md#debrief) is owed when the merged change differs from its implementation plan.**
```

The first command matches "blind spot" too. The third file is a hit of that kind.
The second command finds only an entry whose heading starts with one of the three words.

</details>

### Rejected

- **Only a form that a tester writes.** The report of a run is then decided with no rating.
- **The whole public surface.** A rater cannot score an exit code.
- **Only when the person asks.** #1010 posted an answer with no rating.
- **Three readers rank written examples, as #700 did.** The raters never run the form.
- **One rater.** The scores show no spread.
- **The agent that designed the form ports the test.** It knows rules that the sheet does not hold.
- **No rating until purba runs the form.** [purba's public surface starts empty](https://github.com/kalonji-tools/purba/blob/ee8ac2725ae76f8ca233c4e926be03332b577770/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md), so each form would be decided before any rating.
- **Only a new form re-rates, or the person judges each edit.** #1010's change was an edit.
- **The same two tests every time, or any test the issue picks.** A fixed pair may not show the change, and a free pick invites a test that flatters the form.
- **The ranking decides, as it did on #700.** The person owns the Decision Outcome.
- **A section of the claim record.** It says what a claim carries, and this rule says when a rating is owed.
- **A paragraph of the workflow record.** The way of rating would make that record longer by a whole procedure.
- **No term for a form; the record and `AGENTS.md` spell it out.** The title and the line grow long.
- **A form is the part of the public surface that a tester writes or reads.** The public surface also holds an exit code and flags, which owe no rating.
- **Rate each form on `main` now.** Each would cost a port and three raters before any answer changes it.

### Not decided here

What a blind rating costs in tokens. This answer did not measure it.

Assisted-by: Claude:claude-opus-5-5
