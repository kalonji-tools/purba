## Design spec

This replaces [the first spec](https://github.com/kalonji-tools/purba/issues/535#issuecomment-6152477386). The decision is unchanged, and one claim in it was false.

- **The records lint does not refuse a Reach pattern that matches no tracked file.** It reports the pattern and exits 0, as it does today for `*.py` in the Reach of the gate record. The first spec kept `tests/**` out of the Reach for that reason. The person chose to put `tests/**` in the Reach now.

bats runs the end-to-end test against the `purba` command that the wheel installs.
The test lives in `tests/`, a mise task runs it locally, and Build runs it on every arm of the wheel matrix except Windows.
It stays outside purba after purba can run its own tests.

A [prototype](https://github.com/kalonji-tools/purba/tree/proto-535-wheel-test) and [its probe](https://github.com/kalonji-tools/purba/pull/544) ran this design, with a stub `_main` that prints the expected lines.

### What runs the test

- **bats runs the installed command.** `run --separate-stderr purba test_a.py` crosses the console script and the wheel. A cargo test that calls `_main` in-process skips both.
- **The test stays outside purba.** When purba runs purba's own tests, [purba writes its scripts in bash until purba can test them](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-writes-its-scripts-in-bash-until-purba-can-test-them.md#decision-outcome) moves the scripts to Python. This test does not move, because a broken purba could report it as passed.

### Where it lives

```
tests/
├── skeleton.bats
└── skeleton/
    ├── test_a.py   test_one passes, test_two fails, test_three is unknown
    └── test_b.py   leaves the file $PURBA_SENTINEL names, then raises
```

- **The test runs `purba test_a.py` from inside `tests/skeleton/`**, so each line starts `test_a.py::`.
- **`test:shell` never reads `tests/`.** It runs `bats` over `scripts/test` only. `lint:shell` reads every `*.bats`, so shellcheck and shfmt read the test from its first commit.

### What the test checks

One run, and three checks in one test:

1. stdout matches the four lines of [a tester runs purba on one module](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) exactly, through `diff -u`
2. the exit code is 1
3. the sentinel file is absent

- **The sentinel catches an import that purba swallows.** In the prototype, stdout and the exit code stayed correct while `test_b.py` was imported.
- **The three checks share one test.** In the prototype, a separate sentinel test passed while `purba` was not installed.

### Where it runs

- **`mise run test:wheel`** builds the wheel, installs it into a venv under `target/`, and runs `bats` over `tests/`. `test` and `check` run it, because they depend on `test:*`.
- **Build's `wheel` job runs the test after it loads the wheel**, on ubuntu and macOS × 3.12, 3.13, 3.14 and 3.14t.
- **Windows arms load the wheel and never run the test.** On all four Windows arms of the probe, `bats` was not found. `.config/mise.lock` names no Windows build of `bats`, and [purba carries no tool manager beside mise](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-carries-no-tool-manager-beside-mise-and-no-compiler-of-its-own.md#decision-outcome). A `\` in a printed path stays untested.

### What the pull request lands

- **One new record:** `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md`. The agent drafts the Decision Outcome, and the person owns it. Its Reach is `/.config/tasks.toml` `.github/workflows/build.yml` `tests/**`. The records lint reports `tests/**` as a pattern that matches no tracked file until the slice adds `tests/`, and refuses nothing for it.
- **A rewrite of the lazy-work row in [a gate refuses each invariant a tool can see](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md#decision-outcome).** It says the skeleton's test "selects one of two modules". A run takes one path to one module, so the tester names the module, and selection never meets the other. The row becomes "runs one of two modules". Its miss adds that the test shows only that purba leaves a module beside its argument alone, and that selection's design in depth holds the test of what a query leaves out.
- **No test and no code.** `main` cannot hold the test red, and it turns green only when every part exists. The test, `test:wheel`, the step in `build.yml`, and the marks in `.config/gates` and `.config/readers` land with the slice that turns it green. That slice also rewrites the runners that [an implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-implementation-follows-test-driven-development.md#decision-outcome) lists.

On resolution, the map's Destination changes "purba selects one of them" to "the tester names one of them".

### Rejected

- **A cargo test that calls `_main` in-process.** It skips the wheel and the console script, which the test must confirm.
- **A Python script that runs `purba` in a subprocess.** It brings Python before the bash record's trigger.
- **The test on Windows through a second installer of `bats`.** A record refuses a tool manager beside mise.
- **The test now, under `skip`.** [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome).
- **The test now, against a stub.** It is green and proves nothing.
- **A directory as input, so that selection meets both modules.** [A tester runs purba on one module](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#considered-options) rejected it.

Assisted-by: Claude:claude-opus-5-5
