import sys

HOOK = sys.breakpointhook


def three() -> int:
    return 3


def held() -> str:
    return "back" if sys.breakpointhook is HOOK else "changed"


def hook() -> None:
    sys.breakpointhook = lambda: "hooked"
