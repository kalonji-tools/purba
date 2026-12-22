## Probe: a reset at the top of a module that raises, on a wheel of `main`'s code

Does a call of a reset function at the top of a module that raises print what a bare `raise` at the top prints? [The probe of the issue that decided the reset, 3](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096) measured only the bare `raise`.

A wheel built by `mise run build` from `5a2c355e`, the head of this pull request. Its code is that of `main` at `74bd5cb6`: `git diff 3088186f 5a2c355e -- crates Cargo.toml Cargo.lock pyproject.toml purba.pyi` is empty. CPython 3.13.13 (GIL build), Linux. Each folder holds `pyproject.toml` with `[tool.purba]` and the `registry.py` of that probe. `probe.sh <wheel>`, below, runs `purba test_*.py` in each folder, with the folder on `PYTHONPATH`.

| the top of the module | what purba prints | exit |
|---|---|--:|
| `raise RuntimeError("no registry")` | `test_raises.py project error: RuntimeError: no registry`, then `blocked: test_raises.py did not load` for each test | 4 |
| `reset_registry()`, a function whose body raises `RuntimeError("no registry")` | `test_call_raises.py project error: RuntimeError: no registry`, then `blocked: test_call_raises.py did not load` for each test | 4 |

The two lines are the same. Neither names a line of the module, and the second does not name `reset_registry`.

<details>
<summary>The output</summary>

```text
python 3.13.13
== bare/test_raises.py
import registry

raise RuntimeError("no registry")


def test_ann() -> None:
    registry.register("ann")
    assert registry.names() == ["ann"]


def test_bob() -> None:
    registry.register("bob")
    assert registry.names() == ["bob"]
-- purba output:
test_raises.py project error: RuntimeError: no registry
test_raises.py::test_ann blocked: test_raises.py did not load
test_raises.py::test_bob blocked: test_raises.py did not load
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q
exit 4
== call/test_call_raises.py
import registry


def reset_registry() -> None:
    raise RuntimeError("no registry")


reset_registry()


def test_ann() -> None:
    registry.register("ann")
    assert registry.names() == ["ann"]


def test_bob() -> None:
    registry.register("bob")
    assert registry.names() == ["bob"]
-- purba output:
test_call_raises.py project error: RuntimeError: no registry
test_call_raises.py::test_ann blocked: test_call_raises.py did not load
test_call_raises.py::test_bob blocked: test_call_raises.py did not load
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q
exit 4
```

</details>

<details>
<summary><code>probe.sh</code></summary>

```bash
#!/usr/bin/env bash
# What a test module prints on main when its top raises: a bare `raise`
# (the control, as probe 3 of the issue that decided the reset), and a call
# of a reset function that raises (what the record claims).
# Usage: probe.sh <wheel>
set -u
here=$(cd "$(dirname "$0")" && pwd)
wheel=$1
venv=$here/venv
[ -d "$venv" ] || uv venv -q -p 3.13.13 "$venv"
uv pip install -q -p "$venv/bin/python" --reinstall "$wheel"
"$venv/bin/python" -c 'import sys; print("python", sys.version.split()[0])'

run() { # folder
  echo "== $1/$(ls "$here/$1" | grep '^test_')"
  sed -n '1,200p' "$here/$1"/test_*.py
  echo "-- purba output:"
  (cd "$here/$1" && PYTHONPATH="$here/$1" "$venv/bin/purba" test_*.py; echo "exit $?")
}

mkdir -p "$here/bare" "$here/call"
for d in bare call; do
  printf '[tool.purba]\n' >"$here/$d/pyproject.toml"
  cat >"$here/$d/registry.py" <<'EOF'
_names: list[str] = ["builtin"]


def register(name: str) -> None:
    _names.append(name)


def names() -> list[str]:
    return list(_names)
EOF
done

cat >"$here/bare/test_raises.py" <<'EOF'
import registry

raise RuntimeError("no registry")


def test_ann() -> None:
    registry.register("ann")
    assert registry.names() == ["ann"]


def test_bob() -> None:
    registry.register("bob")
    assert registry.names() == ["bob"]
EOF

cat >"$here/call/test_call_raises.py" <<'EOF'
import registry


def reset_registry() -> None:
    raise RuntimeError("no registry")


reset_registry()


def test_ann() -> None:
    registry.register("ann")
    assert registry.names() == ["ann"]


def test_bob() -> None:
    registry.register("bob")
    assert registry.names() == ["bob"]
EOF

run bare
run call
```

</details>

Assisted-by: Claude:claude-opus-5-5
