# Notes on the cashews port

## Where the port differs

1. The conftest's fixtures sit in the test file.
2. `raw_backend` yields, then closes. It is now the stock `RawBackend`: `init` and `clear` in `sample`, `close` in `discard` ("make the fixture a stock, with the rest in discard"). A stock needs a watch, so `fingerprint` reads the key count. If `init` raises, `close` no longer runs.
3. "A stock's inputs cannot be set", so the param `transactional` is a second stock, set in both `cache` and `target`. Set in `target` only, the case passed with `cache.name` reading `'memory'` ("Only that input changes").
4. The autouse `_add_prefix` is an input of each test. `@before(fn)` cannot take fixtures.
5. Each case names every input: `test_add_prefix_get has cases, so each case names each input` (`[default-with-cases]`).
6. `assert_called_once_with(…)` became `assert target.get.call_args_list == [((), {…})]`, because any other call is refused.
7. `value=ANY` became `"value"`, the value the test passes. `ANY` is not a literal, and `==` compares by type. This checks more than the original. Keeping `ANY` needs several checks, which break an async `discard` (a).

## Missing, wrong or unclear rules

a. **An async `discard` breaks when a test has two or more checks.** FORM.md says the runner awaits it. A probe printed `passed`, then `purba cannot await RawBackend.discard at the end of a replay, inside the test / as purba read assert target.set.call_args.args == () alone`.
b. FORM.md lacks `[default-with-cases]`, and says "a parameter with a default may be left out".
c. `purba` exports no `before` or `skip`.
d. `--seed 7` gives `usage: purba [<query>]`. No `✓`, seed or slowest case is printed; one case can show `passed` and `project error`.
e. A stock holds "state outside the process", yet a yielding fixture must become one.
f. FORM.md does not say if fixture code is watched; the one-way `if` in `sample` was not refused.
g. "TUNE" is not defined.
h. FORM.md does not mention the `**` refusal: `unpacks its inputs with **`.
i. The stub models no async code (`case` takes `Callable[P, None]`, `use` returns the coroutine, `Samples` is sync): all 35 pyright and 19 ty errors here.
j. FORM.md does not mention `[tool.purba]` or `# purba: tag[…]`. An untagged folder prints `no test carries the tag "slow"`.

## Surprises

- The runner writes `.purba/failed.q` into the run folder.
- That error names the runner's internal `task.py:109`.
