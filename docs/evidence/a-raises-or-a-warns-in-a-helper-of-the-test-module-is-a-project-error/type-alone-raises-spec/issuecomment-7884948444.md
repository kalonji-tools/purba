## Spec, read against `main` at `73040e1a`

### The answer

**A `raises` or a `warns` that a helper of the test module enters is a project error of its case.** That is the version "rule" that [the rating](https://github.com/kalonji-tools/purba/issues/1641#issuecomment-7884719874) scored, and the person picked it with its line as rated. No title on `main` answers the question (A1), so the answer goes in a new record (A2). One pull request lands the record and the code, and closes this issue.

| file | change |
|---|---|
| new: `docs/decisions/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error.md` | the record |
| `a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md` L73 | the Downside says that the run refuses a piece in a helper of the test module, and links the new record (A2, A12) |
| `a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md` L131 | one line after it links the new record (A2, A13) |
| `a-suppression-is-an-outcome-and-not-a-switch.md` L54, L55 | `piece-in-helper` joins the practice tier, and `piece-in-reading` the checks that no suppression reaches (A6) |
| `the-skeleton-crosses-the-seam-in-execution-and-assertion.md` L49 | assertion wraps each item `m` of each other `with` of the module as `_purba_enters(n, m)` (A10) |
| `crates/assertion/src/lib.rs`, `crates/assertion/src/rewrite.rs` | the name of the new hook; each item of each `with` outside the statements of each test that the rewrite writes, at any depth, becomes `_purba_enters(n, m)` (A3) |
| `crates/assertion/src/load.rs` | the module gets the hook. When the type of the manager has `__purba_piece__` and a frame of the test calls the helper, the hook records `piece-in-reading` inside a reading, and `piece-in-helper` before the first expectation outside the cleanup of a `with`. It gives back the manager (A4, A5, A11) |
| `crates/execution/src/lib.rs`, `crates/selection/src/purba_comment.rs` | `SUPPRESSIBLE` adds `piece-in-helper`; `CHECKS` adds both checks (A7) |
| `docs/README.md` | `mise run fmt:index` lists the new record under each area it names |

The draft of the Decision Outcome. The person owns it.

```
Reach: crates/assertion/src/lib.rs crates/assertion/src/rewrite.rs crates/assertion/src/load.rs
       crates/execution/src/lib.rs crates/selection/src/purba_comment.rs
       crates/assertion/tests/rewrite.rs crates/execution/tests/run.rs
       tests/strictness.bats tests/strictness/test_piece_in_*.py
Area: assertion, strictness

A raises or a warns that a helper of the test module enters is a project error of its case.
It won because only a refusal stops a helper that hides a type alone from type-alone.

- The run sees each with of the test module outside the body of each test, at any depth.
  It refuses an item that is a raises or a warns, while a frame of the test calls the helper.
- Before the first expectation, the refusal is [piece-in-helper], in the practice tier, as
  assert-before-expectation is. A suppression with a reason lets the case run, and the piece
  then runs as it runs without the check.
- Inside a reading, the refusal is [piece-in-reading], in the outcome tier, as
  assert-in-reading is. No suppression reaches it.
- The run refuses no piece that the cleanup of a with or a fixture's build enters, as it
  refuses no assert there.
- A helper of another module stays unseen, as for an assert.
- The line names the line of the test that reaches the helper, the piece, its line and the
  helper's name, then the rule: a raises or a warns sits in the test's body.

from purba import raises


class Closed(Exception):
    pass


def buy_closed():
    raise Closed("the shop is closed")


def expect_closed():
    with raises(Closed):
        buy_closed()


def test_closed():
    expect_closed()
    assert len("shop") == 4

test_shop.py::test_closed project error: [piece-in-helper] line 18 reaches the raises at line 13 of expect_closed, and a raises or a warns sits in the test's body

Downside:
- A helper that holds a right piece is refused, such as one with match=. Its test moves the
  piece into its body, or suppresses the check with a reason.
- A suppression of piece-in-helper lets a type alone in the helper pass, because type-alone
  reads only the test's body.
- The line names no change to make.
- In a fork or a replay, a piece in a helper ends no reading, so a piece that only a fork or a
  replay reaches passes.
- A piece that a thread of the test enters passes, because no frame of the test calls its helper.
- The run sees a piece that a with enters, and not one that ExitStack.enter_context enters.
```

Context: each fact with its source. A number goes in the table.

| fact | source |
|---|---|
| on `main`, a type-alone `raises` in a helper passes beside an assert, and alone in its test gives `[no-expectation]`; a piece in a helper that a reading runs passes; an assert, and a piece, in a fixture's build pass | the probe below |
| in click at `328622d` and loguru at `03de324`, no `pytest.raises` or `pytest.warns` sits in a helper, and 172 sit in a test | [the rating issue, "Facts"](https://github.com/kalonji-tools/purba/issues/1641) |
| criterion 9, the verdict meant, 5 best: on seed 1, a helper's type alone that hides click's fault, "main" 1.00 and "rule" 3.00; on seed 2, a helper meant to pass, "main" 5.00 and "rule" 1.33 | [the rating, README L46-L47 at `5f577fe4`](https://github.com/kalonji-tools/purba/blob/5f577fe4/prototypes/1015-form/rating-1641/README.md?plain=1#L46-L47) |
| criterion 8, what the line tells: "rule" 2.67, 3.33 and 3.33 on seeds 1 to 3; "fix" 3.67, 3.00 and 3.00 | [README L48-L50](https://github.com/kalonji-tools/purba/blob/5f577fe4/prototypes/1015-form/rating-1641/README.md?plain=1#L48-L50) |
| "rule" names no change to make (3 of 3); "fix" quotes the piece without its `match=` (3 of 3) | [README L57-L58](https://github.com/kalonji-tools/purba/blob/5f577fe4/prototypes/1015-form/rating-1641/README.md?plain=1#L57-L58) |
| a suppression of `piece-in-helper` makes seed 1 pass (3 of 3, measured) | [README L59](https://github.com/kalonji-tools/purba/blob/5f577fe4/prototypes/1015-form/rating-1641/README.md?plain=1#L59) |

Considered Options: what this issue weighed.

- **No refusal, as on `main`.** A helper that hides click's fault behind a type alone passes.
- **Selection follows each call of the test into a helper.** It needs a graph of calls, and the piece is still no check.
- **The run refuses a piece of any module.** The kit would learn of the run, and a watch of another module lost at [L47 of the record of a test's breaches](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L47).
- **One tier for both stages.** A check has one tier, and an assert's two stages take two checks.
- **The name `piece-before-expectation`.** A piece in the test's body runs before the first expectation too.
- **The line "fix": `; move with warns(UserWarning) into the test, around the last statement of its act`.** It quotes the piece without its `match=`, and names no act in a reading.
- **"fix" with the piece quoted whole, and the words of "rule" in a reading.** No rating scored it.

Confirmation: `mise run test:rust` checks the wrap of each `with` outside a test's body, each refusal and its words, a suppression, a piece in a fixture's build and in the cleanup of a `with`, and a manager that is no piece. `mise run test:wheel` checks a case of each check in `tests/strictness.bats`.

<details><summary>The probe of <code>main</code></summary>

```text
$ git -C clone rev-parse --short HEAD
73040e1a
$ mise exec -C clone -- bash -c 'cd clone && maturin build --quiet'
📦 Built wheel for abi3 Python ≥ 3.12 to …/clone/target/wheels/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
$ venv/bin/python -m pip install --no-index --find-links clone/target/wheels purba
$ cd probe && venv/bin/purba test_helper_pieces.py
test_helper_pieces.py::test_type_alone_in_a_helper project error: [no-expectation] no expectation stated
test_helper_pieces.py::test_type_alone_in_a_helper_beside_an_assert passed
test_helper_pieces.py::test_piece_in_a_reading passed
test_helper_pieces.py::test_assert_in_a_fixture passed
test_helper_pieces.py::test_piece_in_a_fixture passed
5 cases: 4 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit 4
```

`probe/pyproject.toml` holds `[tool.purba]`. `test_helper_pieces.py`:

```python
from purba import raises, use


class Closed(Exception):
    pass


def buy_closed():
    raise Closed("the shop is closed")


def expect_closed():
    with raises(Closed):
        buy_closed()


def test_type_alone_in_a_helper():
    expect_closed()


def test_type_alone_in_a_helper_beside_an_assert():
    expect_closed()
    assert len("shop") == 4


def refuses() -> bool:
    with raises(Closed, match="closed"):
        buy_closed()
    return True


def test_piece_in_a_reading():
    shop = "open"
    assert refuses() is True


def asserted() -> str:
    assert len("shop") == 4
    return "shop"


def test_assert_in_a_fixture(shop: str = use(asserted)) -> None:
    got = shop.upper()
    assert got == "SHOP"


def pieced() -> str:
    with raises(Closed, match="closed"):
        buy_closed()
    return "shop"


def test_piece_in_a_fixture(shop: str = use(pieced)) -> None:
    got = shop.upper()
    assert got == "SHOP"
```

</details>

### The code, test first

| # | test | on `main` |
|---|---|---|
| T1 | `crates/assertion/tests/rewrite.rs`: a `with` in a helper, in a nested `def` of a test and at the module's level each wrap each item as `_purba_enters(n, m)`; a `with` of a test's body keeps `_purba_with(n, m)` | each stays as written |
| T2 | `crates/execution/tests/run.rs`, as the test of an assert in a helper does ([L499](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/execution/tests/run.rs#L499)): a type-alone `raises`, and a `warns` with `match=`, in a helper in the act each give `Err("[piece-in-helper] line N reaches the raises at line M of expect_closed, and a raises or a warns sits in the test's body")` | each case passes |
| T3 | the same: a helper that a reading runs gives `[piece-in-reading] line N reaches the raises at line M of refuses inside a reading, and a raises or a warns sits in the test's body` | the case passes |
| T4 | the same: a suppression of `piece-in-helper` gives a warning and lets the case pass; a piece in the helper that fails still gives `raised` | `piece-in-helper` is a name that no check has, a fault of the comment |
| T5 | the same: a piece that a fixture's build enters, one that the cleanup of a `with` enters, and a helper's `with open(…)` give no refusal | the same; the probe posts a mutant that fails each |
| T6 | `tests/strictness.bats`, with `tests/strictness/test_piece_in_helper.py`, `test_piece_in_helper_suppressed.py` and `test_piece_in_reading.py`: each check is refused, and a suppression with a reason lets the test pass | no such case; the unit test of selection fails once `CHECKS` holds the checks (A8) |

| # | claim | evidence |
|---|---|---|
| A1 | The titles nearest the question answer other questions: the pieces, a test's breaches, a case of each strict check, and a suppression. | [`docs/README.md` L41](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/README.md?plain=1#L41), [L43](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/README.md?plain=1#L43), [L147](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/README.md?plain=1#L147), [L151](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/README.md?plain=1#L151) |
| A2 | The answer to a new question goes in a new record. The new record and the older one link each other, each in one line. | [`AGENTS.md` L62](https://github.com/kalonji-tools/purba/blob/73040e1a/AGENTS.md?plain=1#L62), [the record of a new question, L47](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L47) |
| A3 | The rewrite marks each assert of the module at any depth, and wraps only each item of a `with` among the statements of each test that it writes. | [rewrite.rs L259-L283](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/rewrite.rs#L259-L283), [L640-L663](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/rewrite.rs#L640-L663) |
| A4 | A marked assert records `assert-in-reading` inside a reading, and `assert-before-expectation` before the first expectation, outside the cleanup of a `with`. `reach` names the line of the test and the function of the innermost frame. | [load.rs L516-L543](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L516-L543), [L446-L484](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L446-L484) |
| A5 | The wrap of a test's `with` reads `__purba_piece__` of the type of the manager, which `Raises` and `Warns` each carry. | [load.rs L1061-L1070](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L1061-L1070), [expect.rs L172-L176](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/kit/src/expect.rs#L172-L176), [L237-L241](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/kit/src/expect.rs#L237-L241) |
| A6 | The practice tier lists `assert-before-expectation`, and the checks that no suppression reaches list `assert-in-reading`. | [the record of a suppression, L54-L55](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L54-L55) |
| A7 | Execution and selection each list the checks of the practice tier that execution sees, and a test of dispatch compares the two. | [execution L124-L137](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/execution/src/lib.rs#L124-L137), [selection L73-L108](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/selection/src/purba_comment.rs#L73-L108), [`crates/dispatch/tests/checks.rs` L5-L12](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/dispatch/tests/checks.rs#L5-L12) |
| A8 | A unit test of selection fails when a strict check has no case in `tests/strictness.bats`. | [purba_comment.rs L915-L926](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/selection/src/purba_comment.rs#L915-L926) |
| A9 | The rule of a hook's name holds for each later hook, so its record does not change. | [L33](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-module-that-binds-a-name-purba-adds-is-a-project-error.md?plain=1#L33) |
| A10 | The seam names each hook that assertion writes into a test. | [L49](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md?plain=1#L49) |
| A11 | The load gives the module each hook, and checks that each name still holds its hook. | [load.rs L1376-L1388](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L1376-L1388) |
| A12 | The Downside of the pieces says that a piece in a helper is no check, and that one that holds leaves `no expectation stated`. | [L73](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md?plain=1#L73) |
| A13 | The record of a test's breaches holds the scope of the watch and the lines of an assert in a helper. | [L127](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L127), [L129-L131](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L129-L131) |
| A14 | The line under a refusal of the practice tier that says where a test suppresses the check is decided, and reporting's design in depth builds it. | [the record of that line, L59-L60](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md?plain=1#L59-L60) |

### Disclosed: choices that no round settled

- **The hook is new, `_purba_enters(n, m)`, and leaves the manager as it is.** The wrap of a test's `with` keeps what its entry and its cleanup raised, and a helper's `with` needs none of that.
- **The run refuses a piece only while a frame of the test calls its helper.** A fixture's build and a thread of the test have no such frame. On `main`, an assert in a fixture's build passes, in the probe. A thread is unmeasured.
- **In a fork or a replay, the hook records its fault and ends no reading.** The line of a reading alone that ends there names an assert ([`order.rs` L338](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/execution/src/order.rs#L338)), and words for a piece would owe a rating. That a piece that only a fork or a replay reaches passes is unmeasured.
- **A `with` at the module's level is wrapped too.** No case runs as the module loads, so the hook refuses nothing there.
- **The line under the refusal that says where a test suppresses it comes with reporting's design in depth (A14).** The rated line had none.
- **The refused line of the figure is a sketch.** It puts the rated words in purba's layout of a line.

Assisted-by: Claude:claude-opus-5-5
