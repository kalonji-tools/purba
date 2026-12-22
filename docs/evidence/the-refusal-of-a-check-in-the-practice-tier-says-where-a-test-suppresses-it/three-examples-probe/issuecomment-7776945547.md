## Probe 1: no record shows the test of three examples, and no file prints the words

Head `305b1aaf`, the base of this pull request.

```console
$ git grep -n -E 'def (test_join|test_format|test_login_required)\b' 305b1aaf -- docs
305b1aaf:docs/decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md:49:def test_format() -> None: ...
305b1aaf:docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md:61:def test_join(url: Url = use(Server), users: Url = use(Users)) -> None: ...
$ git grep -n 'can suppress it' 305b1aaf -- crates tests; echo "exit $?"
exit 1
```

- **The `test_format` at L49 takes no input.** The `test_format` of [the example of a test with cases](https://github.com/kalonji-tools/purba/blob/305b1aaf/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md?plain=1#L61) keeps the default `= use(writer)`, so it is another test.
- **The `test_join` at L61 sets no `size`.** The `test_join` of [the example of a case that picks a fixture](https://github.com/kalonji-tools/purba/blob/305b1aaf/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L107) refuses `use(Users, …) sets size`, so it is another test.
- **No record shows `test_login_required`.**
- **No file under `crates/` or `tests/` holds the words `can suppress it`.** That no wheel prints the line is a judgement from this grep.

Assisted-by: Claude:claude-opus-5-5
