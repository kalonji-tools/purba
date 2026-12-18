"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "main" that the person picked in the rating of the undo line with the
suggestion: ../../rating-1575/forms/main/.

Both versions keep Python's default warning filters for the run, and show a warning that the test
does not expect as a note under its case, which keeps its outcome. A `catch_warnings(record=True)`
with no filter of its own passes the guard of the hooks. A `try` of one path expects a raise.

"pieces" holds `raises` and `warns`: one type, `match=` by keyword alone, a `with` of its own around
one statement, and each ends the act. `caught.value` holds the exception, or the first warning that
matched; each warning that matched is the expected one. A `warns` may hold a `raises`; a `raises`
that holds a `warns` is refused. A `match=` that matches every message checks the type alone. Each
failure line takes the words of the `try` of one path. Called by hand, each raises `AssertionError`.

"main" holds neither piece. A test expects a warning by `warnings.catch_warnings(record=True)`.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1575/forms/main"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:60]!r}"
    return text.replace(old, new)


def span(text: str, start: str, end: str, new: str) -> str:
    """Replace from `start` up to, not into, `end`."""
    assert text.count(start) == 1, f"moved: {start[:60]!r}"
    i = text.index(start)
    j = text.index(end, i)
    return text[:i] + new + text[j:]


# ── both versions ────────────────────────────

WRAPPER = '            warnings.simplefilter("always")\n            guard.start()\n'
STRAY = '''        for w in seen:
            emit(
                run.fd,
                check="warning",
                line=0,
                status="fail",
                why=f"a warning that the test does not expect: {w.category.__name__}: {w.message}",
                trace=[f"at {rel(w.filename)}:{w.lineno}"],
            )
'''
STRAY_NOTE = '''        for w in seen:  # as `main`: the warning shows, and the case keeps its outcome
            emit(
                run.fd,
                check="note",
                line=0,
                status="note",
                why=f"{rel(w.filename)}:{w.lineno}: {w.category.__name__}: {w.message}",
            )
'''

TRY_RULE = (
    "- **A `try` is for code that must run inside an `except`, such as `logger.exception`.** It holds "
    "one statement and one `except SomeError:`, with no `else` and no `finally`; it counts as one path.\n"
)
TRY_RULE_NEW = (
    "- **A `try` of one path expects a raise.** It holds one statement and one `except SomeError:` "
    "(`as e` allowed), with no `else` and no `finally`; it counts as one path.\n"
)
TRY_EXAMPLE = '''  ```python
  try:
      _ = 1 / 0
  except ZeroDivisionError:
      logger.exception("Error!")       # runs while the exception is live
  assert sink.lines()[0] == "Error!"
  ```
'''
TRY_EXAMPLE_NEW = '''  ```python
  got = None
  try:
      lend(shelf, "Dune")
  except Closed as e:
      got = str(e)
  assert got == "the library is closed"
  ```
'''
HOOK_RULES = (
    "- A warning that the test does not expect fails the case, and so does an error that no code "
    "sees (in a thread, or in a finaliser). To expect a warning, use `warns`.\n"
    "- **The act may not replace a hook that the runner sees a fault through:** `threading.excepthook`, "
    "`sys.unraisablehook`, the warning filters (`warnings.simplefilter`, `catch_warnings`, …)"
)
HOOK_RULES_NEW = (
    "- An error that no code sees (in a thread, or in a finaliser) fails the case.\n"
    "- **The run keeps Python's default warning filters,** so a `DeprecationWarning` that the code "
    "under test gives does not show. A warning that the test does not expect shows as a note under "
    "its case, and the case keeps its outcome.\n"
    "- **The act may not replace a hook that the runner sees a fault through:** `threading.excepthook`, "
    "`sys.unraisablehook`, the warning filters (`warnings.simplefilter`, `filterwarnings`, a "
    "`catch_warnings` with a filter of its own, …)"
)

