## Resolved

**A test checks each item with Python's own `all()` and `any()`, a check never reads an iterator that the act made, and a raise names the frame it came from.**
`all()` and `any()` of one check are checks, and a failure names each item that breaks the check, with its index and its reading. An iterator that the check makes itself, as a call, is read once and passes. A blind rating against pytest and oxitest found the failure screen the clearest of the three and the form the hardest to write.

```text
 A CHECK OF AN ITERABLE                                   DECIDED
 assert all(x > 0 for x in xs)                            ✓ a check; a failure names each item
     2 of 5 items break  x > 0
       [2]  -3
       [3]  0
 assert any(p.startswith("/opt") for p in paths)          ✓ a check; a failure lists every item
 assert all(x > 0 for x in xs if x)  · two for · [..]     ! refused: one `for`, no `if`
 assert all(x > 0 for x in [])                            ! refused: it checks no item
 it = iter(rows) … assert list(it) == [1, 2]              ! line 7 reads it, an iterator that one reading empties
 assert all(… for w in sliding_window(2, rows))           ✓ the check makes its iterator, and reads it once
 buf = io.StringIO() … assert buf.getvalue() == "hi"      ✓ a file keeps the rules of a file
 items = list(gen())   ← gen raises                       raised inside the generator gen() at lazy.py:4
```

### Decide

1. **`assert all(<check> for <target> in <reading>)` is a check.** The generator has one `for` and no `if`, and `<check>` is one of the shapes of a check: one comparison, `not x`, `isinstance`, `startswith` or `endswith`. The expected side of `<check>` keeps the rule of an expected value. Called by hand, a test runs Python's own `all()`.
2. **A failed `all()` names each item that breaks it,** with its index, the item, and the check's reading of the item when the reading is not the item itself. A count of the items that break it comes first, and each value is shown whole, as [A failed expectation shows its reading](https://github.com/kalonji-tools/purba/issues/1024) shows one.
3. **`assert any(…)` is a check of the same shape.** A failure lists every item, with its reading.
4. **An `all()` whose reading is empty is refused,** because it checks no item. An empty `any()` fails, as Python's `any()` does.
5. **A check never reads an iterator that the act made.** When a name that a check reads, or the reading of its `all()` or `any()`, holds an iterator that one reading empties, the case is refused at that check, even when no other check reads it. The line names the tester's words and says "an iterator", never the type that the code under test returns. An iterator that the check makes itself, as a call, is read once and is not refused, as `assert list(gen()) == [1, 2]` is not.
6. **A file or a `StringIO` is no iterator under this rule.** The rule of an open file and the rule that each check after the first is also read alone already catch a check that reads one, and `buf.getvalue()` reads nothing.
7. **A raise in the act or in a check names the frame it came from,** below the line of the test: `raised inside the generator gen() at lazy.py:4`, or `raised in parse() at lazy.py:9`. A raise on the test's own line adds nothing.

### Measured

[The prototype](https://github.com/kalonji-tools/purba/tree/0c35510103532199196836b682ea1d36bbf0fecd/prototypes/1025-form) holds each run.

| what | result |
|---|---|
| `main` at 680e274 | `assert all(…)` is refused as not one comparison; an iterator read by two checks is refused as readings that differ, with no cause; a raise in the act prints `raised: ValueError: boom`, with no line |
| the checks of an iterable in the 4,436 tests of the pinned suites | 11 `assert all(…)`, 8 of them `isinstance`; 3 `assert any(…)`; none with an `if` |
| a check that reads a name bound to an iterator or a file, in the same tests | 5 tests read an iterator, 19 a file or a `StringIO`, by a matcher that sees only a name the test binds by a call |
| `all()` rewritten as a call with a lambda | holds for a comparison, `is`, `isinstance`, a tuple target and a nested comprehension, which broke pytest's rewrite of `all()` in 4.6.0 |
| a blind rating of twelve toolz tests, three raters | pytest 4.42, oxitest 4.12, the form 3.18; the form came last for each rater, and first on clarity (4.33) |
| the minimum test of the rating, a check of each window of `sliding_window(…)` | each rater's one-line try was refused by the rule of an iterator, in its first shape; a narrower rule, which the rated form did not hold, passes it and still refuses a bound iterator |

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| a check of each item | `all()` refused as not one comparison (`main`); a list of the items that break the rule (`main`, after #1024); a utility for iterables; `all()` and `any()` as checks | `all()` and `any()`: Python's own names, and they hold every shape of a check, where 8 of 11 in the corpus use `isinstance` | the code of `main`, and the person's request for a utility on [the issue of no literal](https://github.com/kalonji-tools/purba/issues/1016#issuecomment-6913962314) |
| an iterator read by a check | refused when two readings differ (`main`); refused at its first reading | refused at its first reading, with its cause | the code of `main` |
| an iterator that the check makes itself | refused (the rated form); read once | read once | the blind rating: each rater's one-line try was refused |
| a file or a `StringIO` | refused as an iterator (the rated form); left to the rules of a file | left to the rules of a file | the prototype's run, and 19 tests against 5 in the corpus |
| an empty `all()` | holds (Python, and the rated form); refused | refused | the prototype's run: `0 of 0 items hold` passed |
| a raise in the act | the type and the message (`main`); with the frame it came from | with the frame | the code of `main` |

### What it leaves

- **Items in any order that can be neither hashed nor sorted** still need a stand-in, such as `sorted(map(repr, it))`. This issue did not weigh a check for them.
- **`all(t is ZeroDivisionError for t in ts)` is refused,** as `assert t is ZeroDivisionError` is: a class is not an expected value. One `all()` of the corpus writes it; `isinstance` is the way out.
- **An iterator that a check makes itself runs the code under test inside the check.** A raise there fails the case and names its frame; it is not refused.
- **The rating counted the rules of earlier issues against the form:** a computed expected value, a check before an expected raise, and each raise in a test of its own. [The benchmark](https://github.com/kalonji-tools/purba/blob/0c35510103532199196836b682ea1d36bbf0fecd/prototypes/1025-form/benchmark/README.md) lists them, with four faults of the prototype's runner.
- [Check each item with all() and any(), refuse a check that reads an iterator the act made, and name the frame of a raise](https://github.com/kalonji-tools/purba/issues/1037) builds it.

Assisted-by: Claude:claude-opus-5-5
