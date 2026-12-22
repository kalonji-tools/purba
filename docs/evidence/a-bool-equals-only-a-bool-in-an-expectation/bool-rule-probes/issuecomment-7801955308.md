**Probe: the red run of step 1, at `2574c836`.**

The checkout holds `2574c836` with no other change, before and after each command. `2574c836` changes only tests: the two files under `src/` change only their test modules. So the wheel that `maturin build` gives at `2574c836` holds the code of `d4921d8d`. It is installed in a new venv, and `bats` runs with that venv first on `PATH`.

Each test fails for the reason of step 1.

- **The Rust tests do not compile.** `Shown::Values` has no field `why`. `cargo check --all-targets --keep-going` names each of the five test targets. `mise run test:rust` stops at the first target that does not compile.
- **`tests/kinds.bats` fails.** Python's own `==` holds `True == 1`, so `test_count`, `test_rows` and `test_created` pass, and no `why` line prints. `test_half` and `test_not` print as the case expects.

The output of `bats` leaves out the two header lines of the `diff`, which name a temporary file. `…` stands for the folders of the checkout and of the Python install. Each command runs under `mise exec`.

```text
$ git log --oneline -2
2574c836 test(assertion): expect that a bool never equals a number (#1598)
d4921d8d refactor: keep each process's code in files of its own (#1589)
$ git status --short
$ mise run test:rust >test-rust.txt 2>&1; echo "mise run test:rust: exit $?"
mise run test:rust: exit 101
$ grep -E '^error' test-rust.txt | sort | uniq -c
      1 error: could not compile `purba-reporting` (lib test) due to 2 previous errors
      2 error[E0559]: variant `Shown::Values` has no field named `why`
$ cargo check --all-targets --keep-going >keep-going.txt 2>&1; echo "exit $?"
exit 101
$ grep -E '^error' keep-going.txt | sort | uniq -c
      1 error: could not compile `purba-assertion` (test "load") due to 2 previous errors
      1 error: could not compile `purba-dispatch` (test "hand") due to 2 previous errors
      1 error: could not compile `purba-execution` (lib test) due to 2 previous errors
      1 error: could not compile `purba-execution` (test "run") due to 1 previous error
      1 error: could not compile `purba-reporting` (lib test) due to 2 previous errors
      1 error[E0026]: variant `purba_errors::Shown::Values` does not have a field named `why`
      2 error[E0559]: variant `purba_errors::Shown::Values` has no field named `why`
      6 error[E0559]: variant `Shown::Values` has no field named `why`
$ grep -A3 -E '^error\[' keep-going.txt | grep -E '^ *--> ' | sort
    --> crates/assertion/tests/load.rs:1099:13
   --> crates/assertion/tests/load.rs:619:25
   --> crates/dispatch/tests/hand.rs:116:29
   --> crates/dispatch/tests/hand.rs:390:13
   --> crates/execution/src/frame.rs:762:29
   --> crates/execution/src/frame.rs:770:29
  --> crates/execution/tests/run.rs:27:13
    --> crates/reporting/src/lib.rs:1426:25
   --> crates/reporting/src/lib.rs:490:17
$ maturin build --quiet >maturin.txt 2>&1; echo "maturin build: exit $?"
maturin build: exit 0
$ cat maturin.txt
🐍 Found CPython 3.12 at …/python/3.12.14/bin/python3
🔗 Found pyo3 bindings with abi3-py3.12 support
📡 Using build options features from pyproject.toml
📖 Found type stub file at purba.pyi
📦 Built wheel for abi3 Python ≥ 3.12 to …/target/wheels/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
$ python -m venv --clear "$venv"
$ "$venv/bin/python" -m pip install --quiet --force-reinstall --no-index --find-links target/wheels purba; echo "pip install: exit $?"
pip install: exit 0
$ PATH="$venv/bin:$PATH" bats -f "a bool never equals" tests/kinds.bats
1..1
not ok 1 a bool never equals a number in an expectation, and the line under the reading says why
# (in test file tests/kinds.bats, line 269)
#   `diff -u - <(printf '%s\n' "${output}") <<'LINES'' failed
# @@ -1,22 +1,10 @@
# -test_bool.py::test_count failed
# -    assert count == 1
# -      expected  1
# -      reading   True
# -      why       a bool is not an int
# -test_bool.py::test_rows failed
# -    assert rows == [1]
# -      expected  [1]
# -      reading   [True]
# -      why       [0]: a bool is not an int
# -test_bool.py::test_created failed
# -    assert created == True
# -      expected  True
# -      reading   1
# -      why       an int is not a bool
# +test_bool.py::test_count passed
# +test_bool.py::test_rows passed
# +test_bool.py::test_created passed
#  test_bool.py::test_half passed
#  test_bool.py::test_not failed
#      assert count != 1
#        expected  != 1
#        reading   True
# -5 cases: 1 passed, 4 failed
# -rerun 4 failed: purba @.purba/failed.q
# +5 cases: 4 passed, 1 failed
# +rerun 1 failed: purba @.purba/failed.q
$ git status --short
```

Assisted-by: Claude:claude-opus-5-5
