## Candidates

The grilling of 2026-12-04 agreed on the answers below. Each is a candidate, not a decision. A prototype checks that each can be built, and then [a blind rating](https://github.com/kalonji-tools/purba/blob/fd088f24/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) scores the forms before the person decides.

```python
def stocked(books: tuple[str, ...] = ()) -> Library: ...         # a tunable parameter has a default
def cat(library: Library = use(stocked)) -> Member: ...

def test_lend(member: Member = use(cat), library: Library = use(stocked)) -> None: ...

sq   = case(test_copy, db=use(pg_db))                              # PICK
few  = case(test_lend, library=use(stocked, books=("Dune",)))      # TUNE, for the whole case
deep = case(test_lend, member=use(cat, library=use(stocked, books=("Dune",))))  # TUNE, nested
```

1. **PICK.** A case picks a fixture with `use` on the case line: `case(test_copy, db=use(pg_db))`. A value built by hand (`db=pg_db()`) does not build the fixture's own inputs, and a name (`db="pg_db"`) is not type-checked.
2. **TUNE.** A case sets an input of a fixture with arguments to `use`: `use(stocked, books=("Dune",))`. A lambda (`use(lambda: stocked(books=…))`) skips the fixture's own `use(…)` inputs. `use` then needs a `ParamSpec`, and the factory rule widens beyond `use(…)` defaults.
3. **The line of #966 is overruled, but only in part.** "No cell of a case flows into a fixture" now holds only for a stock: a case may set an input of a plain fixture, never of a stock, because the state of a stock comes from acts.
4. **FAN OUT is refused at import.** `case(stocked, …)` names a fixture, and purba refuses it with a hint to TUNE. A test is a function named `test…` ([the 1015 form](https://github.com/kalonji-tools/purba/blob/107b09a6/prototypes/1015-form/FORM.md?plain=1#L9)).
5. **A tuned value holds for the whole case.** Each `use(stocked)` in the case gets the tuned value, so the test and `cat` share one library.
6. **A case reaches a deeper fixture by nesting `use`:** `member=use(cat, library=use(stocked, books=…))`. A list of tuned factories (`tune=[use(stocked, books=…)]`) hides the path. The rating scores it as a rival.
7. **A tunable parameter has a default,** so a bare `use(stocked)` always works.
8. **Two values for one factory in a case are refused at import,** and the refusal names both lines. A bare `use(stocked)` default in a signature is no clash.
9. **A tuned value may be any expression.** The literal rule stays for an input that a check uses as an expected value.
10. **PICK swaps only its own key.** A fixture that has its own `use(sqlite_db)` keeps it. Nesting swaps it, and purba never matches a fixture by type.
11. **Two fixtures of one type in a case get no warning,** because `test_copy(src=use(sqlite_db), dst=use(pg_db))` needs both.
12. **The rating covers the forms a tester writes and the forms a tester reads:** PICK, TUNE and nesting, and the refusals of 4 and 8.
13. **The rating scores nesting (A) against a list of tuned factories (B),** with pytest and oxitest.

## What comes next

- A prototype checks that each candidate can be built and type-checked.
- A blind rating scores the forms. It is blocked by the prototype, and it blocks this issue.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
