## Resolved

**An id holds each character that Python takes in a name.** `is_word` widens to those characters. So the rerun of `.purba/failed.q` reads the id of each test that runs, and the id of each blocked test in a class.

- **No test that runs today becomes refused.** To refuse the test would refuse `def test_नमस्ते():`, an ordinary Hindi word.
- **The grammar needs no quotes.** A query takes `!`, `&`, `|`, `(`, `)`, `@`, white space, and `*` and `?` in a glob. Python refuses each of them in a name. A path can hold them, so stage one refuses such a path, as [A test file whose path holds a space runs, and purba @.purba/failed.q then refuses every failure](https://github.com/kalonji-tools/purba/issues/1308) decided.
- **No prototype.** No line and no word that the tester reads changes. Only the rerun changes.

| question | answer |
|---|---|
| the way | widen `is_word` by the characters that Python takes after the first of a name, `XID_Continue`, through `unicode-ident` |
| the record | one bullet in the selection record, beside [L110, "An id matches only whole parts"](https://github.com/kalonji-tools/purba/blob/8c8f152c/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L110), and rows of Context from the research. [L124](https://github.com/kalonji-tools/purba/blob/8c8f152c/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L124) says that a test of the grammar builds one crate from outside purba. That becomes two. |
| a class | [A test whose name holds a character that no id can hold runs, and purba @.purba/failed.q then refuses every failure](https://github.com/kalonji-tools/purba/issues/1323) gains one row in its done-when: a test in the class `TestA·B`, beside a failing test of `test_ok.py`. The rerun runs the test of `test_ok.py`. No test in `tests/failed_q.bats` reruns the blocked id of a class today. |
| a case | the row of [L139](https://github.com/kalonji-tools/purba/blob/8c8f152c/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L139), "how an id spells a case", gains "in the characters of an id". The fixtures design inherits the limit. pytest escapes the value of a case, and the escaped value can still hold a space and `\|`. |
| a typed ligature | out of scope. `purba 'test_lig.py::test_ﬁx'` names no test, and the error names `test_lig.py::test_fix`. purba writes the name that Python binds, so the rerun never meets it. |

### Disclosed: these come with the way

- **U+200C and U+200D.** Python 3.13 and 3.14 take them in a name, and 3.12 does not. The probe ran `isidentifier()` on 3.12.15, 3.13.13 and 3.14.10. `unicode-ident` 1.0.24 takes them, so the rerun reads them. A tester cannot see them.
- **The operators stay out.** `unicode-ident` 1.0.24 refuses each operator of a query, and takes U+094D and U+00B7.
- **`name(…)` widens too.** The name of an alias does not, because it has its own check.
- **A path.** Stage one refuses a path through `is_word`. So a folder or a file whose name holds `·` is no longer refused.
- **A crate.** `query` gains `unicode-ident`, which `Cargo.lock` already holds.

### Not established

- The line of a test in the class `TestA·B`, in the rerun, did not run.
- The count of crates that a test of the grammar builds with `unicode-ident` was not measured.
