"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "pieces" of the rating of `raises` and `warns`, which `main` took:
../../rating-1616/forms/pieces/.

Both versions record each warning that a case's process gives, from the build of its inputs to the
end of its act, with the line of the test that led to it.

"main" keeps Python's default warning filters, as `main` does. Python's own lines of each warning
print on stderr, above the lines of its case, and the case keeps its outcome.

"unexpected-warning" shows every category. A warning that the test does not expect is a project
error of its case, `[unexpected-warning]`, that names each distinct warning, joined by `; `: the
line of the test that led to it, and the place that warned. The check is of the practice tier, so a
suppression with a reason lets the case run. A raise that ends the act outranks it. A warning as a
test file loads is a project error of the file, and none of its tests runs; no `suppress-module`.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1616/forms/pieces"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:60]!r}"
    return text.replace(old, new)


# ── both versions: record from the build of the inputs to the end of the act ──

HEAR = '''def hear(paths: Any) -> list[tuple[warnings.WarningMessage, int | None]]:
    """Inside a `catch_warnings(record=True)`: keep each warning, and the line of the test that led
    to it; None as the inputs are built."""
    heard: list[tuple[warnings.WarningMessage, int | None]] = []
    warnings._showwarnmsg_impl = lambda m: heard.append(  # type: ignore[attr-defined]
        (m, paths.test_line(sys._getframe(1)) if paths is not None else None)
    )
@EVERY@    return heard


def raised_in(error: BaseException) -> str:
'''
BUILD = "        try:\n            inputs = build(case, run, top=True)\n"
BUILD_NEW = (
    "        outer = warnings.catch_warnings(record=True)  # left as the case's process ends\n"
    "        outer.__enter__()\n"
    "        built = hear(None)\n" + BUILD
)
ACT = "        with warnings.catch_warnings(record=True) as seen:\n            guard.start()\n"
ACT_NEW = (
    "        with warnings.catch_warnings(record=True):\n"
    "            seen = hear(paths)\n"
    "            guard.start()\n"
)
NOTE = '''        for w in seen:  # as `main`: the warning shows, and the case keeps its outcome
            emit(
                run.fd,
                check="note",
                line=0,
                status="note",
                why=f"{rel(w.filename)}:{w.lineno}: {w.category.__name__}: {w.message}",
            )
'''

# ── "main": Python's lines on stderr, above the case ──

NOTE_MAIN = '''        for w, _ in built + seen:  # as `main`: Python prints it, and the case keeps its outcome
            emit(
                run.fd,
                check="note",
                line=0,
                status="note",
                stderr=True,
                why=warnings.formatwarning(w.message, w.category, w.filename, w.lineno, w.line),
            )
'''
NOTES = '    notes += [r["why"] for r in results if r["status"] == "note"]\n'
NOTES_MAIN = '''    for r in results:  # what Python printed on stderr as the case ran, above its lines
        if r.get("stderr"):
            print(r["why"], end="", file=sys.stderr, flush=True)
    notes += [r["why"] for r in results if r["status"] == "note" and not r.get("stderr")]
'''

# ── "unexpected-warning": a project error of the case, of the practice tier ──

