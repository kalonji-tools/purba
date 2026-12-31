# What a case wrote prints under its line, below `wrote:` and after six spaces

## Context and Problem Statement

[purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) says when purba shows what a [case](../../CONTEXT.md#case) wrote.
No title on `main` says where that text prints, or how a tester tells it from purba's lines.
That is a judgement.

| fact | source |
|---|---|
| on `main`, a test can print the line of a test that does not exist, and text with no newline at its end puts purba's line on the same row | [`main.terminal.txt` L71, L75-L78 at `42578a29`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/main.terminal.txt#L71-L78) |
| where only the start of each line is set in, what follows a `\r` starts in the first column, and can print such a line too | [`indented.pipe.txt` L76 at `42578a29`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/indented.pipe.txt#L76), [`issuecomment-8131796873.md` L24](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/issuecomment-8131796873.md) |
| the prototype then set in what follows a `\r` too, and ended a colour with the text, on CPython 3.12 | [`round3-text-3.12.txt` L48, L53 at `42578a29`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/round3-text-3.12.txt#L48-L53) |
| on what the line tells, the text before the line of its case scored 3.00 on each file, and the text under it, after four spaces, 3.67 to 4.33 | [`means.txt` L2-L11 at `2c277edc`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/first-output-rating/means.txt) |
| in a second rating, the text below `wrote:`, after six spaces, scored 3.00 to 4.00; the text after four spaces, with no heading, 3.00 to 4.00, and higher on no file; pytest 4.00 to 5.00; oxitest 2.00 to 3.67 | [`means.txt` L2-L21 at `2c277edc`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/means.txt) |
| each of the three raters of the second rating says that `wrote:` tells the text of the test from purba's | [`rater1.md` L47](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater1.md), [`rater2.md` L60](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater2.md) and [`rater3.md` L48](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater3.md) at `2c277edc` |
| each of these raters says that `wrote:` over an exception that CPython ignored makes a fault read as ordinary text | [`rater1.md` L48](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater1.md), [`rater2.md` L28](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater2.md) and [`rater3.md` L50](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater3.md) at `2c277edc` |
| each of these raters gives as pytest's strong points what it shows at a fault, and its count of an ignored exception; raters 1 and 3 also name its labelled blocks of what the test wrote | [`rater1.md` L25-L26](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater1.md), [`rater2.md` L32-L33](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater2.md) and [`rater3.md` L32-L34](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/rater3.md) at `2c277edc` |
| where one file holds all the text, purba cannot tell CPython's text from the text of the test | [`issuecomment-8131796873.md` L48](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/issuecomment-8131796873.md) |
| in the prototype, the text of a case that passes beside a project error prints before the line of that error; where that line is the only one of the case, the text prints after it | [`indented.pipe.txt` L40-L51, L118-L120 at `42578a29`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/indented.pipe.txt#L40-L51) |
| the prototype prints the text of a load that an interrupt ends, and the text that a second interrupt writes, with no line of a case or a module above it, and no spaces | [`indented.hangs.txt` L9-L12, L25-L28 at `42578a29`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/indented.hangs.txt#L9-L28) |
| for a case that writes 100 MB and fails, the largest process of the run took 211 MB where purba sets the text in, and 112 MB where it does not, on CPython 3.12 | [`large-3.12.txt` L5, L9 at `42578a29`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/large-3.12.txt) |

## Considered Options

- **The text prints before the line of its case.** It reads as the text of the case above. It scored lower than the text under the line on each file.
- **The text prints under the line of its case, after four spaces, with no heading.** It scored lower than the text below `wrote:` on three of five files, and higher on no file.
- **The bytes print as they are.** A test's `\r` can then print a line of a test that does not exist.
- **CPython's part gets a heading of its own.** Where one file holds all the text, purba cannot tell that part from the rest.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** reporting

**What a case wrote prints under its line, below `wrote:` and after six spaces.**
Each rater says that `wrote:` tells the text of the test from purba's.

```text
test_reader.py::test_reads_an_amount raised: KeyError: 'cents'
    raised in read() at shop/reader.py:10
    wrote:
      reading row 8...
```

- **What follows a `\r` is set in too, and a colour that the test left on ends with its text.** So a test's `\r` prints no line in the first column.
- **One `wrote:` stands over the whole text, CPython's part too.** purba holds the text in one place.
- **The text comes last, after each other line of the case.** The line of a project error of the case prints before it.
- **purba adds a newline when the text ends without one.** Else purba's next line stands on the same row.
- **The text of a load that fails prints in the same form, under the line of the module.**
- **A text that has no line of a case or a module prints alone, with no `wrote:` and no spaces.** It is the text of a load that passed and in which CPython wrote, or of a load that an interrupt ended.

This form scored below pytest on each file of the second rating.
[A blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form](a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md#decision-outcome) asks an answer to say why it picks such a form.
pytest leads by what it shows at a fault and by its count of an ignored exception.
Neither is about what a case wrote.
That is a judgement.
Two of the raters also name its labelled blocks of that text, and `wrote:` is a label too.

[Does a failed assert say on which line of the file it stands?](https://github.com/kalonji-tools/purba/issues/1884) holds a part of what pytest shows at a fault.

**Downside:**

- **`wrote:` over an exception that CPython ignored makes a fault read as ordinary text.** Each rater of the second rating said so. [An exception that CPython ignores is a project error](of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md#decision-outcome) gives such a case a line of its own. So this holds only where a suppression lets the exception pass, or where a raise ends the call.
- **Each case that shows its text takes one line more.**
- **An escape that moves the cursor up can still write over a line of purba.** That is a judgement.
- **No rating scored a case with a project error, the text of a load that fails, or a text that prints alone.**
- **Each rating used three raters of one model, and each screen went through a pipe.** Two raters of the second rating say that they had notes of the purba project in their context ([`README.md` L19-L23 at `2c277edc`](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/README.md)).

## Confirmation

In `tests/held_output.bats`, `mise run test:wheel` checks the place and the form of the text of a case and of a load that fails. It checks a text that prints alone too.
In `crates/reporting/tests/wrote.rs`, `mise run test:rust` checks the spaces after a `\r`, the end of a colour and the newline. It cuts the text at each byte.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) lets reporting print the text.

[Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810) decided this record.
[Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878) built the forms.

## Evidence

- **[output-answers](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/output-answers/).** The agent's table of the answers on [Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810), as it read on 2026-12-28. Its rows D6 to D8 hold the decision of this record.
- **[output-decision](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/output-decision/).** The agent's spec on [Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810), as it read on 2026-12-28. It reads `main` at `533e3822`. A mark at its end says that post pass 1 found breaches in it.
- **[held-output-prototype](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/held-output-prototype/).** The agent's findings on [Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878), as they read on 2026-12-28. `README.md` of the branch `proto/1878-held-output` says how each file but `round3-text-3.12.txt` was made. Each other file here is one that it names `raw/…` or `raw/3.12/…`, and comes from CPython 3.12. In `indented`, the text prints under the line of its case, after four spaces. The commit `cbab7361` added `round3-text-3.12.txt`, with the code that sets in what follows a `\r`.
- **[first-output-rating](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/first-output-rating/).** The means of the blind rating of [How do raters who know nothing of the design score the screen of a run that hides what a passing test wrote, and the name of the dial that shows it?](https://github.com/kalonji-tools/purba/issues/1881), from the branch `proto/1881-output-rating`. `README.md` says how three raters of one model scored five screens, and names the limits.
- **[second-output-rating](../evidence/what-a-case-wrote-prints-under-its-line-below-wrote/second-output-rating/).** The means of the blind rating of [How do raters who know nothing of the design score a heading over the text of a failing test, and the name `passed-output` for the dial that shows the text of a pass?](https://github.com/kalonji-tools/purba/issues/1883), and the report of each rater, from the folder `proto/1881-second` of the same branch. `README.md` says how three new raters of one model scored four screens. `reader.headed.txt` and `handle.headed.txt` are two screens of the form that this record picks.
