"""Write the rules, the runner and the `cases.py` of each version of the rating into ../forms/<version>/.

The base is the version "both" that the person picked in the rating of a fixture's lines:
../../rating-1548/forms/both/. `main` prints its words. The versions differ only in the words of an
exception. "main" prints the text of the exception alone. "python" adds what Python's traceback
adds after that text, such as `. Did you mean: 'test_client'?`, and puts each note of the exception
on a line of its own under it. "own" keeps the text of "main", puts the notes under it as "python"
does, and turns the suggestion into a way out on a line of its own, `write test_client, not
test_clint`. The rules sheet says nothing of how a raise prints, so each version keeps it.

The notes and the way out print in the line of a fixture or a stock's method that raises as the
case builds, of the act or a setup that raised, of a reading that raised, of an input whose build
raised, and of a file whose import raised. Other places print the suggestion of "python" alone.
"""

import pathlib

HERE = pathlib.Path(__file__).parent
BASE = HERE / "../../rating-1548/forms/both"
RULES = (BASE / "FORM.md").read_text()
CASES = (BASE / "cases.py").read_text()
RUN = (BASE / "run.py").read_text()

ANCHOR = "\n\ndef one_line(error: Exception) -> str:\n"

HINT = '''

def suggestion(error: object) -> str:
    """What Python's traceback adds after the text of `error`, such as `. Did you mean: 'x'?`, with
    no notes; empty for a `SyntaxError`, which keeps the runner's words."""
    if not isinstance(error, BaseException) or isinstance(error, SyntaxError):
        return ""
    shown = traceback.TracebackException.from_exception(error)
    shown.__notes__ = None
    _, _, rest = "".join(shown.format_exception_only()).rstrip("\\n").partition(": ")
    text = str(error)
    return rest[len(text) :] if text and rest.startswith(text) else ""


def notes_of(error: BaseException) -> list[str]:
    """Each line of each note that `add_note` gave `error`."""
    return [line for note in getattr(error, "__notes__", None) or [] for line in str(note).splitlines()]
'''

WAY_OUT_NONE = '''

def way_out(error: BaseException) -> list[str]:
    """No way out: the suggestion stays in the line of the exception."""
    return []
'''

WAY_OUT_OWN = '''

def way_out(error: BaseException) -> list[str]:
    """The suggestion of Python's traceback, as a way out: `write <near>, not <name>`, or
    `import <module>`. `<name>` is the name that the exception names."""
    said = suggestion(error)
    if near := re.fullmatch(r"\\. Did you mean: '(.+)'\\?", said):
        name = getattr(error, "name_from", None) or getattr(error, "name", None)
        return [f"write {near[1]}, not {name}"] if name else []
    if module := re.fullmatch(r"\\. Did you forget to import '(.+)'\\??", said):
        return [f"import {module[1]}"]
    return []
'''

TEXT = "{type(error).__name__}: {error}"
TEXTS = (
    TEXT,
    "{type(u.exc_value).__name__}: {u.exc_value}",
    "{h.exc_type.__name__}: {h.exc_value}",
)
RAISED_TEXT = "{one_line(raised.error)}"
RAISED_UNDER = "\n                f\"\\n{' ' * 21}{raised_in(raised.error)}\","
RAISED_UNDER_ALL = (
    '\n                + "".join(\n'
    "                    f\"\\n{' ' * 21}{line}\"\n"
    "                    for line in [\n"
    "                        *notes_of(raised.error),\n"
    "                        raised_in(raised.error),\n"
    "                        *way_out(raised.error),\n"
    "                    ]\n"
    "                ),"
)
FRAMES = "trace=frames(error, shape.file)"
FRAMES_ALL = "trace=[*notes_of(error), *frames(error, shape.file), *way_out(error)]"
REFUSED_TAIL = '\\n     so none of its tests runs"'
REFUSED_TAIL_ALL = '"\n            + "".join(f"\\n     {line}" for line in [*notes_of(error), *way_out(error)])\n            + "\\n     so none of its tests runs"'

for part, times in ((ANCHOR, 1), (RAISED_TEXT + '"' + RAISED_UNDER, 1), (FRAMES, 3), (REFUSED_TAIL, 1)):
    assert RUN.count(part) == times, f"moved: {part[:40]!r}"
for part in TEXTS:
    assert part in RUN, f"moved: {part[:40]!r}"
for name in ("suggestion", "notes_of", "way_out"):  # a name the runner defines would be replaced
    assert f"\ndef {name}(" not in RUN, f"the runner defines {name}"


def version(suggest: bool, way: str) -> str:
    """`suggest` puts Python's suggestion in the line of the exception; `way` is the code of
    `way_out`."""
    run = RUN.replace(ANCHOR, HINT + way + ANCHOR)
    if suggest:
        for text in TEXTS:
            value = text.rsplit("{", 1)[1].rstrip("}")
            run = run.replace(text, text + "{suggestion(" + value + ")}")
        run = run.replace(RAISED_TEXT, RAISED_TEXT + "{suggestion(raised.error)}")
    run = run.replace('"' + RAISED_UNDER, '"' + RAISED_UNDER_ALL)
    run = run.replace(FRAMES, FRAMES_ALL)
    return run.replace(REFUSED_TAIL, REFUSED_TAIL_ALL)


versions = {
    "main": RUN,
    "python": version(True, WAY_OUT_NONE),
    "own": version(False, WAY_OUT_OWN),
}
for name, run in versions.items():
    out = HERE / "../forms" / name
    out.mkdir(parents=True, exist_ok=True)
    (out / "FORM.md").write_text(RULES)
    (out / "run.py").write_text(run)
    (out / "cases.py").write_text(CASES)
