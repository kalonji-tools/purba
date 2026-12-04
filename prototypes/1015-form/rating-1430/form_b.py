"""Write form B from form A: `cases.py` takes `tune=[use(f, key=…)]` on a case, and `run.py`
refuses a TUNE nested in another fixture's inputs. `run.py` is shared; it reads `cases.DEEP`.

python -I form_b.py <A's cases.py> <B's cases.py> [<A's FORM.md> <B's FORM.md>]
"""

import sys


def patch(source: str, target: str, edits: list[tuple[str, str]]) -> None:
    src = open(source).read()
    for old, new in edits:
        assert src.count(old) == 1, f"form A moved: {old[:60]!r}"
        src = src.replace(old, new)
    open(target, "w").write(src)


FORM_EDITS = [
    (
        "- **To set an input of a fixture that the test does not name, nest it in the fixture that uses it:**\n"
        "\n"
        "  ```python\n"
        '  deep = case(test_member, member=use(cat, library=use(stocked, books=("Dune",))))\n'
        "  ```\n",
        "- **To set an input of a fixture that the test does not name, list it in the case's `tune`:**\n"
        "\n"
        "  ```python\n"
        '  deep = case(test_member, tune=[use(stocked, books=("Dune",))])\n'
        "  ```\n"
        "\n"
        "  `tune` holds only `use(fixture, key=…)`, of a fixture that the test reaches. A fixture's inputs set inside another fixture's inputs are refused.\n",
    ),
    (
        "one fixture's inputs set twice in a case, and an input of a stock set by a case.",
        "one fixture's inputs set twice in a case, an input of a stock set by a case, a `tune` of a "
        "fixture that the test does not reach, and a fixture's inputs set inside another's.",
    ),
]
CASES_EDITS = [
    (
        'DEEP = "nest"',
        'DEEP = "tune"',
    ),
    (
        "from collections.abc import Callable, Generator\n",
        "from collections.abc import Callable, Generator, Sequence\n",
    ),
    (
        "def case(test: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs) -> Case[R]:\n"
        '    """A case of `test`: name each input as `test`\'s parameters do. A type checker reads the call\n'
        '    against `test`."""\n',
        # a keyword after `*args: P.args` is refused by pyright (PEP 612), so the checkers read
        # `tune` before it, and the runtime takes it by keyword only
        "if TYPE_CHECKING:\n"
        "\n"
        "    def case(\n"
        "        test: Callable[P, R], /, tune: Sequence[object] = (), *args: P.args, **kwargs: P.kwargs\n"
        "    ) -> Case[R]: ...\n"
        "\n"
        "else:\n"
        "\n"
        "    def case(test, /, *args, **kwargs):\n"
        '        """A case of `test`: name each input as `test`\'s parameters do. A type checker reads the\n'
        "        call against `test`. `tune=[use(f, key=…)]` sets an input of a fixture that the test\n"
        '        reaches, for the whole case."""\n'
        '        tune = kwargs.pop("tune", ())\n'
        "        tune = tuple(tune) if isinstance(tune, (list, tuple)) else (tune,)\n",
    ),
    (
        "    caller = sys._getframe(1)\n"
        "    return Case(test, args, dict(kwargs), caller.f_code.co_filename, caller.f_lineno)\n",
        "        caller = sys._getframe(1)\n"
        "        return Case(test, args, dict(kwargs), caller.f_code.co_filename, caller.f_lineno, tune)\n",
    ),
    (
        "from typing import Any, Generic, ParamSpec, TypeVar, cast, overload\n",
        "from typing import TYPE_CHECKING, Any, Generic, ParamSpec, TypeVar, cast, overload\n",
    ),
    (
        "    reads the keys against the factory. A nested `use(cat, library=use(stocked, books=…))` reaches\n"
        "    a fixture the test does not name.\n",
        "    reads the keys against the factory. `case(test, tune=[use(stocked, books=…)])` reaches a\n"
        "    fixture the test does not name.\n",
    ),
]
patch(sys.argv[1], sys.argv[2], CASES_EDITS)
if len(sys.argv) == 5:
    patch(sys.argv[3], sys.argv[4], FORM_EDITS)
