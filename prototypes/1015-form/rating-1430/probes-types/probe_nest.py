"""Mistakes in a nested TUNE, read with nest's cases.py. Each `# ✗` line is a mistake."""

from cases import case, use


def uid(value: int = 0) -> int:
    return value


def name() -> str:
    return "x"


def dirs(uid: int = use(uid)) -> str:
    return f"/home/{uid}"


def test_data_dir(expected: str, dirs: str = use(dirs)) -> None:
    assert dirs == expected


ok = case(test_data_dir, expected="/home/0", dirs=use(dirs, uid=use(uid, value=0)))
bad_value = case(test_data_dir, expected="/home/0", dirs=use(dirs, uid=use(uid, value="0")))  # ✗
wrong_fixture = case(test_data_dir, expected="/home/0", dirs=use(dirs, uid=use(name)))  # ✗
positional = case(test_data_dir, use(dirs, uid=use(uid, value=0)), expected="/home/0")  # ✗
