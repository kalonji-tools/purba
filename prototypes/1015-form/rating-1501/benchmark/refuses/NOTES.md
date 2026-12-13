# Notes: the dogpile.cache port

## Where the port differs

1. **Each class is a case** of `test_backend_set_get_value` and `test_backend_delete`: 8 cases for 8 pytest items. A test is a plain function (line 9).
2. **`DBMBackendTest` has two tests of its own** under `@skip_if(not has_fcntl, …)`, with copied bodies: a `case(…)` under an `if` is refused (lines 115-116). Without fcntl, pytest never collects them; the form reports them skipped.
3. **`setup_class` runs at import**, once per class, in a temp dir of its own; its `ImportError` skip becomes `@skip_if` (line 117). One test holds three classes, so their conditions join with `and`.
4. **The file goes in the case's temp dir** (line 197). The original's relative name gave `the case made or changed test_51122160.db.db, which is kept`. The cases no longer share one file.
5. **`teardown_method` is the undo of a `with`** around the body, so it runs after the check. Its `if self._region_inst:` was refused (line 47): `the branch at …:58 (teardown_method, …) went one way`.
6. **`eq_` became `assert … ==`** (lines 22, 41).
7. **`== NO_VALUE` became `isinstance(…, NoValue)`**: an expected value is a literal (line 29). `NO_VALUE` is the only member of the enum `NoValue`.
8. **The module `teardown()` is dropped.** pytest 9 runs `teardown_module`, not `teardown`, so the original never runs it and leaves its `.db.db` and `.rw.lock` behind.

## Rules missing, wrong or unclear

- **Line 210 refuses every `yield` and every decorator but `@skip`/`@skip_if`.** Line 55 watches a `@contextmanager` of the module, and the runner took mine silently.
- **The `NO_VALUE` refusal says "or take it as an input of the case".** That is refused too: `gives expected=…, an expected value, which computes NO_VALUE`. A sentinel cannot be expected by `==` or `is`.
- **`cases.py` lists `before`; FORM.md does not**, and line 210 would refuse it. `@before(reset)` ran and passed.
- **Line 10 ends the act at the first check**, but a `with` undo after the check obeys the one-path rule (item 5). No rule names a `with` as the port of a teardown.
- **A condition is per test, never per case**, so a class condition costs a copied body or a joined condition.

## Surprises

- `⚠ line 118 reads the private name _backend` prints under each case, not once per test.
- The count line omits `skipped` when it is 0; line 223 always shows it.
