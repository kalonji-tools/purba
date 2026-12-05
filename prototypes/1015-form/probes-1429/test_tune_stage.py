"""A stage as the value of a TUNE: `use(badge, signed=use(bob))` and `use(badge, signed=bob.product)`.
A stage reached through a TUNE runs first, with its checks, as one taken by `use(stage)` does."""

from __future__ import annotations

from dataclasses import dataclass

from cases import case, use


@dataclass
class Club:
    members: list[str]


@dataclass
class Signed:
    club: Club
    name: str


# ── the stages ──────────────────────────


def test_join(name: str, members: list[str]) -> Signed:
    """ann PASS, bob PASS, wrong FAIL: a stage checks its own act and hands on its product."""
    club = Club([])
    club.members.append(name)
    assert club.members == members
    return Signed(club, name)


ann = case(test_join, name="ann", members=["ann"])
bob = case(test_join, name="bob", members=["bob"])
wrong = case(test_join, name="zed", members=["nobody"])


def test_join_quietly(name: str) -> Signed:
    """REFUSED: a stage with no check."""
    club = Club([])
    club.members.append(name)
    return Signed(club, name)


quiet = case(test_join_quietly, name="cy")


def test_join_only(name: str) -> None:
    """PASS: a test that returns nothing; it cannot be a stage."""
    club = Club([])
    club.members.append(name)
    assert club.members == [name]


dee = case(test_join_only, name="dee")


# ── a fixture whose input is a stage, and one above it ────────


def badge(signed: Signed = use(ann)) -> str:
    return f"{signed.name} of {len(signed.club.members)}"


def card(badge: str = use(badge)) -> str:
    return f"[{badge}]"


def test_badge(text: str, badge: str = use(badge)) -> None:
    """plain PASS, by_use PASS, by_product PASS, after_wrong BLOCKED, after_quiet BLOCKED. Says "wrong (test_tune_stage.py:35) through badge, which failed" Says "quiet (test_tune_stage.py:45) through badge, which was refused" """
    assert badge == text


plain = case(test_badge, text="ann of 1")
by_use = case(test_badge, text="bob of 1", badge=use(badge, signed=use(bob)))
by_product = case(test_badge, text="bob of 1", badge=use(badge, signed=bob.product))
after_wrong = case(test_badge, text="zed of 1", badge=use(badge, signed=use(wrong)))
after_quiet = case(test_badge, text="cy of 1", badge=use(badge, signed=use(quiet)))


def test_card(text: str, card: str = use(card)) -> None:
    """deep_plain PASS, deep_bob PASS: a stage two fixtures below the test, set by nesting."""
    assert card == text


deep_plain = case(test_card, text="[ann of 1]")
deep_bob = case(test_card, text="[bob of 1]", card=use(card, badge=use(badge, signed=use(bob))))


def quiet_badge(signed: Signed = use(quiet)) -> str:
    return f"{signed.name} of {len(signed.club.members)}"


def test_quiet_badge(badge: str = use(quiet_badge)) -> None:
    """BLOCKED: a stage as a fixture's default, with no TUNE. Says "quiet (test_tune_stage.py:45) through quiet_badge, which was refused" """
    assert badge == "cy of 1"


def wrong_badge(signed: Signed = use(wrong)) -> str:
    return f"{signed.name} of {len(signed.club.members)}"


def test_wrong_badge(text: str, badge: str = use(wrong_badge)) -> None:
    """kept BLOCKED, replaced PASS: a TUNE that replaces a stage default takes that stage out of the case."""
    assert badge == text


kept = case(test_wrong_badge, text="zed of 1")
replaced = case(test_wrong_badge, text="bob of 1", badge=use(wrong_badge, signed=use(bob)))


def test_badge_after_dee(text: str, badge: str = use(badge)) -> None:
    """REFUSED: test_join_only returns nothing, so it is no stage. Says "takes signed from use(<the case at line 55>) through badge, and test_join_only returns nothing" """
    assert badge == text


after_dee = case(test_badge_after_dee, text="dee of 1", badge=use(badge, signed=use(dee)))  # type: ignore[arg-type]
