# A prototype of cases side by side

The branch `proto/1973-side-by-side` runs the cases of a module side by side, from the module's zygote.
It answers [purba can run the cases of a module side by side](https://github.com/kalonji-tools/purba/issues/1973).
The code is in `crates/`, as two commits on `main` at `8aad81aa`. Nobody reviewed it, and it has no test of its own.

Each file of `raw/` comes from a release wheel of `1456ac27`, on Linux with 22 processors and CPython 3.14.4, unless its name says another version.

| file in `raw/` | command | what it shows |
|---|---|---|
| `dial` | `dial.sh proto` | each way to set the count, and each line that refuses one |
| `speed`, `alone`, `turns`, `interrupt`, `second-interrupt`, `interrupt-at-the-prompt`, `refused-write`, `internal-error`, `limits`, `reload`, `big`, `descriptors`, `zygote-dies`, `under-pdb`, `killed`, `limit-at-the-prompt`, `refused-inputs` | `scenarios.sh proto` | one scenario each, on the module of `scenarios/` that the script names |
| `suite-at-1`, `suite-at-4`, `suite-3.12-at-1`, `suite-3.13-at-4` | `suite.sh` with `PURBA_CASES_AT_ONCE` set | the bats suite of `main`, which expects one case at a time |
| `rust` | `cargo test --workspace` | the Rust tests |
| `bench` | `bench.py` | the time of three modules at each count, beside `main`. Each module imports what purba imports in a case |
| `imports` | `imports.sh proto` | how many `.pyc` files each process opens, where the module imports nothing |
| `zygote-wait` | `zygote-wait/one.sh` | a defect of `main`, and the same runs with `zygote-wait/keeps.patch` |

`wheel.sh <tree> <name>` and `fault.sh <tree> <name>` build the wheels that the others take by name.
`fails.sh <run folder>` prints each failed test of a suite run.
`mac.sh <commit>` runs clippy for macOS on Linux. It gave exit 0 on `1456ac27`.
The scripts write to `/tmp/claude-1973`.

## Why tests of the suite fail

At 1, 9 tests of 1,286 fail. 4 of them quote the usage line, which now names `--cases-at-once`.
The other 5 count the variables whose name holds `PURBA`, and this run sets one more.

At 4, 90 tests fail. These tests expect one case at a time.

| tests | why |
|---|---|
| 50 | more cases had started at the interrupt, so fewer tests are unreached |
| 17 | a file that a case changed gets no line, which [side by side, purba charges no case with a changed file](https://github.com/kalonji-tools/purba/issues/1974) builds |
| 14 | a test reads what the test before it left, or the suite expects one order of the prompts, of the forks or of the end of the zygote |
| 9 | the same as at 1 |
