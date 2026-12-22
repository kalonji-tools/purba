## Probes for the records, on `de5cd02b`

`de5cd02b` is the commit of the code. It is not pushed yet, because the run of `f62321b9` has not ended. Each probe ran on a clone of it, Linux. The script is in the folded block below.

**1. A t-string that chains 6,000 operators.** A wheel built with `mise run build`, run on CPython 3.12.14:

```
$ purba test_t.py   # x = t"{ + 6,000 - + x}"
test_t.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
0 cases; 1 project error
exit 4
```

CPython, `compile(source, path, "exec")`:

```
3.12.14    SyntaxError: invalid syntax 1:6
3.13.13    SyntaxError: invalid syntax 1:6
3.14.4     MemoryError: Parser stack overflowed - Python source too complex to parse
3.14.10t   MemoryError: Parser stack overflowed - Python source too complex to parse
```

**2. The stack that a target of 5,999 `-` needs.** A test added to `parse.rs` for the probe alone parses `def test_deep():` / `-`×5,999 `x = 1` / `assert 1 == 1` on a thread of the given stack:

```
profile  256 KiB                          512 KiB                          1 MiB
───────  ───────────────────────────────  ───────────────────────────────  ─────────────────────────────────────
debug    has overflowed its stack         has overflowed its stack         SyntaxError: Invalid assignment target
release  SyntaxError: Invalid assignment  SyntaxError: Invalid assignment  SyntaxError: Invalid assignment target
         target                           target
```

**3. `test_deep_broken.py`, now `a ** -`×20,000 and then `def test_one(:`.** `cargo test -p purba-parsing --test parse a_module_that_nests_deeper_than_its_stack_and_does_not_parse_frees_its_tree`:

```
with features = ["stacker"]      test result: ok. 1 passed
without it                       thread 'test_deep_broken.py' has overflowed its stack
                                 fatal runtime error: stack overflow, aborting
```

<details><summary>The full output</summary>

```
head: de5cd02b fix: refuse a module whose chain of operators reaches 6,000 (#1192)

== 1. the wheel on a t-string that chains 6,000 operators
$ purba test_t.py   # x = t"{ + 6,000 - + x}"
test_t.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
0 cases; 1 project error
exit 4

== 2. the stack that a target of 5,999 - needs
$ PROBE_STACK=262144 cargo test -q  -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture
thread '<unknown>' (2424072) has overflowed its stack
$ PROBE_STACK=524288 cargo test -q  -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture
thread '<unknown>' (2424142) has overflowed its stack
$ PROBE_STACK=1048576 cargo test -q  -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture
stack 1048576: Some("SyntaxError: Invalid assignment target")
$ PROBE_STACK=262144 cargo test -q --release -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture
stack 262144: Some("SyntaxError: Invalid assignment target")
$ PROBE_STACK=524288 cargo test -q --release -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture
stack 524288: Some("SyntaxError: Invalid assignment target")
$ PROBE_STACK=1048576 cargo test -q --release -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture
stack 1048576: Some("SyntaxError: Invalid assignment target")

== 3. test_deep_broken.py (a ** - x 20,000, then def test_one(:), with and without stacker
$ cargo test -p purba-parsing --test parse a_module_that_nests_deeper_than_its_stack_and_does_not_parse_frees_its_tree
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.13s
$ (Cargo.toml: ruff_python_parser without features = ["stacker"]) cargo test -p purba-parsing --test parse a_module_that_nests_deeper_than_its_stack_and_does_not_parse_frees_its_tree
20:ruff_python_parser = { version = "=0.0.23" }
thread 'test_deep_broken.py' (2426752) has overflowed its stack
fatal runtime error: stack overflow, aborting
error: test failed, to rerun pass `-p purba-parsing --test parse`
?? test_t.py
```

</details>

<details><summary>The script</summary>

```bash
#!/usr/bin/env bash
# Probes for the records of PR 1199, on a clone at the head given as $1.
# Prints each command and its output.
set -u
S=<a scratch folder>
W=<the worktree of the pull request>
C=$S/probe1199
rm -rf "${C:?}"
git clone -q --shared "$W" "$C"
cd "$C" || exit 1
git checkout -q "$1"
echo "head: $(git log -1 --format='%h %s')"
mise trust -q . 2>/dev/null
LD_LIBRARY_PATH=$(mise exec -- python -c 'import sysconfig; print(sysconfig.get_config_var("LIBDIR"))')
export LD_LIBRARY_PATH

echo
echo "== 1. the wheel on a t-string that chains 6,000 operators"
mise run build >/dev/null 2>&1 || echo "build failed"
uv venv -q -p "$HOME/.local/share/uv/python/cpython-3.12.14-linux-x86_64-gnu/bin/python3.12" "$C/.venv-probe"
uv pip install -q -p "$C/.venv-probe/bin/python" target/wheels/*.whl
printf 'x = t"{%sx}"\n' "$(printf -- '-%.0s' {1..6000})" >"$C/test_t.py"
echo '$ purba test_t.py   # x = t"{ + 6,000 - + x}"'
"$C/.venv-probe/bin/purba" "$C/test_t.py" 2>&1 | sed "s#$C/##"
echo "exit ${PIPESTATUS[0]}"

echo
echo "== 2. the stack that a target of 5,999 - needs"
cat >>crates/parsing/tests/parse.rs <<'EOF'

#[test]
fn probe_stack_of_a_target_one_short() {
    let size: usize = std::env::var("PROBE_STACK").unwrap().parse().unwrap();
    let text = format!("def test_deep():\n    {}x = 1\n    assert 1 == 1\n", "-".repeat(5_999));
    let path = write("probe_stack.py", &text);
    let got = thread::Builder::new()
        .stack_size(size)
        .spawn(move || purba_parsing::parse(&path).err().map(|e| e.to_string()))
        .unwrap()
        .join()
        .unwrap();
    eprintln!("stack {size}: {got:?}");
}
EOF
for prof in "" "--release"; do
  for k in 256 512 1024; do
    echo "\$ PROBE_STACK=$((k * 1024)) cargo test -q ${prof} -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture"
    PROBE_STACK=$((k * 1024)) mise exec -- cargo test -q $prof -p purba-parsing --test parse probe_stack_of_a_target_one_short -- --nocapture 2>&1 |
      grep -E '^stack [0-9]|overflowed its stack' | head -1
  done
done
git checkout -q crates/parsing/tests/parse.rs

echo
echo "== 3. test_deep_broken.py (a ** - x 20,000, then def test_one(:), with and without stacker"
T=a_module_that_nests_deeper_than_its_stack_and_does_not_parse_frees_its_tree
echo "\$ cargo test -p purba-parsing --test parse $T"
mise exec -- cargo test -q -p purba-parsing --test parse "$T" 2>&1 | grep -E 'test result|overflowed|SIGABRT|error:' | head -3
sed -i 's/, features = \["stacker"\]//' Cargo.toml
echo "\$ (Cargo.toml: ruff_python_parser without features = [\"stacker\"]) cargo test -p purba-parsing --test parse $T"
grep -n 'ruff_python_parser =' Cargo.toml
mise exec -- cargo test -q -p purba-parsing --test parse "$T" 2>&1 | grep -E 'test result|overflowed|SIGABRT|error:' | head -3
git checkout -q Cargo.toml Cargo.lock
git status --short
```

</details>

Assisted-by: Claude:claude-opus-5-5
