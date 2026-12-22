## Resolved

**A test that expects a raise names more than its type: a `match=`, or a check of `caught.value`. purba refuses a `raises` or a `warns` that checks the type alone as `type-alone`, and a `try` whose `except` only passes with it.**
A `match=` is a string literal, and purba searches the message for it as a regular expression, as pytest does.

```text
 with raises(Closed):                 with raises(Closed, match="is closed"):    with raises(Closed) as caught:
     lend("Dune")                         lend("Dune")                               lend("Dune")
                                                                                 assert str(caught.value) == "the library is closed"

 project error [type-alone]           passed                                     passed
   line 3 expects Closed by its type alone
```

The screens are predicted: `raises` is not on purba's public surface yet.

### Decide

1. **A `raises` or a `warns` that checks the type alone is refused as `type-alone`.** It passes with a `match=`, or when a check reads `caught.value`. Any check of `caught.value` counts, also one of an attribute such as `caught.value.__cause__`. A check that reads `caught` alone, such as `assert caught is not None`, does not.
2. **A `match=` is a string literal in the test, and purba searches the message for it as a regular expression, as pytest does.** A part of the message is enough. A computed pattern is refused, like [any computed expected value](https://github.com/kalonji-tools/purba/issues/1015#issuecomment-6913308708). A pattern that matches the empty message, such as `""` or `".*"`, is refused, since it matches every message.
3. **`type-alone` is in the practice tier of [What is the syntax of a departure, and what is the name of each strict check?](https://github.com/kalonji-tools/purba/issues/1014#issuecomment-6910701712).** A suppression with a reason turns it into a warning, and the test runs.
4. **A `try` of one statement whose `except SomeError:` holds only `pass` is refused as `type-alone`.** Its line names `except SomeError as e:` and a check of `str(e)`, because `raises` is not on the public surface yet.
5. **The rule for `raises` and `warns` is built when `raises` joins the public surface,** as `skip_if` is. The refusal of a `try` whose `except` only passes is built now.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| what a test names beside the type | the type alone; a `match=` always; a `match=` for a broad type only; a `match=` or a check of `caught.value` | a `match=` or a check of `caught.value` | the issue: NumPy's guide, ruff's `PT011` and [ruff#5157](https://github.com/astral-sh/ruff/issues/5157); [the 1015 form](https://github.com/kalonji-tools/purba/blob/107b09a66bcdc7a4a8cba9cdd421beb96608e287/prototypes/1015-form/FORM.md?plain=1#L93); the person: "intuition is telling me that raises should always match" |
| a regular expression in `match=` | plain text, and a regular expression | a literal, searched as a regular expression | the person: "why regex is not a choice?" |

The type alone let 12 of 166 tests pass on another raise of the same type, and a `match=` of the first message would have failed each of them.
A `match=` always gains no failure over a check of `caught.value`: that group let 1 of 65 tests pass, and a `match=` would not have failed it either, since the second raise had the same message.
A `match=` always would also refuse an exact check, `str(caught.value) == "…"`, which is stronger than a search.
A broad type only would leave `Closed` unchecked, though 183 of 259 expected raises by type alone have two or more `raise` statements of that type in the project's own code.

### Measured

[A prototype](https://github.com/kalonji-tools/purba/tree/7048e8c82ee75e7dcfbe2e0b8111e80869451f1c/prototypes/1021-raise-message) read the expected raises and warnings of the 9 pinned suites with `ast`, and ran a mutation of each one that a passing test reaches.

[`py5.txt`](https://github.com/kalonji-tools/purba/blob/7048e8c82ee75e7dcfbe2e0b8111e80869451f1c/prototypes/1021-raise-message/runs/py5.txt) counts each `with` of a raise or a warning in a `def test*`:

| | all | a `match=` | a check of `caught.value` | the type alone | `as caught`, read by no check |
|---|--:|--:|--:|--:|--:|
| raises | 529 | 188 | 78 | 259 | 4 |
| warns | 55 | 26 | 0 | 24 | 5 |

Of the 188 `match=`, 172 are a string literal. Of the 82 that bind `as caught`, 72 read the message ([`py5b.txt`](https://github.com/kalonji-tools/purba/blob/7048e8c82ee75e7dcfbe2e0b8111e80869451f1c/prototypes/1021-raise-message/runs/py5b.txt)). Of the 170 literal patterns that the baseline run reached, 94 match the whole message and 76 a part of it ([`fullmatch.txt`](https://github.com/kalonji-tools/purba/blob/7048e8c82ee75e7dcfbe2e0b8111e80869451f1c/prototypes/1021-raise-message/runs/fullmatch.txt)). None matches the empty message.

The mutation run replaced the `raise` that each expected raise caught with `pass`, and ran that test alone, 362 times in 7 suites ([`summary.txt`](https://github.com/kalonji-tools/purba/blob/7048e8c82ee75e7dcfbe2e0b8111e80869451f1c/prototypes/1021-raise-message/mutation/runs/summary.txt)). A test that still passed caught another exception:

| group | mutants | the test still passed |
|---|--:|--:|
| the type alone | 166 | 12 |
| a `match=` | 131 | 1 |
| a check of `caught.value` | 65 | 1 |

In 6 of the 12, another `raise` of the project fired, and in 6 Python raised the same type itself, such as `int()` of `b' '`.
In dateutil, `test_iso_raises[201-ValueError]` expected "ISO string too short" and passed on "Expected 4 digits, got '201'" ([`survivors.json`](https://github.com/kalonji-tools/purba/blob/7048e8c82ee75e7dcfbe2e0b8111e80869451f1c/prototypes/1021-raise-message/mutation/runs/survivors.json)).

No study that a search found counts how often a test that checks the type alone passes on another raise, or how often a message changes. [A study of 148,063 exceptional tests in Java](https://dvmarcilio.github.io/papers/msr2021.pdf) found that 15% check the message. In [CPython gh-137463](https://github.com/python/cpython/issues/137463), `assertRaises(TypeError, C, name)` passed on an error of the arguments.

### What it leaves

- **A `try` whose `except` records only that it ran,** such as `seen.append(1)`, still checks the type alone, and syntax does not see it.
- **A pattern that matches a little of a message,** such as `"a"`, passes.
- **`raises` catches a subclass.** The one `match=` that passed on another raise caught a `ModuleNotFoundError` for an `ImportError`, and its pattern `tzdata` was part of the second message.
- **The form `raises(SomeError, fn, *args)`** is part of the form of `raises`, so the map's Out of scope section holds it. The pinned suites hold 76.
- **The issue this answer opens:** [Refuse a try whose except only passes, since it expects a raise by its type alone](https://github.com/kalonji-tools/purba/issues/1034) refuses a `try` whose `except` only passes, after [Report a private name, admit three more shapes of a check and a try of one statement, guard the warning filters and the alarm, and free a callback](https://github.com/kalonji-tools/purba/issues/1022) and [Name each refusal by its strict check, and suppress a check above a test or a module with a reason](https://github.com/kalonji-tools/purba/issues/1026). [May a test module import another test framework, such as pytest?](https://github.com/kalonji-tools/purba/issues/1030) asks whether a test may use pytest's `raises`.

Assisted-by: Claude:claude-opus-5-5
