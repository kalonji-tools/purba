"""A test with cases whose parameter has a value for its default, not a `use(…)`. A case may leave it
out or set it, under each form: FORM_DEFAULTS=none refuses a `use(…)` default alone."""

from __future__ import annotations

from cases import case


def attempts(tries: int) -> list[int]:
    return list(range(1, tries + 1))


def test_retry(expected: int, tries: int = 3) -> None:
    assert len(attempts(tries)) == expected, "one attempt per try"


tries_left_out = case(test_retry, expected=3)
tries_set = case(test_retry, expected=5, tries=5)
