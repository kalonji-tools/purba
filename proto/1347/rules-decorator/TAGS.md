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

## Put a tag on a test

```python
import purba


@purba.tag("slow")
def test_migrate():
    assert 3 * 3 == 9


@purba.tag("slow")
@purba.tag("db")
def test_load():
    assert int("7") == 7
```

- Write `@purba.tag("<word>")` above the `def`, with `import purba` at the top of the file. Or write `@tag("<word>")`, with `from purba import tag`.
- The file imports the decorator from purba, with no alias. A decorator that the file does not import, or that it names through an alias such as `import purba as p`, is not purba's, and the test is refused as `[foreign-decorator]`.
- The word is a string literal. purba reads it from the text of the file, without importing it. A name or an expression in its place, such as `@purba.tag(SLOW)`, is a project error of the test, and no setting lets it run.
- A test carries several tags with one decorator each, and each tag once. The same tag twice on one test is a project error of the test.
- A tag changes nothing in how the test runs. It only lets a query pick it.

## Pick tests by tag

```sh
purba 'tag(slow)'
purba 'tag(slow) & !tag(db)'
purba 'tag(slow) | tests/test_internals.py'
```

`QUERY.md` holds the rest of the query.
A `tag(…)` term whose tag the table does not hold is an error, exit 3, and no test runs.
