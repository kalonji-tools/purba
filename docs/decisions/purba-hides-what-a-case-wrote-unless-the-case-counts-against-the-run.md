# purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on

## Context and Problem Statement

On `main`, each [case](../../CONTEXT.md#case) writes straight to the stdout and the stderr of purba, so the text of a pass stands between purba's lines.
No title on `main` says which of that text purba shows.
That is a judgement.

| fact | source |
|---|---|
| on the wheel of `70e222b2`, the text of a pass and of a known failure shows | [`main.terminal.txt` L33-L36, L48-L51 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/main.terminal.txt#L33-L51), [`README.md` L54 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/README.md) |
| in six suites under pytest 9.2.0, 321 of 27,358 passing cases write, 910 lines in all, and rich writes 848 of them | [`README.md` L3, L5 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/passes-that-write/README.md) |
| on what the line tells, the form of `main` scored 2.00 on each file, the text before the line of a case that counts against the run 3.00, and the text under it 3.67 to 4.33 | [`means.txt` L2-L16 at `2c277edc`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/first-output-rating/means.txt) |
| three records say that a text of CPython shows under a pass: the warning of a tuple assert, a `SyntaxWarning` of the compile, and the exception of a `__del__` | [the record of a tuple assert, L39 at `533e3822`](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md?plain=1#L39), [the record of an unexpected warning, L68 at `533e3822`](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md?plain=1#L68), [the record of an ignored exception, L38 at `533e3822`](https://github.com/kalonji-tools/purba/blob/533e3822/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md?plain=1#L38) |
| in the prototype, purba's own hooks tell that CPython itself wrote in a case or in a load, on CPython 3.12.15, 3.13.13 and 3.14.4; a pass that only prints stays hidden | [`cpython-3.12.txt` L1, L61-L96](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/cpython-3.12.txt#L61-L96), [`cpython-3.13.txt` L1, L61-L96](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/cpython-3.13.txt#L61-L96) and [`cpython-3.14.txt` L1, L61-L96](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/cpython-3.14.txt#L61-L96) at `42578a29` |
| on `main`, what a module prints as it loads shows, and once more for each case when each case loads the module | [`main.terminal.txt` L172-L173, L191-L196 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/main.terminal.txt#L172-L196) |
| each runner in the research that hides what a passing test wrote has a way to see it | [`issuecomment-8130906429.md` L3](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/runner-output-research/issuecomment-8130906429.md) |
| on what the key tells, `passed-output` scored 4.00, `success-output` 3.00 and `show-output` 2.00; in an earlier rating, `success-output` scored 4.00, `show-output` 3.00, and `print-passes` and `show-passed` 1.33 | [`means.txt` L22-L24 at `2c277edc`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/second-output-rating/means.txt), [`means.txt` L27-L30 at `2c277edc`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/first-output-rating/means.txt) |
| a SIGKILL to purba loses the text that purba holds of a test that hangs; on `main`, that text showed before it | [`bare.hangs.txt` L5-L8 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/bare.hangs.txt#L5-L8), [`main.hangs.txt` L7-L11 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/main.hangs.txt#L7-L11) |
| where a test takes the first Ctrl-C and goes on, the prototype writes its text at the second one, and then dies, on CPython 3.12.15 with one case at a time | [`bare.hangs.txt` L25-L31, L56-L62 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/bare.hangs.txt#L25-L62) |
| into a pipe, `main` prints the stderr of a case before its stdout, and the prototype prints both in the order in which the test wrote | [`issuecomment-8131796873.md` L21](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/issuecomment-8131796873.md) |
| 960 trivial tests in one module took 1,991 ms on `main` and 2,183 ms with the text held, about 0.2 ms more a case; 60 modules of one test took 849 ms and 1,182 ms, about 5.6 ms more a module; each is a median on CPython 3.12.15, on a machine with other load | [`cost-3.12-one.txt` L1-L2, L4 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/cost-3.12-one.txt), [`cost-3.12-many.txt` L1-L2, L4 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/cost-3.12-many.txt), [`issuecomment-8131796873.md` L76-L83](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/issuecomment-8131796873.md) |
| a child of the test that runs `echo … > /dev/stdout` empties the file that holds the text, and the text before it is lost | [`bare.terminal.txt` L100-L102 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/bare.terminal.txt#L100-L102), [`main.terminal.txt` L114-L117 at `42578a29`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/main.terminal.txt#L114-L117), [`issuecomment-8131796873.md` L54](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/issuecomment-8131796873.md) |

## Considered Options

- **The text of each case shows, as on `main`.** The raters scored it lowest of purba's forms.
- **The text of everything but a pass shows.** The text of a known failure then prints on each run.
- **purba hides what CPython itself wrote under a pass too.** Three records say that this text shows.
- **Under a pass, purba shows only CPython's part.** It needs a second place to hold that part.
- **What a module prints as it loads always shows, as on `main`.** It prints once more for each case when each case loads the module.
- **No way to see the text of a pass.** Each runner in the research that hides that text has one.
- **The names `success-output`, `show-output`, `show-passed` and `print-passes`.** The first two scored lower than `passed-output`. The last two scored lower than `success-output`, in an earlier rating.
- **A test that hangs shows its text live, when one case runs at a time.** The screen then depends on the count of cases at once. That is a judgement.
- **After a SIGKILL to purba, its [guard](../../CONTEXT.md#guard) prints the text.** [When purba dies by SIGKILL, a guard process ends the run](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) says that purba then prints no line.
- **A second interrupt prints nothing.** It then loses the text of a test that takes the first Ctrl-C and goes on.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, reporting, configuration

**purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on.**
On each file of the first rating, the raters scored both forms that hide the text of a pass above the form of `main`.

- **purba shows what a case wrote when the case counts against the run. Such a case failed, raised, timed out or was interrupted, or it met a project error, also under a pass. A pass and a known failure show nothing.** An [internal error](../../CONTEXT.md#internal-error) counts against the run too. A skipped case hides what it wrote, as a pass does.
- **A pass in which CPython itself wrote a warning or an exception that it ignores shows its whole text.**
- **What a module prints as it loads shows when the load fails, or when CPython itself wrote in it.** It shows too when an interrupt lands in the load. With the item above, each text of CPython that three records name still shows.
- **One [dial](../../CONTEXT.md#dial), `passed-output`, off by default, also shows the text of a case that purba would hide.** The name uses the word that purba prints for a pass.
- **A test that hangs shows its text when it ends, by an interrupt or by the time limit. A SIGKILL to purba loses it.** One rule then holds for each count of cases at once. [purba stops a test that runs past a time limit](purba-stops-a-test-that-runs-past-a-time-limit.md#decision-outcome) holds the limit.
- **At a second interrupt, purba applies the same rules to the text of each case that started, and then dies.** [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says which lines it prints.
- **purba holds stdout and stderr together, in their order, and prints both on stdout.** Without that, a pipe changes the order.
- **What purba reads again, in a [replay](../../CONTEXT.md#replay) or in an expectation that it reads alone, prints nothing.** The case already wrote that text once.
- **The text of a panic of purba in a case goes with the text of that case.** So it moves from stderr to stdout.

`passed-output` changes no [outcome](../../CONTEXT.md#outcome).
So each [configuration level](../../CONTEXT.md#configuration-level) but code may set it, in the order of [purba reads configuration from six levels, and the higher level overwrites the lower](purba-reads-configuration-from-six-levels.md#decision-outcome).

| level | how it sets `passed-output` |
|---|---|
| code | it may not |
| the command line | `--passed-output` |
| the environment | `PURBA_PASSED_OUTPUT=1`; the variable takes `1`, `0` or nothing, as `PURBA_IMPLICIT_ROOT` does |
| the project | `passed-output = true` under `[tool.purba]` of `pyproject.toml` |
| the user | `passed-output = true` in `$XDG_CONFIG_HOME/purba/purba.toml`, or in `~/.config/purba/purba.toml` |
| the system | `passed-output = true` in `/etc/purba/purba.toml` |

[What a case wrote prints under its line, below `wrote:` and after six spaces](what-a-case-wrote-prints-under-its-line-below-wrote.md#decision-outcome) says how the text prints.
[A test's stdout and stderr are never a terminal, and its stdin is empty, until it calls the debugger](a-tests-stdout-and-stderr-are-never-a-terminal-and-its-stdin-is-empty.md#decision-outcome) says what a test reads.
It also names two exceptions. Once a case calls the debugger, its text shows in the terminal, under a pass too. Under a `pdb` that started before purba, purba holds no text.

**Downside:**

- **A test that hangs shows nothing until it ends.**
- **A SIGKILL to purba loses the text of the case that runs.**
- **At a second interrupt, purba can take up to 1 s to exit.** It writes the text first, and a write can block. [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) sets that limit.
- **A pass hides a warning that the test itself logs.**
- **`passed-output` does not show what a module prints as its load passes.** It shows only the text of a case.
- **A child of the test that runs `echo … > /dev/stdout` empties the file that holds the text.** That loses the text before it.
- **A thread of the load can write while a case runs, and that text goes with the text of the case.** So does the text of a process that an earlier case left. With one case at a time, the cases of a module write to one file. Side by side, each case writes to a file that a later case then uses.
- **A module takes more time than at `041fe17c`, and so does a case that writes much.** With one case at a time, purba reads none of a text that it hides. Side by side, it copies each text once, and no run measured that cost. So a hidden text of 1 KB costs nothing that a run could measure. Two sets of 14 rounds on a machine with other load gave these medians on CPython 3.14.4 ([`cost.txt`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-text-cost/cost.txt)):

  | what purba runs | how much more time one takes than at `041fe17c`, in each set |
  |---|---|
  | a case that writes nothing | -0.6 ms, -0.5 ms |
  | a case that passes and writes 1 KB | -0.7 ms, -0.6 ms |
  | a module of one test | 1.2 ms, 0.8 ms |
  | a case that passes and writes 100 MB | 45 ms, 35 ms |
  | a case that fails and writes 100 MB | 338 ms, 277 ms |

- **`--passed-output` is one flag more.** [A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) names each flag.
- **The first rating put each screen through a pipe, where `main` changes the order of stdout and stderr.** Each rater counted that against `main` ([`README.md` L43 at `2c277edc`](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/first-output-rating/README.md)).
- **No rating scored the line that purba prints for a wrong value of `passed-output`.** purba writes it in the form of the lines of [purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome).
- **No probe ran on macOS, with several cases at once, or with a full temporary folder.**

## Confirmation

In `tests/held_output.bats`, `mise run test:wheel` checks which text of a case and of a load shows, where it stands, and that a hidden text prints nothing.
It checks there what a first and a second interrupt print, and that what purba reads again prints nothing.
In `tests/timeout.bats`, it checks the text of a case, of a load and of an end that ran past the time limit.
In `tests/passed_output.bats`, it checks each level of `passed-output` but the system's, their order, and the line of each wrong value.

In `crates/config/tests/machine_file.rs`, `mise run test:rust` checks where purba looks for the user's file and the system's file, and how it reads one.
In `crates/execution/src/process/held.rs`, it checks that a text ends where the file ended as purba took it.
No command checks a run with a `/etc/purba/purba.toml`, because that file belongs to the machine.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts the text in the module `run` of execution, and lets reporting say whether it prints.

[Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810) decided this record.
[Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878) measured what purba hides, and what that costs.

## Evidence

- **[output-answers](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/output-answers/).** The agent's table of the answers on [Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810), as it read on 2026-12-28. Its rows D1 to D5 and D12 hold the decision of this record.
- **[output-decision](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/output-decision/).** The agent's spec on [Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810), as it read on 2026-12-28. It reads `main` at `533e3822`. A mark at its end says that post pass 1 found breaches in it.
- **[held-output-prototype](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-output-prototype/).** The agent's findings on [Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878), as they read on 2026-12-28. `README.md` of the branch `proto/1878-held-output` says how each file was made. Each other file here is one that it names `raw/…` or `raw/<python>/…`, and comes from CPython 3.12.15 unless its name says otherwise. In `bare`, the text prints before the line of its case. The commit `b9af879f` added the `cpython-*.txt` files, with the code that they ran.
- **[passes-that-write](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/passes-that-write/).** A count of what each case of six suites wrote, from the same branch. A plugin of pytest counted it, and each `.json` is its output for one suite.
- **[first-output-rating](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/first-output-rating/).** The means of the blind rating of [How do raters who know nothing of the design score the screen of a run that hides what a passing test wrote, and the name of the dial that shows it?](https://github.com/kalonji-tools/purba/issues/1881), from the branch `proto/1881-output-rating`. `README.md` says how three raters of one model scored five screens and four names, and names the limits.
- **[second-output-rating](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/second-output-rating/).** The means of the blind rating of [How do raters who know nothing of the design score a heading over the text of a failing test, and the name `passed-output` for the dial that shows the text of a pass?](https://github.com/kalonji-tools/purba/issues/1883), from the folder `proto/1881-second` of the same branch. `README.md` says how three new raters of one model scored four screens and three names, and names the limits.
- **[held-text-cost](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/held-text-cost/).** Two sets of runs of `cost.py`, on Linux with CPython 3.14.4. Each of the 14 rounds of a set ran two wheels on the same project. `cost.txt` calls the wheel of `041fe17c` `main`, and that of `71a9cd3e` `head`. `cost.txt` gives the median time of each, and the median of what `head` adds in a round. No file here holds the number of rounds.
- **[runner-output-research](../evidence/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run/runner-output-research/).** The agent's answer on [What do test runners show of what a test wrote, and does the test see a terminal?](https://github.com/kalonji-tools/purba/issues/1875), as it read on 2026-12-28. It ran some runners, and read the source or the documentation of the others.
