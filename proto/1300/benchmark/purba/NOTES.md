# Port notes

The run: `22 cases: 20 passed, 2 blocked; 2 project errors`, exit 4 (`scratch/out/00-port-run.txt`). Under pytest the originals give 22 passed.

## Where the port differs from the original

`tests/test_add_option_format.py` keeps the earlier port. No rule of this build forced a change.
- No fixtures and no parametrize ("A test", the parameter with no default): each parametrize row is a test of its own. `writer` and `reset_logger` are helpers that each test calls. The reset after the test is gone, because each test has its own process.
- No pytest import ("[foreign-framework]"): the helper `raised` replaces `pytest.raises`, and `isinstance(error, T)` checks the type.
- An expectation compares by one operator ("[not-one-comparison]"): `match=` becomes `re.search(...) is not None`.

`tests/test_fork_hook.py` and `tests/test_fork_hook_module.py` are the originals, unchanged. The task keeps each hook, so purba blocks both:
- `test_sum ... purba cannot wait for the process that read an expectation alone`
- `test_join ... purba cannot wait for the test's process`

## Rules missing, wrong or unclear

1. **A fork that a waiting hook takes has no named fix.** TESTS.md names the cause and not the cure. I inferred it from the fork model (`scratch/out/20-small-tests-changed.txt`, 22 passed):
   - `test_sum`: one expectation, `(len(counted), sum(counted)) == (3, 6)`. Then purba forks no reader.
   - `test_join`: the hook moves into the test body. purba forks the test's process before the hook is registered.
2. **A project error hides a failure.** In the probe, the original `test_sum` had its first expectation seeded to `len(counted) == 4`. purba printed only `project error: purba cannot wait for the process that read an expectation alone`, with `1 blocked` and exit 4, not 1 (`scratch/out/33-...txt`). The rule says only "no outcome". It does not say that a failed assert is lost, or that the exit code then is not 1.
3. **"Literal" is unclear.** purba took the tuple `(3, 6)` as a literal expected value. The rule gives no tuple example.
4. **The path rule is unclear for `try`/`except` and for callbacks.** The test bodies hold `try/except`, and `formatter` holds an `if`, which loguru calls. Both pass. The rule names only `if` and "a helper that they call".

## What surprised me

- Item 2 above: a seeded failure printed as a project error.
- `.purba/.gitignore` stays after a clean run removes `failed.q`. RERUN.md does not say this.
