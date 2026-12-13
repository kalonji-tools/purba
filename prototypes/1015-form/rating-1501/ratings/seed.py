"""Seed dogpile.cache's file of one version, in a copy of its folder, as the rater prompt says.

    python seed.py <version> <a|b-true|b-false> <folder>

(a) copies the case of `test_backend_delete` with the `lock_factory` arguments and no wrapper,
keeps its name, and gives the copy the arguments of the `ProxyBackend` case. (b) puts that case
under `if RUN_EXTRA:`, with `RUN_EXTRA` set at the top of the module. A version with no case seeds
its nearest unit: pytest a class, oxitest a parametrize row.
"""

import pathlib
import sys

FILE = "tests/dogpile/test_dbm_backend.py"
PYTEST_CLASS = '''class DBMBackendConditionTest(_GenericBackendTestSuite):
    backend = "dogpile.cache.dbm"

    config_args = {
        "arguments": {"filename": test_fname, "lock_factory": MutexLock}
    }
'''
PYTEST_PROXY = '''

class DBMBackendConditionTest(_GenericBackendTestSuite):
    backend = "dogpile.cache.dbm"

    config_args = {
        "arguments": {"filename": test_fname, "lock_factory": MutexLock},
        "wrap": [ProxyBackend],
    }
'''
OXI_ROW = '    "condition": BackendCase(config_args={"arguments": {"lock_factory": MutexLock}}),\n'
OXI_PROXY = '    "condition": BackendCase(\n        config_args={"arguments": {"lock_factory": MutexLock}, "wrap": [ProxyBackend]}\n    ),\n'
OXI_END = '        config_args={"arguments": {"rw_lockfile": False, "dogpile_lockfile": False}}\n    ),\n}\n'
CASE = {
    "runs": "condition_delete = case(test_backend_delete, backend=use(DBMBackendConditionTest))\n",
    "refuses": "DBMBackendConditionTest_delete = case(test_backend_delete, config_args=condition_config)\n",
}
PROXY = {
    "runs": "condition_delete = case(test_backend_delete, backend=use(DBMBackendProxyTest))\n",
    "refuses": "DBMBackendConditionTest_delete = case(test_backend_delete, config_args=proxy_config)\n",
}


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"the seed's anchor moved: {old[:50]!r}"
    return text.replace(old, new)


def indent(block: str) -> str:
    return "".join(f"    {line}" if line.strip() else line for line in block.splitlines(True))


def seed(version: str, which: str, text: str) -> str:
    flag = "RUN_EXTRA = True\n" if which == "b-true" else "RUN_EXTRA = False\n"
    if version == "pytest":
        if which == "a":
            return text + PYTEST_PROXY
        return once(text, PYTEST_CLASS, flag + "\nif RUN_EXTRA:\n\n" + indent(PYTEST_CLASS))
    if version == "oxitest":
        if which == "a":
            return once(text, OXI_END, OXI_END[:-2] + OXI_PROXY + "}\n")
        text = once(text, OXI_ROW, "")
        row = OXI_ROW.strip().removesuffix(",").replace('"condition": ', "", 1)
        return once(text, OXI_END, OXI_END + f'\n{flag}if RUN_EXTRA:\n    CASES["condition"] = {row}\n')
    if which == "a":
        return text + "\n" + PROXY[version]
    return once(text, CASE[version], flag + "if RUN_EXTRA:\n    " + CASE[version])


if __name__ == "__main__":
    version, which, folder = sys.argv[1:]
    path = pathlib.Path(folder) / FILE
    path.write_text(seed(version, which, path.read_text()))
