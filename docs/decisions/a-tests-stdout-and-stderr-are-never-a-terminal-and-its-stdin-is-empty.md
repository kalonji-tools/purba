# A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger

## Context and Problem Statement

On `main`, a [test](../../CONTEXT.md#test) has the stdin, the stdout and the stderr of purba.
So a test can read whether the tester runs purba in a terminal.
No title on `main` says what a test finds there.
That is a judgement.

| fact | source |
|---|---|
| on the wheel of `70e222b2`, seven tests of the prototype's scenarios have another outcome in a terminal than in a pipe, on CPython 3.12.15 | [`main.terminal.txt` L3, L203-L222](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/main.terminal.txt#L203-L222) and [`main.pipe.txt` L3, L199-L209](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/main.pipe.txt#L199-L209) at `42578a29`, [`README.md` L54 at `42578a29`](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/README.md) |
| in the prototype, where no stream of a test is a terminal, only the test that opens `/dev/tty` itself has another outcome in a terminal than in a pipe | [`bare.terminal.txt` L3, L177-L184](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/bare.terminal.txt#L177-L184) and [`bare.pipe.txt` L3, L177-L184](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/bare.pipe.txt#L177-L184) at `42578a29` |
| on `main` in a terminal, a test that reads `isatty()` and gets a [replay](../../CONTEXT.md#replay) meets the project error `readings-differ` | [`main.terminal.txt` L3 at `42578a29`](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/main.terminal.txt#L3) |
| on `main`, a replay, and a run with its stdout in a file, each wait at a prompt of the debugger that nobody sees, and one Ctrl-C ends neither | [`main.debugger.txt` L73-L81, L99-L108 at `42578a29`](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/main.debugger.txt#L73-L108) |
| in the prototype, the replay goes on, and the prompt shows in the terminal where stdout is a file | [`bare.debugger.txt` L67-L75, L92-L103 at `42578a29`](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/bare.debugger.txt#L67-L103) |
| with no terminal at all, `breakpoint()` raises `BdbQuit` on `main` and in the prototype, on CPython 3.12.15 | [`main.debugger.txt` L1-L9](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/main.debugger.txt#L1-L9) and [`bare.debugger.txt` L1-L9](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/bare.debugger.txt#L1-L9) at `42578a29` |
| with an empty stdin, `input()` raises `EOFError` | [`bare.debugger.txt` L85-L88 at `42578a29`](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/bare.debugger.txt#L85-L88) |
| in the prototype, a test still reads the width that `COLUMNS` sets, and the value of `TERM` | [`columns.txt` L1](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/columns.txt) and [`bare.terminal.txt` L189-L192](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/bare.terminal.txt#L189-L192) at `42578a29` |
| eight runners in the research never give a test a terminal; Go weighed that rule and declined it, because a manual test may need the terminal and its users relied on it | [`issuecomment-8130906429.md` L3](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/runner-output-research/issuecomment-8130906429.md) |

## Considered Options

- **A test's stdout and stderr are whatever purba has, as on `main`.** The outcome of a test then depends on where purba runs.
- **A test's stdin is whatever purba has, as on `main`.** A test that reads whether its stdin is a terminal then has two outcomes.
- **purba refuses a call to the debugger.** The tester then cannot stop inside a test. That is a judgement.
- **purba leaves a call to the debugger alone, as on `main`.** A replay then waits at a prompt that nobody sees.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger.**
In the prototype, fewer tests than on `main` had an outcome that depended on where purba ran.

- **A test's stdout and stderr are never a terminal, wherever purba runs.** So a case and its replay read the same.
- **A test's stdin is always empty.** So no test waits for a tester who does not know of it.
- **`breakpoint()` and `pdb.set_trace()` give the case its terminal back, until the case ends. Neither a replay nor a process that reads an expectation alone stops there.** Before the prompt, purba shows in the terminal what the case wrote so far, so the order holds. Without a terminal, purba has none to give back. [One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome) says whose turn it is, and which line comes first.
- **Under a debugger built on `bdb` that started before purba, each case keeps purba's own streams.** `python -m pdb` starts purba so, and its prompt reads them. purba then holds no text, and what a case writes prints as the case runs. A debugger of an editor has a connection of its own, so the rules above hold under it. No probe ran one.

[purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) says what purba shows of the text.
As an exception to it, the text of a case that calls the debugger shows in the terminal, under a pass too.
[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says what else purba adds to a test.

**Downside:**

- **`input()` raises `EOFError`.** It never waits for the tester.
- **A test can still tell where purba runs.** It can open `/dev/tty`, and read `COLUMNS` and `TERM`.
- **What a case writes after `breakpoint()` goes to the terminal, and purba holds none of it.** Where the stdout of purba is a file, the file holds neither that text nor what the case wrote before the call.
- **A command that a pipe sends to `pdb` does not reach it.** Where purba's own stdin is no terminal, `pdb` reads an empty stdin, and the call of the debugger raises. The text of the case shows what `pdb` said.
- **Python's stdout in a test writes each line as it comes.** Otherwise purba loses the order of stdout and stderr. What that costs a test that prints many lines is unmeasured.
- **A module that points its stdout at a file, and stops in its load, does not keep that file as its stdout.** Its tests then write where each other test writes.
- **From CPython 3.14, a second `pdb.set_trace()` can show no prompt.** It shows none where the test put its own stdout back after the first. CPython starts its last debugger again there, and tells nobody. A second `breakpoint()` shows its prompt.
- **Under such a debugger, a test that reads its terminal can get the project error `not-repeatable`.** The case has the terminal of purba, and a process that reads an expectation again writes to `/dev/null`.
- **Each audit event of a test costs more.** purba sees a debugger start by an audit hook, and each `id()` gives an event. So a test that makes many deep copies takes longer. [At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) needs that hook too, so one hook does both jobs. Two sets of 20 rounds gave these medians ([`cost.txt`](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/audit-hook-cost/cost.txt)):

  | a deep copy of 20,000 small dictionaries | in each set |
  |---|---|
  | at `041fe17c`, with no hook | 42.3 ms, 41.8 ms |
  | at `912c09ac`, with a hook for the time limit alone | 69.7 ms, 71.0 ms |
  | at `d77bede5`, with one hook for both jobs | 63.1 ms, 64.1 ms |

- **No probe ran on macOS.**

## Confirmation

In `tests/held_output.bats`, `mise run test:wheel` checks that a test and a load read an empty stdin and write to no terminal. It runs purba in a terminal and out of one.

In `tests/debugger.bats`, it checks that a case or a load that calls the debugger gets the terminal, and the next case does not.
It checks there that `pdb.set_trace()` stops in neither a replay nor a process that reads an expectation alone.
It also starts `pdb` before purba. There it checks that a case stops at a breakpoint, and that purba holds no text.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts the streams of a test in the module `process` of execution.

[Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810) decided this record.
[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided that `pdb.set_trace()` does not stop in a process that reads an expectation alone.
[Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878) measured what a test reads.

## Evidence

- **[audit-hook-cost](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/audit-hook-cost/).** Two sets of runs of `cost.py`, on Linux with CPython 3.14.4, on a machine with other load. Each round of a set ran the wheels of three commits. `cost.txt` gives the median and the least time of each.
- **[output-answers](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/output-answers/).** The agent's table of the answers on [Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810), as it read on 2026-12-28. Its rows D9 to D11 hold the decision of this record.
- **[output-decision](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/output-decision/).** The agent's spec on [Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810), as it read on 2026-12-28. It reads `main` at `533e3822`. A mark at its end says that post pass 1 found breaches in it.
- **[held-output-prototype](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/held-output-prototype/).** The agent's findings on [Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878), as they read on 2026-12-28. `README.md` of the branch `proto/1878-held-output` says how each file was made. Each other file here is one that it names `raw/…` or `raw/<python>/…`. Each comes from CPython 3.12.15, but for two rows of `columns.txt`, from 3.13 and 3.14. The findings say that 3.12.15, 3.13.13 and 3.14.4 differ only in tracebacks, in the text of `pdb`, and in the fault on 3.13.13.
- **[runner-output-research](../evidence/a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty/runner-output-research/).** The agent's answer on [What do test runners show of what a test wrote, and does the test see a terminal?](https://github.com/kalonji-tools/purba/issues/1875), as it read on 2026-12-28. It ran some runners, and read the source or the documentation of the others.
