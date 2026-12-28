# PROTOTYPE (#1808), throwaway: what a tester sees of what tests write while cases run side by side

It answers [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808).
It stands on `proto/1807-interrupt-each-case`, with the held output of `proto/1878-held-output` and the fix of `af423d38`.

- One case at a time has the terminal. A case at `breakpoint()` waits until no other case has it and purba has no line ready to print. It keeps the terminal until it ends.
- Meanwhile the other cases run, and purba prints no line.
- A line above the prompt names the case. `PURBA_PROTO_NAMES` sets its words, where `{}` is the case.
- At a second interrupt, purba kills each process of the run, prints the line of each case that started, in the order of the tests, and dies by that signal. An alarm ends it after 1 s.

`crates/execution/src/turn.rs` holds the turns and the second interrupt, and `held.rs` holds the text and the prompt.

`python -I probe.py <purba>` runs each scenario in a terminal of its own. Linux only.
`raw/run-1.txt` to `run-4.txt` hold its output on 2026-12-28, with CPython 3.13.13 and the wheel of `9afe1174`.

`python -I lost_ctrl_c.py <purba> <module> <cases at once> <gap>` types at the prompt, and then sends Ctrl-C after `<gap>` seconds.
With no gap, 2 of 8 runs lost the Ctrl-C on `main` at `b92a0915`, and 1 of 8 at 4 cases on the prototype.
With 0.3 s, none of 8 did on either.
