# Suppress a check

Some of purba's checks refuse a test for a practice, such as `[foreign-decorator]` or `[assert-before-expectation]`.
A suppression lets one such test break one such check, with a reason, so that the test runs.

## Which checks a suppression can name

The name of a check is the word in brackets before its words, such as `assert-before-expectation`.

- These can be suppressed: `foreign-decorator` `foreign-framework` `name-bound-again` `not-one-comparison` `computed-expected` `second-path` `assert-before-expectation` `swallowed-raise` `patched-name` `mock-without-spec` `iterator-read` `type-alone`.
- No other check can be suppressed.

## Suppress a check for one test

```python
# purba: suppress[assert-before-expectation] the original checks three states in turn
def test_states():
    ...
```

- Write `# purba: suppress[<check>] <reason>` on a line of its own, right above the `def`, or above its first decorator. No blank line stands between them.
- Name one check in each suppression. Stack several, one on each line, for several checks.
- The reason is required.

## Suppress a check for each test of a file

```python
# purba: suppress-module[foreign-decorator] each test here is wrapped
import os
```

- Write `# purba: suppress-module[<check>] <reason>` above the file's first statement, other than its docstring.
- A test's own suppression of a check takes the place of the file's suppression of that check, for that test.

## What a run shows

- A suppressed check prints a warning under the line of its test, and the reason on the line below: `⚠ suppressed [<check>] <words>`.
- The count line counts each one: `1 case: 1 passed; 1 suppressed`. A suppressed check changes no exit code.

## Faults

Each is a project error.

- A `# purba:` comment that reads as no suppression and no tag, or a suppression with no reason.
- A suppression of a check that cannot be suppressed, or a name that no check has.
- A suppression above no test, or a `suppress-module[…]` below the file's first statement.
- **A suppression that suppresses nothing.** It is a project error of the file, and the run fails. purba says so only where it could have seen the check break. A test that did not run, or that raised before its check, leaves the suppression of a check that a run sees unjudged.

A fault right above a test refuses that test. Any other fault blocks each test of the file.