PIECES_BLOCK = '''- **Two `with` blocks of the form each wrap one statement, and each takes a `with` of its own:**
  - `with raises(SomeError, match=r"…") as caught:` expects a raise. The checks may read `caught.value`, the exception.

    ```python
    with raises(NotOnShelf, match="Dune") as caught:
        library.lend(member, "Dune")
    assert str(caught.value) == "'Dune' is not on the shelf"
    ```

  - `with warns(SomeWarning, match=r"…") as caught:` expects a warning. Inside it, every category of warning shows, a `DeprecationWarning` too. Each warning that matched is the expected one, and `caught.value` is the first.
  - **Each takes one type, and `match=` by keyword alone.**
  - **Each ends the act:** a line of the act that runs after it is refused.
  - **A `warns` may hold a `raises`,** for a call that warns and then raises. A `raises` that holds a `warns` is refused.
  - **A raise or a warning is not checked by its type alone.** Give `match=`, or bind `as caught` and check `caught.value`; `with raises(Closed):` alone is refused, and so is a `match=` that matches every message, such as `""` or `".*"`.
  - Called by hand, outside the runner, each raises `AssertionError` with the line that the runner prints.

'''
MAIN_BLOCK = '''- **A test expects a warning by `with warnings.catch_warnings(record=True) as seen:`,** with no filter of its own. The checks read `seen`, the list of each warning that the statements inside it gave and the run's filters show.

    ```python
    with warnings.catch_warnings(record=True) as seen:
        shout()
    assert str(seen[0].message) == "loud"
    ```

'''

# ── "pieces" ────────────────────────────

PIECES_KIT = '''def _want(kind: type[BaseException], match: str | None) -> str:
    return f"{kind.__name__}" + (f" matching {match!r}" if match is not None else "")


def _line() -> int:
    """The line of the `with` that entered the piece: the caller of `contextmanager.__enter__`."""
    return sys._getframe(3).f_lineno


@contextmanager
def raises(kind: type[E], /, *, match: str | None = None) -> Generator[Caught[E]]:
    """Expect the one statement inside to raise `kind`, with a message that `re.search(match, …)`
    finds. It ends the act."""
    line, want = _line(), _want(kind, match)
    caught: Caught[E] = Caught()
    try:
        yield caught
    except kind as error:
        if match is not None and not re.search(match, str(error)):
            raise Missed(
                "raises", f"the `raises` at line {line} expects {want}, and it raised {str(error)!r}"
            ) from None
        caught._value = error
        SEEN.append(f"raises {type(error).__name__}: {error}")
        RAISED[0] = "raise"  # a line of the act that runs after this is seen by the runner
        return
    raise Missed(
        "raises", f"the `raises` at line {line} expects {want}, and the statement did not raise it"
    )


@contextmanager
def warns(kind: type[W], /, *, match: str | None = None) -> Generator[Caught[W]]:
    """Expect the one statement inside to warn `kind`, with a message that `re.search(match, …)`
    finds. Inside it, every category shows. Each warning that matched is the expected one; any
    other goes on to the run. It ends the act."""
    line, want = _line(), _want(kind, match)
    caught: Caught[W] = Caught()
    OWNED[0] += 1
    catcher = warnings.catch_warnings(record=True)
    seen = catcher.__enter__()
    warnings.simplefilter("always")
    OWNED[0] -= 1
    try:
        yield caught
    finally:
        OWNED[0] += 1
        catcher.__exit__(None, None, None)
        OWNED[0] -= 1
    assert seen is not None
    of_kind = [w for w in seen if issubclass(w.category, kind)]
    hits = [w for w in of_kind if match is None or re.search(match, str(w.message))]
    for w in seen:
        if w not in hits:
            warnings.warn_explicit(w.message, w.category, w.filename, w.lineno)
    if not hits:
        said = ", ".join(repr(str(w.message)) for w in of_kind)
        raise Missed(
            "warns",
            f"the `warns` at line {line} expects {want}, and "
            + (f"it warned {said}" if said else "the statement did not warn it"),
        )
    caught._value = cast(W, hits[0].message)
    SEEN.append(f"warns {hits[0].category.__name__}: {hits[0].message}")
    RAISED[0] = "warning"


'''
MISSED = "class Missed(BaseException):\n"
RAISED_LINE = "RAISED = [False]  # True once `raises` caught what it expects\n"
SPANS = (
    '    if kind == "raises":  # a line of the act that runs after it is seen while the case runs\n'
    "        shape.raises_spans.append((stmt.lineno, stmt.end_lineno or stmt.lineno))\n"
)
SPANS_NEW = (
    "    # a line of the act that runs after it is seen while the case runs\n"
    "    shape.raises_spans.append((stmt.lineno, stmt.end_lineno or stmt.lineno))\n"
)
MATCH = '''    match = call.args[1] if len(call.args) > 1 else next(
        (k.value for k in call.keywords if k.arg == "match"), None
    )
    if match is None or (isinstance(match, ast.Constant) and match.value is None):
'''
MATCH_NEW = '''    if len(call.args) != 1 or isinstance(call.args[0], ast.Tuple):
        shape.faults.append(
            f"line {stmt.lineno}: `{kind}(…)` takes one type, and `match=` by keyword alone"
        )
    match = call.args[1] if len(call.args) > 1 else next(
        (k.value for k in call.keywords if k.arg == "match"), None
    )
    every = (  # shortcut: three messages stand for every message; a real build reads the pattern
        isinstance(match, ast.Constant)
        and isinstance(match.value, str)
        and all(re.search(match.value, s) for s in ("", "x", "two\\nlines"))
    )
    if every or match is None or (isinstance(match, ast.Constant) and match.value is None):
'''
INNER = '''    shape.expects.append(ast.unparse(call))
    for inner in stmt.body:
        shape.faults += logic_in(inner)
'''
INNER_NEW = '''    shape.expects.append(ast.unparse(call))
    held = stmt.body[0] if len(stmt.body) == 1 and isinstance(stmt.body[0], ast.With) else None
    held_kind = expecter(held.items[0]) if held is not None and len(held.items) == 1 else None
    if kind == "raises" and held_kind == "warns":
        shape.faults.append(
            f"line {stmt.lineno}: a `raises` holds a `warns`; put the `warns` outside, around "
            "the `raises`"
        )
    elif held is not None and held_kind is not None:
        read_with(held, shape, src, walk)
    else:
        for inner in stmt.body:
            shape.faults += logic_in(inner)
'''
AFTER = (
    '                f"line {line} ran after the expected raise: `with raises(…):` ends the act, "\n'
    '                "since after a raise the act has nothing left to run"\n'
)
AFTER_NEW = (
    '                f"line {line} ran after the expected {RAISED[0]}: `with raises(…):` and "\n'
    '                "`with warns(…):` each end the act"\n'
)

