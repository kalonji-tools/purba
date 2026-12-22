## State of the grilling

The grilling agreed on a candidate. [How do raters who know nothing of the design score a type of `isinstance` and an argument of `startswith` and `endswith` that the test cannot compute, beside any expression?](https://github.com/kalonji-tools/purba/issues/1633) rates it blind, and blocks this issue. The person decides this issue after that rating.

### The candidate

- **The argument of `startswith` and `endswith` follows the rule of an expected value, as a comparison does.** A refused argument gets the line of a computed expected value, `[computed-expected]`.
- **The type of `isinstance` is a class by its name:** a name or a dotted name, or a tuple or a `|` of them, which the test does not bind. It may also be an input that each case gives a name or a dotted name.
- **A refused type keeps the frame of a computed expected value, and ends with "and isinstance takes a class by its name".** It reuses the check `computed-expected`, in the practice tier.
- **A failed `isinstance` whose type holds an input shows the class that the case gives**, such as `an instance of Order`.

### Options that the grilling weighed

| question | picked | not picked |
|---|---|---|
| the argument of `startswith` and `endswith` | the rule of an expected value | any expression, as `main` has it |
| the type of `isinstance` | a class by its name, or an input that each case gives one | any expression; the form's class looked up in the module, which refuses `int \| None`; a class by its name with no input |
| the words of a refused type | the frame of `==`, with its own ending | the words of `==` as they are, which cannot refuse `5`, a literal; the form's words |
| the check of a refused type | `computed-expected` | a new check, `computed-type` |
| a failed type that holds an input | the class that the case gives | the input's name, as `main` has it |

### The rating

- **Ports:** loguru's `test_add_option_format.py`, loguru's `test_not_formattable_message` (`tests/test_formatting.py` L259-L266, `28349be`), and click's `test_progressbar_format_progress_line_with_show_func` (`tests/test_termui.py` L216-L227, `e38188e9`).
- **Seeds:** loguru's plain path gives the cause `TypeError`; click's `format_pct` drops its `%`.
- **Criterion 8 is first, one score per seed.** Each of the two files that differ has its own case of criterion 3 and its own behaviour of criterion 6, as [the record of what a blind rating shows, L45](https://github.com/kalonji-tools/purba/blob/e3f99f4a/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L45) asks.

### The probe

A wheel of `main` at `e3f99f4a`, on CPython 3.12.15. The same test files also ran on the runner of the 1015 form at `107b09a6`, with `from cases import case` in place of `from purba import case`.

<details><summary><code>app.py</code></summary>

```python
class Order:
    def __init__(self, total: int) -> None:
        self.total = total


def checkout(name: str) -> Order:
    return Order(len(name))


def handle(name: str) -> str:
    return f"{name}-lee"
```

</details>

<details><summary><code>test_kind.py</code>: the type of <code>isinstance</code></summary>

```python
import collections.abc
import typing

import app
from app import Order, checkout

from purba import case


# K1: a class's name
def test_k1_name() -> None:
    order = checkout("ann")
    assert isinstance(order, Order)


# K2: a dotted name
def test_k2_dotted() -> None:
    order = checkout("ann")
    assert isinstance(order, app.Order)


# K3: a tuple of names
def test_k3_tuple() -> None:
    order = checkout("ann")
    assert isinstance(order.total, (int, float))


# K4: a union by |
def test_k4_union() -> None:
    order = checkout("ann")
    assert isinstance(order.total, int | None)


# K5: a type that a call computes
def test_k5_computed() -> None:
    order = checkout("ann")
    other = checkout("bob")
    assert isinstance(order, type(other))


# K6: a name that the act binds to a class
def test_k6_local() -> None:
    kind = Order
    order = checkout("ann")
    assert isinstance(order, kind)


# K7: an input that each case gives a class
def test_k7_input(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order, kind)


k7 = case(test_k7_input, kind=Order)


# K8: a typing alias, which is no class
def test_k8_typing() -> None:
    order = checkout("ann")
    assert isinstance(order.__dict__, typing.Mapping)


# K9: an abc class by a dotted name
def test_k9_abc() -> None:
    order = checkout("ann")
    assert isinstance(order.__dict__, collections.abc.Mapping)


# K10: a value that is no type at all
def test_k10_no_type() -> None:
    order = checkout("ann")
    assert isinstance(order, 5)
```

</details>

<details><summary><code>test_affix.py</code>: the argument of <code>startswith</code> and <code>endswith</code>, and the same shapes in a comparison</summary>

```python
from app import handle

from purba import case


# A1: a literal
def test_a1_literal() -> None:
    got = handle("ann")
    assert got.startswith("ann")


# A2: a tuple of literals
def test_a2_tuple() -> None:
    got = handle("ann")
    assert got.endswith(("-lee", "-bo"))


# A3: an operator on literals
def test_a3_operator() -> None:
    got = handle("ann")
    assert got.startswith("a" + "nn")


# A4: a call computes it
def test_a4_computed() -> None:
    got = handle("ANN")
    assert got.startswith("ann".upper())


# A5: an input that each case gives a literal
def test_a5_input(prefix: str) -> None:
    got = handle("ann")
    assert got.startswith(prefix)


a5 = case(test_a5_input, prefix="ann")


# A6: an input that a case gives a computed value
def test_a6_input_computed(prefix: str) -> None:
    got = handle("ANN")
    assert got.startswith(prefix)


a6 = case(test_a6_input_computed, prefix="ann".upper())


# A7: an input with a default, in a test with no case
def test_a7_default(suffix: str = "-lee") -> None:
    got = handle("ann")
    assert got.endswith(suffix)


# A8: a name that the act binds
def test_a8_local() -> None:
    head = "ann"
    got = handle(head)
    assert got.startswith(head)


# A9: the code under test computes it
def test_a9_code() -> None:
    got = handle("ann")
    assert got.endswith(handle(""))


# compare: the same shapes as a comparison
def test_c4_computed() -> None:
    got = handle("ANN")
    assert got == "ann".upper() + "-lee"


def test_c8_local() -> None:
    head = "ann-lee"
    got = handle("ann")
    assert got == head


def test_c6_input_computed(want: str) -> None:
    got = handle("ANN")
    assert got == want


c6 = case(test_c6_input_computed, want="ann".upper() + "-lee")


def test_c7_default(want: str = "ann-lee") -> None:
    got = handle("ann")
    assert got == want
```

</details>

<details><summary><code>test_kind_fail.py</code>: what a failed <code>isinstance</code> shows</summary>

```python
import app
from app import Order, checkout

from purba import case


# F1: a class's name
def test_f1_name() -> None:
    order = checkout("ann")
    assert isinstance(order, str)


# F2: a dotted name
def test_f2_dotted() -> None:
    order = checkout("ann")
    assert isinstance(order.total, app.Order)


# F3: a tuple
def test_f3_tuple() -> None:
    order = checkout("ann")
    assert isinstance(order, (int, float))


# F4: a union
def test_f4_union() -> None:
    order = checkout("ann")
    assert isinstance(order, int | None)


# F5: an input that a case gives a class
def test_f5_input(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order.total, kind)


f5 = case(test_f5_input, kind=Order)


# F6: an input inside a tuple
def test_f6_input_tuple(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order.total, (kind, str))


f6 = case(test_f6_input_tuple, kind=Order)


# F7: an input that a case gives a computed type
def test_f7_input_computed(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order, kind)


f7 = case(test_f7_input_computed, kind=type(checkout("bob")))
```

</details>

<details><summary>main at <code>e3f99f4a</code>: <code>test_kind.py</code> and <code>test_affix.py</code></summary>

```text
python 3.12.15
=== purba test_kind.py
test_kind.py::test_k1_name passed
test_kind.py::test_k2_dotted passed
test_kind.py::test_k3_tuple passed
test_kind.py::test_k4_union passed
test_kind.py::test_k5_computed passed
test_kind.py::test_k6_local passed
test_kind.py::test_k7_input::k7 passed
test_kind.py::test_k8_typing passed
test_kind.py::test_k9_abc passed
test_kind.py::test_k10_no_type raised: TypeError: isinstance() arg 2 must be a type, a tuple of types, or a union
10 cases: 9 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q
exit=4
=== purba test_affix.py
test_affix.py::test_c4_computed project error: [computed-expected] line 70 computes "ann".upper() + "-lee", and an expected value is a literal
test_affix.py::test_c8_local project error: [computed-expected] line 76 compares to the name head, and an expected value is a literal
test_affix.py::test_c6_input_computed::c6 project error: [computed-expected] c6 gives want the value "ann".upper() + "-lee" (line 84), and an expected value is a literal
test_affix.py::test_c7_default project error: [computed-expected] line 89 compares to the input want, and an expected value is a literal
test_affix.py::test_a1_literal passed
test_affix.py::test_a2_tuple passed
test_affix.py::test_a3_operator passed
test_affix.py::test_a4_computed passed
test_affix.py::test_a5_input::a5 passed
test_affix.py::test_a6_input_computed::a6 passed
test_affix.py::test_a7_default passed
test_affix.py::test_a8_local passed
test_affix.py::test_a9_code passed
13 cases: 9 passed, 4 blocked; 4 project errors
rerun 4 blocked: purba @.purba/failed.q
exit=4
```

</details>

<details><summary>main at <code>e3f99f4a</code>: <code>test_kind_fail.py</code></summary>

```text
test_kind_fail.py::test_f1_name failed
    assert isinstance(order, str)
      expected  an instance of str
      reading   <app.Order object at 0x718847345130> (Order)
test_kind_fail.py::test_f2_dotted failed
    assert isinstance(order.total, app.Order)
      expected  an instance of app.Order
      reading   3 (int)
test_kind_fail.py::test_f3_tuple failed
    assert isinstance(order, (int, float))
      expected  an instance of (int, float)
      reading   <app.Order object at 0x718847345130> (Order)
test_kind_fail.py::test_f4_union failed
    assert isinstance(order, int | None)
      expected  an instance of int | None
      reading   <app.Order object at 0x718847345130> (Order)
test_kind_fail.py::test_f5_input::f5 failed
    assert isinstance(order.total, kind)
      expected  an instance of kind
      reading   3 (int)
test_kind_fail.py::test_f6_input_tuple::f6 failed
    assert isinstance(order.total, (kind, str))
      expected  an instance of (kind, str)
      reading   3 (int)
test_kind_fail.py::test_f7_input_computed::f7 passed
7 cases: 1 passed, 6 failed
rerun 6 failed: purba @.purba/failed.q
```

</details>

<details><summary>the runner of the 1015 form at <code>107b09a6</code></summary>

```text
── test_affix.py
 test_a1_literal  (test_affix.py:7)
   ✓ test_a1_literal › got.startswith('ann')   'ann-lee'
 test_a2_tuple  (test_affix.py:13)
   ✓ test_a2_tuple › got.endswith(('-lee', '-bo'))   'ann-lee'
 test_a3_operator  (test_affix.py:19)
   ✓ test_a3_operator › got.startswith('a' + 'nn')   'ann-lee'
 test_a4_computed  (test_affix.py:25)
   ! refused:
       line 27: the expected value computes `'ann'.upper()`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_a5_input  (test_affix.py:31)
   ✓ a5 › got.startswith(prefix)   'ann-lee'
 test_a6_input_computed  (test_affix.py:40)
   ! a6 refused   test_affix.py:45
       gives prefix=…, an expected value, which computes `'ann'.upper()`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes
 test_a7_default  (test_affix.py:49)
   ✓ test_a7_default › got.endswith(suffix)   'ann-lee'
 test_a8_local  (test_affix.py:55)
   ! refused:
       line 58: the expected value computes `head`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_a9_code  (test_affix.py:62)
   ! refused:
       line 64: the expected value computes `handle('')`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_c4_computed  (test_affix.py:68)
   ! refused:
       line 70: the expected value computes `'ann'.upper()`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_c8_local  (test_affix.py:73)
   ! refused:
       line 76: the expected value computes `head`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes; write a literal, or take it as an input of the case
     so none of its 1 case(s) runs
 test_c6_input_computed  (test_affix.py:79)
   ! c6 refused   test_affix.py:84
       gives want=…, an expected value, which computes `'ann'.upper()`; an expected value is a literal, or operators on literals, so the test cannot compute what the code computes
 test_c7_default  (test_affix.py:87)
   ✓ test_c7_default › got == want   'ann-lee'
── test_kind.py
 test_k1_name  (test_kind.py:11)
   ✓ test_k1_name › isinstance(order, Order)   <app.Order object at 0x778073d975c0>
 test_k2_dotted  (test_kind.py:17)
   ✓ test_k2_dotted › isinstance(order, app.Order)   <app.Order object at 0x778073d975c0>
 test_k3_tuple  (test_kind.py:23)
   ✓ test_k3_tuple › isinstance(order.total, (int, float))   3
 test_k4_union  (test_kind.py:29)
   ! refused:
       line 31: `isinstance(reading, T)` takes a class as T: `int | None` is no name or dotted name; write the class's name, a dotted name, or a tuple of them
     so none of its 1 case(s) runs
 test_k5_computed  (test_kind.py:35)
   ! refused:
       line 38: `isinstance(reading, T)` takes a class as T: `type(other)` is no name or dotted name; write the class's name, a dotted name, or a tuple of them
     so none of its 1 case(s) runs
 test_k6_local  (test_kind.py:42)
   ! refused:
       line 45: `isinstance(reading, T)` takes a class as T: `kind` is bound to no class at module level; write the class's name, a dotted name, or a tuple of them
     so none of its 1 case(s) runs
 test_k7_input  (test_kind.py:49)
   ! refused:
       line 51: `isinstance(reading, T)` takes a class as T: `kind` is bound to no class at module level; write the class's name, a dotted name, or a tuple of them
     so none of its 1 case(s) runs
 test_k8_typing  (test_kind.py:58)
   ! refused:
       line 60: `isinstance(reading, T)` takes a class as T: `typing.Mapping` is bound to no class at module level; write the class's name, a dotted name, or a tuple of them
     so none of its 1 case(s) runs
 test_k9_abc  (test_kind.py:64)
   ✓ test_k9_abc › isinstance(order.__dict__, collections.abc.Mapping)   {'total': 3}
 test_k10_no_type  (test_kind.py:70)
   ! refused:
       line 72: `isinstance(reading, T)` takes a class as T: `5` is no name or dotted name; write the class's name, a dotted name, or a tuple of them
     so none of its 1 case(s) runs
══ 23 cases: 10 passed · 0 failed · 13 refused · 0 blocked   (10 checks held) · seed 961387 · slowest test_k9_abc (test_kind.py:64) 0.01 s
```

</details>

<details><summary>the seeds on the pytest originals (<code>seeds.sh</code>)</summary>

```bash
#!/usr/bin/env bash
# Apply each seed to the COPY of a suite, run the original pytest test, then restore the copy.
# Usage: seeds.sh ; writes seeds.txt beside this script.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
P=/tmp/claude-1604-894c2b/corpus
V=/tmp/claude-probe-type-gate-68dc11/venvs
export PYTHONDONTWRITEBYTECODE=1
lg=tests/test_formatting.py::test_not_formattable_message
ck=tests/test_termui.py::test_progressbar_format_progress_line_with_show_func
run() { # suite, test, pythonpath
  (cd "$P/$1" && PYTHONPATH="$3" "$V/$1/bin/python" -m pytest -p no:cacheprovider -q "$2" 2>&1 | tail -15)
}
{
  echo "=== no seed"
  run loguru "$lg" "$P/loguru"
  run click "$ck" "$P/click/src"

  echo "=== S1 loguru: the plain path calls str.format and also wraps TypeError"
  sed -i 's/with try_formatting(KeyError, IndexError, AttributeError, ValueError):/with try_formatting(TypeError, KeyError, IndexError, AttributeError, ValueError):/; s/log_record\["message"\] = message.format(\*args, \*\*kwargs)/log_record["message"] = str.format(message, *args, **kwargs)/' "$P/loguru/loguru/_logger.py"
  git -C "$P/loguru" diff --stat
  run loguru "$lg" "$P/loguru"
  git -C "$P/loguru" checkout -q -- loguru/_logger.py

  echo "=== S2 click: format_pct drops its %"
  sed -i 's/return f"{int(self.pct \* 100): 4}%"\[1:\]/return f"{int(self.pct * 100): 4}"[1:]/' "$P/click/src/click/_termui_impl.py"
  git -C "$P/click" diff --stat
  run click "$ck" "$P/click/src"
  (cd "$P/click" && PYTHONPATH="$P/click/src" "$V/click/bin/python" -c 'from click._termui_impl import ProgressBar as B; b = B(tuple(range(10))); print(repr(b.format_pct()))')
  git -C "$P/click" checkout -q -- src/click/_termui_impl.py
  echo "=== format_pct and the line with no seed"
  (cd "$P/click" && PYTHONPATH="$P/click/src" "$V/click/bin/python" -c '
import click
p = click.progressbar(tuple(range(10)))
p.item_show_func = lambda item: item
p.current_item = None
with p:
    print(repr(p.format_progress_line()), repr(p.format_pct()))
p = click.progressbar(tuple(range(10)))
p.item_show_func = lambda item: item
p.current_item = "test"
with p:
    print(repr(p.format_progress_line()))
')
  git -C "$P/loguru" status --short
  git -C "$P/click" status --short
} >"$here/seeds.txt" 2>&1
```

</details>

<details><summary>the output of <code>seeds.sh</code></summary>

```text
=== no seed
..                                                                       [100%]
2 passed in 0.05s
..                                                                       [100%]
2 passed in 0.07s
=== S1 loguru: the plain path calls str.format and also wraps TypeError
 loguru/_logger.py | 4 ++--
 1 file changed, 2 insertions(+), 2 deletions(-)
    
>       assert isinstance(e.value.__cause__, TypeError if colors else AttributeError)
E       assert False
E        +  where False = isinstance(TypeError("descriptor 'format' for 'str' objects doesn't apply to a 'int' object"), <class 'AttributeError'>)
E        +    where TypeError("descriptor 'format' for 'str' objects doesn't apply to a 'int' object") = ValueError('The logging message could not be formatted with the provided arguments.\nCommon causes include:\n  - The m...\n  - Avoiding f-string in the logged message.\n  - Using `logger.bind()` for structured context instead of kwargs.\n').__cause__
E        +      where ValueError('The logging message could not be formatted with the provided arguments.\nCommon causes include:\n  - The m...\n  - Avoiding f-string in the logged message.\n  - Using `logger.bind()` for structured context instead of kwargs.\n') = <ExceptionInfo ValueError('The logging message could not be formatted with the provided arguments.\nCommon causes incl...iding f-string in the logged message.\n  - Using `logger.bind()` for structured context instead of kwargs.\n') tblen=5>.value

colors     = False
e          = <ExceptionInfo ValueError('The logging message could not be formatted with the provided arguments.\nCommon causes incl...iding f-string in the logged message.\n  - Using `logger.bind()` for structured context instead of kwargs.\n') tblen=5>
writer     = <function writer.<locals>.w at 0x70f39abf4cc0>

tests/test_formatting.py:266: AssertionError
=========================== short test summary info ============================
FAILED tests/test_formatting.py::test_not_formattable_message[False] - assert...
1 failed, 1 passed in 0.06s
=== S2 click: format_pct drops its %
 src/click/_termui_impl.py | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
..                                                                       [100%]
2 passed in 0.07s
'  0'
=== format_pct and the line with no seed

'  [------------------------------------]    0%' '  0%'

'  [------------------------------------]    0%  test'
```

</details>