NOTE_UW = '''        if error is None or isinstance(error, Missed):  # a raise that ends the act outranks it
            said = dict.fromkeys(
                f"{'line ' + str(line) if line else 'the build of its inputs'} gave "
                f"{w.category.__name__}: {w.message} ({rel(w.filename)}:{w.lineno})"
                for w, line in built + seen
            )
            if said:
                emit(
                    run.fd,
                    check="warning",
                    line=0,
                    status="refused",
                    error=True,
                    name="unexpected-warning",
                    why="project error: [unexpected-warning] "
                    + "; ".join(said)
                    + ", and a test expects a warning by `warns`",
                    trace=[
                        "a test can suppress it above its def:",
                        "# purba: suppress[unexpected-warning] <reason>",
                    ],
                )
'''
PRACTICE = 'PRACTICE = {"stock-parameter-set", "temporary-directory-left", "file-left-in-tree", BY_POSITION}\n'
PRACTICE_UW = (
    "PRACTICE = {\n"
    '    "stock-parameter-set",\n'
    '    "temporary-directory-left",\n'
    '    "file-left-in-tree",\n'
    "    BY_POSITION,\n"
    '    "unexpected-warning",\n'
    "}\n"
)
COUNT = (
    '    tally.errors += sum(1 for r in results if r.get("error"))  # the case keeps its outcome\n'
    '    quiet = [r for r in results if r.get("name") in (suppress or {}) and r["status"] != "pass"]\n'
)
COUNT_UW = (
    '    quiet = [r for r in results if r.get("name") in (suppress or {}) and r["status"] != "pass"]\n'
    "    tally.errors += sum(\n"
    '        1 for r in results if r.get("error") and r not in quiet\n'
    "    )  # the case keeps its outcome\n"
)
QUIET = '''        say(f"     ⚠ suppressed {r['why']}\\n       {(suppress or {})[r['name']][1]}")\n'''
QUIET_UW = '''        say(
            f"     ⚠ suppressed {r['why'].removeprefix('project error: ')}\\n"
            f"       {(suppress or {})[r['name']][1]}"
        )
'''
LOAD = "    try:\n        module = load(path)\n    except Exception as error:\n"
LOAD_UW = (
    "    try:\n"
    "        with warnings.catch_warnings(record=True) as loaded:\n"
    '            warnings.simplefilter("always")\n'
    "            module = load(path)\n"
    "    except Exception as error:\n"
)
LOADED = "    scope = vars(module)\n    tests = sorted(\n"
LOADED_UW = '''    if loaded:  # a project error of the file: none of its tests runs
        said = "; ".join(
            dict.fromkeys(
                f"{w.category.__name__}: {w.message} ({rel(w.filename)}:{w.lineno})" for w in loaded
            )
        )
        say(
            f"── {rel(path)}\\n   ! project error: [unexpected-warning] importing the file gave "
            f"{said}\\n     so none of its tests runs"
        )
        record(real, None, None, "file refused", [said])
        tally.files += 1
        tally.errors += 1
        return
''' + LOADED

# ── the rules ──

SHOWS = (
    "- **The run keeps Python's default warning filters,** so a `DeprecationWarning` that the code "
    "under test gives does not show. A warning that the test does not expect shows as a note under "
    "its case, and the case keeps its outcome.\n"
)
SHOWS_MAIN = (
    "- **The run keeps Python's default warning filters,** so a `DeprecationWarning` that the code "
    "under test gives does not show. Python prints a warning that the test does not expect on "
    "stderr, above the lines of its case, and the case keeps its outcome.\n"
)
SHOWS_UW = (
    "- **Every warning shows, a `DeprecationWarning` too. A warning that the test does not expect "
    "is a project error of its case, `[unexpected-warning]`:** as a fixture builds, in the act, in a "
    "reading, or inside a `warns` that it does not match. The line names each distinct warning: the "
    "line of the test that led to it, and the place that warned. A raise that ends the act outranks "
    "it. To expect a warning, use `warns`.\n"
    "- **A warning as a test file loads is a project error of the file,** and none of its tests "
    "runs.\n"
)
SEVEN = "- **Seven checks put a name in brackets before their words,**"
EIGHT = "- **Eight checks put a name in brackets before their words,**"
ROW = "  | `file-left-in-tree` |"
ROW_UW = (
    "  | `unexpected-warning` | a case gave a warning that no `warns` expects | yes |\n" + ROW
)

main_run = once(once(once(once(once(RUN, "def raised_in(error: BaseException) -> str:\n", HEAR.replace("@EVERY@", "")), BUILD, BUILD_NEW), ACT, ACT_NEW), NOTE, NOTE_MAIN), NOTES, NOTES_MAIN)
main_rules = once(RULES, SHOWS, SHOWS_MAIN)

uw_run = once(RUN, "def raised_in(error: BaseException) -> str:\n", HEAR.replace("@EVERY@", '    warnings.simplefilter("always")\n'))
for old, new in ((BUILD, BUILD_NEW), (ACT, ACT_NEW), (NOTE, NOTE_UW), (PRACTICE, PRACTICE_UW), (COUNT, COUNT_UW), (QUIET, QUIET_UW), (LOAD, LOAD_UW), (LOADED, LOADED_UW)):
    uw_run = once(uw_run, old, new)
uw_rules = once(once(once(RULES, SHOWS, SHOWS_UW), SEVEN, EIGHT), ROW, ROW_UW)

for name, (run, rules) in {"main": (main_run, main_rules), "unexpected-warning": (uw_run, uw_rules)}.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(rules)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