# ── "main" ────────────────────────────

NO_CHECK = (
    '                    why="no check ran: end the test with `assert reading == expected`, or expect a "\n'
    '                    "raise with `with raises(…):`",\n'
)
NO_CHECK_MAIN = (
    '                    why="no check ran: end the test with `assert reading == expected`, or expect a "\n'
    '                    "raise with a `try` of one path",\n'
)

common_run = once(once(RUN, WRAPPER, "            guard.start()\n"), STRAY, STRAY_NOTE)
common_rules = once(once(once(RULES, TRY_RULE, TRY_RULE_NEW), TRY_EXAMPLE, TRY_EXAMPLE_NEW), HOOK_RULES, HOOK_RULES_NEW)
BLOCK_START, BLOCK_END = "- **Two `with` blocks of the form", "## Cases"

pieces_run = once(once(once(once(common_run, SPANS, SPANS_NEW), MATCH, MATCH_NEW), INNER, INNER_NEW), AFTER, AFTER_NEW)
pieces_cases = span(CASES, "def _want(", "# ── fixtures and stocks", PIECES_KIT)
pieces_cases = once(pieces_cases, MISSED, "class Missed(AssertionError):\n")
pieces_cases = once(pieces_cases, RAISED_LINE, 'RAISED: list[str | bool] = [False]  # "raise" or "warning" once a piece caught what it expects\n')
pieces_rules = span(common_rules, BLOCK_START, BLOCK_END, PIECES_BLOCK)
pieces_rules = once(pieces_rules, "a `raises` or `warns` that checks the type alone,", "a `raises` or `warns` that checks the type alone, that takes more than one type or a `match=` by position, or a `raises` that holds a `warns`,")
pieces_rules = once(pieces_rules, "a line after an expected raise,", "a line after an expected raise or warning,")

main_run = once(common_run, NO_CHECK, NO_CHECK_MAIN)
main_cases = span(CASES, "class Caught(", "# ── fixtures and stocks", "")
main_cases = once(main_cases, "`case`, `raises`, `warns`, `use`", "`case`, `use`")
main_rules = span(common_rules, BLOCK_START, BLOCK_END, MAIN_BLOCK)
main_rules = once(main_rules, "`case`, `raises`, `warns`, `use`", "`case`, `use`")
main_rules = once(main_rules, " a `raises` or `warns` that checks the type alone,", "")
main_rules = once(main_rules, " a line after an expected raise,", "")

for name, (run, cases, rules) in {
    "pieces": (pieces_run, pieces_cases, pieces_rules),
    "main": (main_run, main_cases, main_rules),
}.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(rules)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(cases)
