## Probe: each pin of ruff, on the three modules and on purba's own tests

Each run is on a clone of `main` at `537a9e2d`, on Linux, with an installed `purba`.
No 3.14t interpreter ran: the probe's wheel is `abi3`, and uv refuses it for `cp314t`.

### The crates and their ruff tags

Each crate's `.cargo_vcs_info.json` names a commit, and `git ls-remote --tags https://github.com/astral-sh/ruff` names its tag.

```
0.0.17 5b27c1cc 0.17.0  rust-version 1.97  TAB_SIZE: u32 = 2
0.0.18 4683270c 0.17.1  rust-version 1.97  TAB_SIZE: u32 = 2
0.0.19 30516b42 0.17.2  rust-version 1.97  TAB_SIZE: u32 = 2
0.0.20 ba65abf8 0.17.3  rust-version 1.97  TAB_SIZE: u32 = 2
0.0.21 05cdc36a 0.17.4  rust-version 1.97  TAB_SIZE: u32 = 2
0.0.22 c91de8a0 0.17.5  rust-version 1.97  TAB_SIZE: u32 = 2
0.0.23 a7ba68b4 0.17.6  rust-version 1.98  TAB_SIZE: u32 = 2
```

`stacker` is a plain dependency of `ruff_python_parser` up to `0.0.18`. From `0.0.19` it is `optional = true`, behind the feature `stacker`.
The toolchain is `rustc 1.102.0-nightly (5f4effd57 2026-11-13)`.

### The modules

```
$ cat -A test_match.py
m = 1; match = 2$
def test_one():$
    assert m == 1$
$ cat -A test_reraise.py
def reraise():$
    try:$
        raise ValueError$
    except ValueError:$
        raise;$
$
$
def test_one():$
    assert 1 == 1$
$ cat -A test_tabs.py
x = 1$
if x:$
 ^I ^Ipass$
  ^I^Ipass$
def test_one():$
    assert x == 1$
```

`compile()` passes each one on 3.12.15, 3.13.13, 3.14.4 and 3.14.10t:

```
$ uv run --no-project -p 3.12 python -I -c "import sys; compile(open(sys.argv[1],'rb').read(), sys.argv[1], 'exec')" test_tabs.py
```

In the clone, `-p 3.14` finds the free-threaded 3.14.10 (`Py_GIL_DISABLED` 1), so 3.14.4 ran by its path.

### purba at each pin

The probe raises the four pins in `Cargo.toml`, runs `cargo update -p` on the four crates, and runs `maturin build`.
It installs the wheel with `uv pip install --no-cache --reinstall`. A first run without `--no-cache` installed the wheel of `0.0.17` at each pin. The hash of the installed `.so` now differs at each pin: `e16e3c50b8f5`, `5cba24070db6`, `3619006ecaca`.

```
pin     CPython  test_match.py                    test_reraise.py                  test_tabs.py
0.0.17  3.12     project error, exit 4 (1)        project error, exit 4 (2)        project error, exit 4 (3)
0.0.17  3.14.4   project error, exit 4 (1)        project error, exit 4 (2)        project error, exit 4 (3)
0.0.21  3.12     test_one passed, exit 0          -                                project error, exit 4 (3)
0.0.23  3.12     test_one passed, exit 0          test_one passed, exit 0          project error, exit 4 (3)
0.0.23  3.14.4   test_one passed, exit 0          test_one passed, exit 0          project error, exit 4 (3)
```

1. `test_match.py project error: SyntaxError: Compound statements are not allowed on the same line as simple statements`, then `0 cases; 1 project error`
2. `test_reraise.py project error: SyntaxError: Expected an expression`, then `0 cases; 1 project error`
3. `test_tabs.py project error: SyntaxError: unindent does not match any outer indentation level`, then `0 cases; 1 project error`

3.13 gives the same lines as 3.12 for `test_match.py` and `test_tabs.py`, at `0.0.17`, `0.0.21` and `0.0.23`. `test_reraise.py` did not run on 3.13.

### ruff 0.17.6 and CPython on `test_tabs.py`

```
$ uvx ruff@0.17.6 check --isolated --no-cache test_tabs.py
invalid-syntax: unindent does not match any outer indentation level
 --> test_tabs.py:4:1
Found 1 error.
$ uv run --no-project -p 3.12 python -I -c "import sys,ast; ast.parse(open('test_tabs.py','rb').read()); print(sys.version.split()[0], 'ast.parse ok')"
3.12.15 ast.parse ok
$ uv run --no-project -p 3.14 python -I -c "import sys,ast; ast.parse(open('test_tabs.py','rb').read()); print(sys.version.split()[0], 'ast.parse ok')"
3.14.10 ast.parse ok
```

