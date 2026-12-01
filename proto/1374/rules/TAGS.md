# A tag on a test

A tag is a word that a tester puts on a test, so that a query can pick the tests that carry it.
Each tag is registered, with its meaning, in the project's file.

## Register each tag

The table `[tool.purba.tags]` in the project's `pyproject.toml` holds each tag and its meaning:

```toml
[tool.purba.tags]
slow = "takes over a second"
db = "needs the database"
```

- The key is the tag, and the value is its meaning: a string that is not empty.
- A test that carries a tag that the table does not hold is a project error. The test does not run, and no setting lets it run.
- A tag in the table with an empty meaning is a project error, and no test runs.
- A tag in the table that no test carries is a project error of `pyproject.toml`, and the run fails. purba checks it only in a run that reads every test file of the project, so a run of one file does not.

## Put a tag on a test

```python
# purba: tag[slow]
def test_migrate():
    assert 3 * 3 == 9


# purba: tag[slow]
# purba: tag[db]
def test_load():
    assert int("7") == 7
```

- Write `# purba: tag[<word>]` on a line of its own, right above the `def`, or above its decorators. Only comments may stand between it and the `def`. The file imports nothing for it.
- A tag comment that no test stands right below, such as one with a blank line before the `def`, is a project error of the file, and no test of the file runs.
- A comment that starts with `# purba:` and reads as no tag is a project error of the test below it.
- A tag comment whose `# purba:` is one edit off, such as `# pruba:`, `# Purba:` or `# purba` with no colon, is a project error of the test below it.
- A test carries several tags with one comment each, and each tag once. The same tag twice on one test is a project error of the test.
- A tag changes nothing in how the test runs. It only lets a query pick it.

## Pick tests by tag

```sh
purba 'tag(slow)'
purba 'tag(slow) & !tag(db)'
purba 'tag(slow) | tests/test_internals.py'
```

`QUERY.md` holds the rest of the query.
A `tag(…)` term whose tag the table does not hold is an error, exit 3, and no test runs.
