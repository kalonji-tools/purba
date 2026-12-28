# PROTOTYPE (#1808), throwaway: what a tester sees of what tests write while cases run side by side

It answers [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808).
It stands on `proto/1807-interrupt-each-case`, with the held output of `proto/1878-held-output` and the fix of `af423d38`.

- One case at a time has the terminal. A case at `breakpoint()` waits until no other case has it and purba has no line ready to print. It keeps the terminal until it ends.
- Meanwhile the other cases run, and purba prints no line.
- A line above the prompt names the case, at each `breakpoint()`. `PURBA_PROTO_NAMES` sets its words, where `{}` is the case.
- At a second interrupt, purba kills each process of the run, prints the line of each case that started, in the order of the tests, prints the count, and dies by that signal. An alarm ends it after 1 s.

`crates/execution/src/turn.rs` holds the turns and the second interrupt, and `held.rs` holds the text and the prompt.

`python -I probe.py <purba>` runs each scenario in a terminal of its own. Linux only.
`raw/run-1.txt` to `run-4.txt` hold its output on 2026-12-28, with CPython 3.13.13 and the wheel of `9afe1174`.
`raw/after-the-rating-1.txt` to `-3.txt` hold its output with the wheel of `f547501e`, which names each stop and prints the count.
`raw/with-the-load-1.txt` to `-3.txt` hold its output with the wheel of `bad622bc`, which also prints the count at a second interrupt in a load.
`raw/set_trace.txt` holds one scenario more, with the same wheel.
`raw/ownload.txt` holds two scenarios more, with the same wheel: a `breakpoint()` in a load that each test repeats. Three runs gave the same screens.

In an empty folder that holds `test_next.py` and a `pyproject.toml` with `[tool.purba]`, `python -I next_test.py <purba>` shows which tests ran while one case has the prompt (`raw/next_test.txt`).

`python -I held_ctrl_c.py <purba, or python> <gap> <runs>` types at the prompt, and sends Ctrl-C after `<gap>` seconds.
With no gap, the prompt can hold the Ctrl-C back until the next Enter. Python alone does it too (`raw/held_ctrl_c.txt`).

`python -I echo.py <purba> <runs> [shell [wrapper]]` sends Ctrl-C twice at the prompt, and reads whether the terminal still shows what is typed (`raw/echo.txt`).

`python -I closed.py <purba>` sends a first Ctrl-C or SIGTERM, and then closes the terminal. It prints how purba died, and what a file as stdout holds.
`raw/closed-1.txt` to `-3.txt` hold its output with the wheel of `b76817f3`, whose code is that of `bad622bc`.
Where the terminal is purba's stdout, this prototype dies by the first signal, and the record asks for the second. With `prompt` at N=1, the first interrupt already ends the run.