ruff counts a tab to the next multiple of 2 columns ([`indentation.rs` L38](https://github.com/astral-sh/ruff/blob/0.17.6/crates/ruff_python_parser/src/lexer/indentation.rs#L38)). CPython counts it to the next multiple of 8 ([`state.c` L9](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/state.c#L9), [`lexer.c` L526](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L526)). Each also counts a tab as 1 character, and refuses a line where the two counts disagree.
Line 3 is at column 16 for CPython and 4 for ruff. Line 4 is at column 16 for CPython and 6 for ruff. Each line holds 4 characters.

### purba's Rust tests at `0.0.23`

```
$ cargo test -q -p purba-parsing --test parse          # 0.0.23, stacker off
thread 'test_deep_broken.py' (3672346) has overflowed its stack
fatal runtime error: stack overflow, aborting
  process didn't exit successfully: `…/parse-ef9649a693701a91 --quiet` (signal: 6, SIGABRT: process abort signal)
$ cargo test -q -p purba-parsing --test parse          # 0.0.23, features = ["stacker"]
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s
$ cargo test -q -p purba-parsing --test parse          # 0.0.17, the control
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s
$ cargo test -q --all-targets                          # 0.0.23, features = ["stacker"]
```

Each `test result` line of the last run reads `ok`, and no line reads `FAILED`.
`LD_LIBRARY_PATH` held the `LIBDIR` of the Python that `mise` resolves, as `mise run test:rust` sets it.

### The lock and the gates at `0.0.23`, with `stacker`

```
$ cargo update -p ruff_python_parser -p ruff_python_ast -p ruff_text_size -p ruff_source_file
      Adding fastrand v2.5.0
    Removing getrandom v0.2.17
    Updating phf v0.11.3 -> v0.14.0
    Updating phf_codegen v0.11.3 -> v0.14.0
    Updating phf_generator v0.11.3 -> v0.14.0
    Updating phf_shared v0.11.3 -> v0.14.0
    Removing ppv-lite86 v0.2.21
    Removing rand v0.8.8
    Removing rand_chacha v0.3.1
    Removing rand_core v0.6.4
    Updating ruff_python_ast v0.0.17 -> v0.0.23
    Updating ruff_python_parser v0.0.17 -> v0.0.23
    Updating ruff_python_trivia v0.0.17 -> v0.0.23
    Updating ruff_source_file v0.0.17 -> v0.0.23
    Updating ruff_text_size v0.0.17 -> v0.0.23
    Updating ruff_unicode_names2 v0.0.17 -> v0.0.23
    Updating ruff_unicode_names2_generator v0.0.17 -> v0.0.23
    Removing wasi v0.11.1+wasi-snapshot-preview1
    Removing zerocopy v0.8.63
    Removing zerocopy-derive v0.8.63
$ mise run lint:licences
licenses ok
$ mise run lint:crates
An entry is refused when its version differs from the version the lock holds, because its levels judge one version. Judge the whole entry again for the locked version.
  ruff_python_ast: the entry judges 0.0.17, and the workspace locks 0.0.23
  ruff_python_parser: the entry judges 0.0.17, and the workspace locks 0.0.23
  ruff_source_file: the entry judges 0.0.17, and the workspace locks 0.0.23
  ruff_text_size: the entry judges 0.0.17, and the workspace locks 0.0.23
[lint:crates] ERROR task failed
```

The 9 `pub fn parse…` of `ruff_python_parser`'s `lib.rs` have the same names at `0.0.17` and `0.0.23`.

<details><summary><code>probe.sh</code></summary>

```bash
#!/usr/bin/env bash
# Build purba at each ruff pin, then run it on each probe module on each CPython.
# Usage: probe.sh <pin>...   e.g. probe.sh 17 21 23
set -uo pipefail
S=<scratchpad>/p1144
R=$S/purba
cd "$R"
for pin in "$@"; do
  git checkout -q -- Cargo.toml Cargo.lock
  sed -i "s/^\(ruff_[a-z_]*\) = \"=0\.0\.17\"/\1 = \"=0.0.${pin}\"/" Cargo.toml
  echo "### pin 0.0.${pin}: $(grep -c "=0.0.${pin}\"" Cargo.toml) lines raised"
  if ! mise exec -- cargo update -q -p ruff_python_parser -p ruff_python_ast -p ruff_text_size -p ruff_source_file 2>"$S/update-$pin.log"; then
    echo "cargo update failed"; tail -5 "$S/update-$pin.log"; continue
  fi
  rm -rf target/wheels
  if ! mise exec -- maturin build --quiet >"$S/build-$pin.log" 2>&1; then
    echo "build failed"; grep -E '^error' -A6 "$S/build-$pin.log" | head -40; continue
  fi
  ls target/wheels
  whl_so=$(for w in target/wheels/*.whl; do unzip -p "$w" '*.so'; done | sha256sum | cut -c1-12)
  for py in 3.12 3.13 3.14 3.14t; do
    v=$S/venv-$pin-$py
    rm -rf "$v"
    mise exec -- uv venv -q -p "$py" "$v" >"$S/venv-$pin-$py.log" 2>&1 || { echo "$py: venv failed"; tail -3 "$S/venv-$pin-$py.log"; continue; }
    mise exec -- uv pip install -q --no-cache --reinstall -p "$v/bin/python" --no-index --find-links target/wheels purba >"$S/install-$pin-$py.log" 2>&1 || { echo "$py: install failed"; tail -5 "$S/install-$pin-$py.log"; continue; }
    inst_so=$(cat $(find "$v" -name '*.so' -path '*purba*') | sha256sum | cut -c1-12)
    echo "$py wheel-so=$whl_so installed-so=$inst_so"
    for f in test_match.py test_raise.py test_tabs.py; do
      d=$(mktemp -d "$S/run.XXXX")
      cp "$S/mods/$f" "$d/"
      out=$(cd "$d" && "$v/bin/purba" "$f" 2>&1); code=$?
      echo "$py $f exit=$code"
      printf '%s\n' "$out" | sed 's/^/    /'
      rm -rf "$d"
    done
  done
done
git checkout -q -- Cargo.toml Cargo.lock
```

Its `unzip` line failed (no `unzip` on the host), so the hash of the `.so` came from the installed file alone. On 3.14 and 3.14t, `uv pip install` refused the `abi3` wheel for `cp314t`. A second run named the path of CPython 3.14.4. `test_raise.py`, the first form of the `raise;` module, re-raises inside its test, and prints `raised: ValueError` at `0.0.21` and `0.0.23`. `test_reraise.py` replaced it in the table.

</details>

The scripts are in the session's scratchpad, and are not committed.

Assisted-by: Claude:claude-opus-5-5
