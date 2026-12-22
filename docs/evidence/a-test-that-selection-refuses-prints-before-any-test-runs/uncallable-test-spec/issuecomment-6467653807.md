**Spec, replacing [the one marked "Not agreed"](https://github.com/kalonji-tools/purba/issues/670#issuecomment-6451719754).** [A test names its inputs by type and returns nothing](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-test-names-its-inputs-by-type-and-returns-nothing.md#decision-outcome) merged, so it now says which tests selection refuses. That adds a `return` of a value, and it moves a typed input to execution. One question was left, and the person answered it on 2026-10-28: a refused test's line prints before any test runs.

## Today and after

On the wheel from `main` at `0484ef3`:

```
 test_m.py                          TODAY (0484ef3)                          AFTER
 ─────────────────────────────────  ───────────────────────────────────────  ─────────────────────────────────────────────────────────────
 def test_d(): assert True          test_d passed                            test_a error: purba cannot run an async test yet
 async def test_a(): ...            test_a unknown: no assert ran            test_b error: the test is a generator, and purba does not iterate it
 def test_b(): yield                test_b unknown: no assert ran            test_c error: the parameter x has no type
 def test_c(x): ...                 test_c raised: TypeError: … 'x'          test_e error: the test returns a value, and purba does not read it
 def test_e():                      test_e passed                            test_d passed
     assert True                    5 tests: 2 passed, 0 failed, 1 raised,   5 tests: 1 passed, 0 failed, 0 raised, 0 unknown, 4 errors
     return False                     2 unknown, 0 errors
                                    exit 4, RuntimeWarning on stderr         exit 4, nothing on stderr
```

```
 command ──► parsing ──► selection ──┬── refused: test_a, test_b, test_c, test_e ──► reporting: each line, at once   (before any test runs)
                                     │
                                     └── handed on: test_d ──► assertion ──► dispatch ──► execution ──► reporting: its line
                                                                  ▲
                                         loads the module only when selection hands on a test
```

The same wheel, on the shapes that the new record adds or moves:

| the test | prints today |
|---|---|
| `def test(): assert True` then `return False`; the same with `return 1` under `if False:` | `passed` |
| `return`, `return None`, and `return 1` only in a nested `def` | `passed` |
| `def test(x: int)` | `raised: TypeError: … missing 1 required positional argument: 'x'` |
| `def test(*, k)`, `def test(a, /)` | `raised: TypeError: … missing 1 required … argument` |
| `async def test(x)` | `raised: TypeError: …`, and no `RuntimeWarning` |
| `def test_t(x)`, then `def test_t(): assert True` | `passed`, at the place of the first `def` |
| `def test_t(): assert True`, then `def test_t(x)` | `raised: TypeError: …` |

## Answered

| question | answer | from |
|---|---|---|
| which `def` selection judges | only a `def` with no decorator | the test-interface record, Decision Outcome |
| what it refuses | an `async def`, a `yield`, a parameter with no default and no type, and a `return` of a value. `return` and `return None` are not a value | the same, and [the round on the test interface](https://github.com/kalonji-tools/purba/issues/689) |
| a typed parameter | selection hands it on. [A test with a typed input prints raised](https://github.com/kalonji-tools/purba/issues/697) builds what execution sees | the test-interface record, Decision Outcome |
| a name defined twice | selection judges the last `def`, which import binds. The line keeps the place of the first `def`, as today | [`CONTEXT.md`'s Test](https://github.com/kalonji-tools/purba/blob/0484ef3/CONTEXT.md#test): "a function, as import binds it" |
| where a refused line prints | **before any test runs**, in source order among the refused | the person, 2026-10-28 |
| how many reasons a line names | every reason, on one line, joined with `; ` | [the error-stops record](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome): "a part names every error it finds" |
| how a refusal reaches reporting | `Report::error(&test, &error)`, where the error is any `Display`. Command already calls reporting, so the parts diagram gains no arrow | [the parts diagram](https://github.com/kalonji-tools/purba/blob/0484ef3/LANDSCAPE.md#the-parts-and-their-dependencies) |
| a module whose every test is refused | it does not load, as a module with no test does not | `modules` in [command](https://github.com/kalonji-tools/purba/blob/0484ef3/crates/command/src/lib.rs#L80-L82) |

## Spec

One pull request, with code and a new record.

**1. Selection** (`crates/selection/src/lib.rs`)

- `select(path, module) -> (Vec<TestId>, Vec<Refused>)`. Each list keeps source order, by the place of a name's first `def`.
- `Refused` holds the `TestId` and its reasons. Only selection constructs one. `Refused::test()` returns the `TestId`, and its `Display` joins the reasons with `; `.
- Selection judges only the last `def` of a name, and only when that `def` has no decorator.
- The reasons, in this order:

| the last `def` | reason |
|---|---|
| `async def`, with or without `yield` | `purba cannot run an async test yet` |
| a `def` with `yield` or `yield from` in its own body | `the test is a generator, and purba does not iterate it` |
| a `return` in its own body whose value is not the literal `None` | `the test returns a value, and purba does not read it` |
| a parameter with no default and no type, other than `*args` and `**kwargs` | `the parameter x has no type`, or `the parameters x, y have no type` |

- "Its own body" leaves out the body of a nested `def`, `lambda` and `class`.
- The search walks the body with a work list, and does not recurse. It uses ruff's `Visitor` in the shape of parsing's `Drop`: each `visit_*` pushes the node, and a loop pops and walks it. A body that nests deeper than the stack then cannot crash selection, as it crashed the drop in [A deeply nested expression crashes purba with no output, where CPython gives a MemoryError](https://github.com/kalonji-tools/purba/issues/650).

**2. Reporting** (`crates/reporting/src/lib.rs`)

- `Report::error(&test, &error)` takes any `Display` as the error, and calls the private `add` that `Report::line` calls. It adds an error to the tally, writes `<test> error: <text>` on one line, and flushes.

**3. Command** (`crates/command/src/lib.rs`)

- `run` writes the line of each refused test through `Report::error` before it hands any test to dispatch. A refused write returns `Error::Write`, as for `Report::line`.
- Assertion rewrites, and dispatch loads, a module only when selection hands on at least one of its tests.

Dispatch and execution do not change.

**4. Tests.** Each fails today for the reason shown:

| test | checks | fails today because |
|---|---|---|
| `selection/tests/select.rs`, a new case | the module above: `test_d` handed on; `test_a`, `test_b`, `test_c` and `test_e` refused, each with its reason | `select` returns one list, and refuses nothing |
| the same file, a new case | `if False: yield`, `yield from ()` and `x = yield` refused; `yield` only in a nested `def`, `lambda` or `class` handed on; `async def` with `yield` names only async | the same |
| the same file, a new case | `return False`, and `return 1` under `if False:`, refused; `return`, `return None`, and `return 1` only in a nested `def` or `class`, handed on | the same |
| the same file, a new case | `x=1`, `x: int`, `*, k: int`, `*args` and `**kwargs` handed on; `a, /` and `*, k` refused; `(x, y)` names both; `async def test(x)` names async, then `x` | the same |
| the same file, a new case | `@sync async def`, `@sync def test(x)` and `@sync def test(): return 1` handed on | the same |
| the same file, a new case | `def test_t(x)` then `def test_t()` handed on; `def test_t()` then `def test_t(x)` refused; each at the place of the first `def` | the same |
| the same file, a new case | a test whose body holds the expression of the deep-nesting issue: `select` returns | passes today, because selection reads no body. It guards the walk |
| `reporting`, a new case | `Report::error` writes `<test> error: <text>`, the count has 1 error, and the run exits 4 | there is no `Report::error` |
| `command/tests/run.rs`, a new case | the module above: the four refused lines print first, then `test_d passed`, then `5 tests: 1 passed, 0 failed, 0 raised, 0 unknown, 4 errors`, exit 4 | each test is called, in source order |
| `command/tests/run.rs`, a new case | a module whose only test is `async`, and whose body writes a file: the file is absent | assertion loads the module |
| `tests/skeleton.bats`, a new case | the module above on the installed wheel: the six lines, exit 4, and nothing on stderr | stderr holds the `RuntimeWarning`, and the lines say `unknown`, `raised` and `passed` |

The cases that call `select` today take the new return.

**5. Records.** ✋ marks a line in a Decision Outcome, which is yours to own.

**A new record, drafted:** `docs/decisions/a-test-that-selection-refuses-prints-its-line-before-any-test-runs.md`

> # A test that selection refuses prints its line before any test runs
>
> ## Context and Problem Statement
>
> [A test names its inputs by type and returns nothing](a-test-names-its-inputs-by-type-and-returns-nothing.md#decision-outcome) says which tests selection refuses.
> [A tester runs purba on one module, and reads one line for each test](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) prints each line as its test ends, and a refused test never runs.
>
> | fact | source |
> |---|---|
> | `async def test_a` prints `unknown: no assert ran` and a `RuntimeWarning`, and `def test_c(x)` prints `raised: TypeError: …` | this issue's spec, on the wheel from `main` at `0484ef3` |
> | reporting writes each line as dispatch hands it the test | [reporting writes each line as dispatch hands it the test](reporting-writes-each-line-as-dispatch-hands-it-the-test.md#decision-outcome) |
>
> ## Considered Options
>
> - **Each refused line prints at its place among the lines of the tests that run.** Rejected. A test above it that hangs or ends the process hides it.
> - **Each refused line prints before any test runs.** Chosen. Selection sees each refusal before the run starts.
>
> ## Decision Outcome
>
> **Reach:** `crates/**` `tests/**` `/LANDSCAPE.md`
>
> ✋ **A test that selection refuses prints its line before any test runs.** The refused lines keep source order, and the lines of the tests that run follow them.
>
> - ✋ **Selection judges the last `def` of a name, which import binds.** The line keeps the place of the first `def`, as for a test that runs.
> - ✋ **A refused line names every reason that selection sees.** A part names every error it finds, as [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) says.
> - ✋ **A module whose every test selection refuses does not load.**
>
> **Downside:**
>
> - **The lines do not follow the order of the file.** A refused test prints above a test that comes before it.
> - **A module whose every test selection refuses never loads.** An error in its body does not show.
> - **Selection does not see a statement other than `def` that binds the name after its last `def`.** It judges the `def`, and execution calls what import bound.
> - **In a module that does not parse, selection judges the tree that ruff recovered.** [Does parsing ever hand a later part a tree that ruff recovered?](https://github.com/kalonji-tools/purba/issues/675) asks whether that can happen.
>
> ## Confirmation
>
> `mise run test:rust` checks which tests selection refuses, and that command writes their lines before any test runs.
> `mise run test:wheel` checks the lines and the exit code on the installed `purba`.
> [A test names its inputs by type and returns nothing](a-test-names-its-inputs-by-type-and-returns-nothing.md#decision-outcome) says why selection refuses each test.

| file | line | | after |
|---|---|---|---|
| [the tester record](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L41) | 41, "A run prints each test's line to stdout as the test ends, in source order, and the count once the run ends." | ✋ | "**A run prints the line of each test that selection refuses, then each other test's line as the test ends, and then the count.** Each group of lines keeps source order." |
| the same | after 73, Confirmation | | "[A test that selection refuses prints its line before any test runs](…) says when a refused test's line prints." |
| [the test-interface record](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-test-names-its-inputs-by-type-and-returns-nothing.md?plain=1#L62-L63) | 62, "No command checks this record yet." and 63, this issue "builds what selection refuses" | | "`mise run test:rust` checks each test that selection refuses. No command checks the rest of this record." and "[A test that selection refuses prints its line before any test runs](…) says when its line prints." |
| [the kinds record](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L77) | 77, "No command checks this record." | | "`mise run test:rust` checks each test that selection refuses. No command checks the rest of this record." |
| [the error-stops record](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md?plain=1#L53-L55) | 53 to 55, Confirmation: this issue and [A file that does not parse shows when assertion loads it, and not when parsing reads it](https://github.com/kalonji-tools/purba/issues/671) "build some of it" | | a new line before 54, "`mise run test:rust` checks that a test that selection refuses stops only itself." Line 55 names #671 alone: "builds some of it" |
| [the landscape](https://github.com/kalonji-tools/purba/blob/0484ef3/LANDSCAPE.md?plain=1#L104-L105) | the sequence, between 104 and 105 | | `opt each test that selection refuses`, `command ->> reporting: the test, and why selection refuses it`, `reporting ->> tester: its line`, `end` |

**6. This issue's body**, before the first commit:

- **Task:** "Selection names each test that purba cannot call as a project error for that test alone." stays.
- **Done when** gains `test_e`, a test that runs an assert and returns `False`, and the count of four refused tests.
- **Out of scope** gains: "A typed parameter that fixtures cannot build. Execution sees it, in [A test with a typed input prints raised](https://github.com/kalonji-tools/purba/issues/697)."
- The title stays, because two records cite this issue by it.

✋ **This widens the issue.** The `return` refusal was not in its body. The test-interface record gives it to this issue in its Confirmation, so the spec takes it here, and files nothing new.

**Not in this spec.** A `yield` in the decorator or the default of a nested `def` belongs to the test, and the walk skips it. CPython accepts it, and the test then prints `unknown`, as today.

Assisted-by: Claude:claude-opus-5-5
