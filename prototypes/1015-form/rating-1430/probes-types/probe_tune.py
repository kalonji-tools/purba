"""Mistakes in `tune=[…]`, read with tune's cases.py. Each `# ✗` line is a mistake."""

from cases import case, use


def uid(value: int = 0) -> int:
    return value


def home(path: str = "/") -> str:
    return path


def dirs(uid: int = use(uid)) -> str:
    return f"/home/{uid}"


def test_data_dir(expected: str, dirs: str = use(dirs)) -> None:
    assert dirs == expected


def test_t(tune: int) -> None:
    assert tune == 3


ok = case(test_data_dir, expected="/home/0", tune=[use(uid, value=0)])
bad_value = case(test_data_dir, expected="/home/0", tune=[use(uid, value="0")])  # ✗
bare_fixture = case(test_data_dir, expected="/home/0", tune=[uid])  # ✗
number = case(test_data_dir, expected="/home/0", tune=[3])  # ✗
unreached = case(test_data_dir, expected="/home/0", tune=[use(home, path="/x")])  # ✗
positional = case(test_data_dir, [use(uid, value=0)], expected="/home/0")  # ✗
input_named_tune = case(test_t, tune=3)  # ✗
