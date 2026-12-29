# purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
No title on `main` says how many cases of a module run at once by default, or which [configuration level](../../CONTEXT.md#configuration-level) may raise the count.
That is a judgement.

| fact | source |
|---|---|
| pytest-xdist, Django and JUnit run one at a time by default; cargo-nextest, `go test` and stestr run as many as the CPUs; Jest and Vitest run one fewer | [`issuecomment-8052366680.md` L57-L66](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/many-workers-research/issuecomment-8052366680.md) |
| on the wheel of `078d703f`, 960 trivial tests took 2,175 ms at N=1, 830 ms at N=4 and 668 ms at N=16, the median of 5 runs | [`final-t2.txt` L1, L36, L39-L41 at `e169c440`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/joint-prototype/final-t2.txt), [`README.md` L4-L5 at `e169c440`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/joint-prototype/README.md) |
| each of six suites ran slower under pytest-xdist at 22 workers than at 4, and each but one at 16 than at 4, on a laptop of 16 cores and 22 threads | [`issuecomment-8062615409.md` L3, L7](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/many-workers-measure/issuecomment-8062615409.md) |
| at N=4, where a case that takes a [stock](../../CONTEXT.md#stock) ran beside the others, 20 runs gave six summaries, and `main` gave one; a later 20 runs of the same commit gave two | [`issuecomment-8066871512.md` L85](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/side-by-side-prototype/issuecomment-8066871512.md), [`final-t2.txt` L25 at `e169c440`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/joint-prototype/final-t2.txt) |
| where a case that takes a stock runs alone, 20 runs gave one summary at N=1, N=4 and N=16 | [`final-t2.txt` L21-L24 at `e169c440`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/joint-prototype/final-t2.txt), [`README.md` L13 at `e169c440`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/joint-prototype/README.md) |
| the command line may set each dial that the project's file does not keep, the environment each dial that the command line may set, and the user's and the system's file only a dial that changes no outcome | [the record of configuration, L53-L60 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L53-L60), [L65](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L65) |
| a wrong flag or variable is an invocation error, and a wrong key in a file is a project error | [the record of configuration, L75 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L75) |
| on criterion 9, what the key tells, `cases-at-once` scored 4.33, one point above the next name for each rater; `numprocesses` scored 3.33, `jobs` 2.67, `parallel` 2.33 and `test-threads` 2.00 | [`means.txt` L7-L11 at `9d44b9ee`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/means.txt), [`issuecomment-8120270100.md` L15-L21, L29](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md) |
| on criterion 8, what the line tells, lines that also say what to write scored 4.67, 5.00 and 4.00, beside 4.00, 4.00 and 2.00 for lines that name the value and the rule | [`means.txt` L1-L6 at `9d44b9ee`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/means.txt), [`issuecomment-8120270100.md` L6-L7](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md) |
| on criterion 8, the fixed lines of 0 and of `"auto"` scored 4.67 and 4.33, beside 3.33 and 3.67 for the lines before the fixes | [`means.txt` L1-L4 at `d7a44928`](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/means.txt), [`issuecomment-8120680030.md` L5-L6, L14-L19](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md) |
| the first rating scored criterion 9 on one seed and criterion 8 on three, and the second scored criterion 8 on two; three raters scored each | [`issuecomment-8120270100.md` L3, L15](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md), [`issuecomment-8120680030.md` L3](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md) |
| the first rating scored the line of the flag, of `pyproject.toml` and of the user's file, and the second the line of the flag and of `pyproject.toml` | [`issuecomment-8120270100.md` L23-L27](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md), [`issuecomment-8120680030.md` L14-L17](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md) |
| the line of 0 that sends the tester to 4 sends a tester who typed 0 for "off" to 4, and not to 1 | [`issuecomment-8120270100.md` L40](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md), [`issuecomment-8120680030.md` L25](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md) |
| `main` names a key "under [tool.purba]" | [`crates/config/src/lib.rs` L198 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/crates/config/src/lib.rs#L198) |
| pytest-xdist reads a count of 0 as off | [`plugin.py` L443-L445 at v3.9.0](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/plugin.py#L443-L445) |

## Considered Options

- **Four at once.** Tests that share a database without a stock can race in each run by default.
- **All the threads of the machine.** Each suite of the measure ran slower at all the threads of the laptop than at 4 workers. The count moves with the machine.
- **The user's file and the system's file may set the count too.** A count in the user's file makes tests race only on the machine that holds the file.
- **The project alone.** No tester can raise the count for one run.
- **A module sets its own count.** It is a new form to rate. purba still does not see what the tests of the module share.
- **`auto`, the count of the cores.** The count moves with the machine. Each suite of the measure but one ran slower at the cores of the laptop than at 4 workers.
- **A share of the cores, such as `50%`.** The count moves with the machine.
- **`numprocesses`, `jobs`, `parallel` and `test-threads`.** Each scored lower than `cases-at-once` on what the key tells.
- **`workers`.** [`CONTEXT.md`](../../CONTEXT.md#worker) already gives that name to the code in a zygote. No rater scored it.
- **Lines that name the value and the rule only.** They scored lower than lines that also say what to write, on each seed.
- **On 0, a line that sends the tester to 4 only.** It scored lower than the fixed line. It sends a tester who typed 0 for "off" to 4.
- **On `"auto"`, a line that does not say that purba has no `auto`.** It scored lower than the fixed line.
- **The line of the user's file names the variable.** That line refuses a file because the file drifts, and a variable drifts too.
- **purba refuses the variable.** It is a new rule of configuration for each dial that can change an outcome. The rule reaches the time limit too.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, configuration

**purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`.**
A tester who does not raise the count meets no race between the cases of a module.
pytest-xdist, Django and JUnit also run one at a time by default.
No build lands on today's execution.

- **The count is one by default: purba runs one case of a module at a time, until a level raises it.** Four at once lets tests that share a database without a stock race in each run.
- **The command line, `--cases-at-once`, the environment, `PURBA_CASES_AT_ONCE`, and the project, `cases-at-once` under `[tool.purba]`, may set the count. The user's file and the system's file may not, because the count can change an outcome.** A tester can raise the count for one run. A project can raise it for each of its runs. A file on one machine changes no outcome.
- **No code beside a test sets the count. A test that cannot run beside another takes a stock.** No tester writes a new form. Where a case that takes a stock ran alone, each count gave the same summary in each run.
- **A raised count does not reach a module that each test loads in its own process.** Its cases run one at a time at each count, as [cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome) says. The count does not reach a test that a suppression of `file-changed-in-tree` sits above either, as [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) says.
- **The value is a whole number of 1 or more. purba allows a count above the cores of the machine.** A count of the cores moves with the machine.
- **The name of the [dial](../../CONTEXT.md#dial) is `cases-at-once`.** Each rater scored it above every other name.
- **The lines of a wrong count also say what to write. On a count of 0 and on `"auto"`, they carry the fixes of the second rating.** The lines are below. Lines that also say what to write scored higher on each seed. The fixed lines scored higher than the lines before the fixes. A wrong count in a file is a [project error](../../CONTEXT.md#project-error), and a wrong count in a flag or a variable is an [invocation error](../../CONTEXT.md#invocation-error).

  ```text
  purba: invocation error: --cases-at-once must be a whole number of 1 or more, not 0: pass --cases-at-once 1 to run one case at a time, or 4 to run 4 at once
  pyproject.toml project error: cases-at-once under [tool.purba] must be a whole number of 1 or more, not "auto": purba has no "auto"; write cases-at-once = 4
  ~/.config/purba/purba.toml project error: cases-at-once can change an outcome, so this file may not set it: move it to [tool.purba] of pyproject.toml, or pass --cases-at-once
  ```

- **`PURBA_CASES_AT_ONCE` sets the count, as each variable may set a dial that the command line may set. No line names it.** A line that names the variable would send the tester to a level that drifts like the user's file.

The highest level that sets the count wins, in the order of [purba reads configuration from six levels, and the higher level overwrites the lower](purba-reads-configuration-from-six-levels.md#decision-outcome).

| order | level | where | may set `cases-at-once` |
|:-:|---|---|---|
| 1 | code | beside a test | no |
| 2 | the command line | `--cases-at-once` | yes |
| 3 | the environment | `PURBA_CASES_AT_ONCE` | yes |
| 4 | the project | `cases-at-once` under `[tool.purba]` of `pyproject.toml` | yes |
| 5 | the user | `$XDG_CONFIG_HOME/purba/purba.toml`, or `~/.config/purba/purba.toml` | no: a project error |
| 6 | the system | `/etc/purba/purba.toml` | no: a project error |

- **`--cases-at-once` is purba's first flag.** On `main`, a run takes no flag, as [a tester reads a line for each case, L40 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L40) says. purba reads a flag as a query, in [`crates/command/src/lib.rs` L743-L747 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/crates/command/src/lib.rs#L743-L747). It is also the first dial that two levels may set. `git grep -n -E '(Dial|Variable)::new\(' 4c36a63e -- ':(glob)crates/*/src/**'` prints the dials `queries`, `test-files`, `platform` and `tags` of the project, and the variable `PURBA_IMPLICIT_ROOT`. So the level of the command line and the order of the levels come with it, as [the record of configuration, L80 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L80) says.
- **The refusal in the user's file needs purba to read the user's file and the system's file, and `main` reads neither.** `git grep -n -E 'XDG_CONFIG_HOME|\.config/purba|/etc/purba' 4c36a63e -- crates` prints nothing. The record of configuration, L80, brings a level with the first dial that it may set. This record brings the two files with the first dial that they refuse. That is a judgement.

**Downside:**

- **At the default, a module of many short tests runs slower than at 4 at once.** The row of the trivial tests gives the times.
- **When the tester raises the count, tests that share a database or a socket without a stock can race.** purba does not see what they share. That is a judgement.
- **The name does not tell that the count holds for one module, or that a case is one call of a test.** Each rater of the first rating found it, in [`issuecomment-8120270100.md` L35](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md).
- **A tester who wants each run on their machine to run more cases at once reads no line that names `PURBA_CASES_AT_ONCE`.** Each rater of the first rating found it, in [`issuecomment-8120270100.md` L39](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md). The variable drifts, as [the record of configuration, L92 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L92) says.
- **"project error" reads oddly for the tester's own file.** Each rater of the first rating found it, in [`issuecomment-8120270100.md` L42](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md).
- **No line says why it suggests 4.** Each rater of the second rating found it, in [`issuecomment-8120680030.md` L29](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md).
- **The line of `"auto"` gives no line number in `pyproject.toml`.** Each rater of the second rating found it, in [`issuecomment-8120680030.md` L29](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md).
- **purba allows a count above the cores.** The CPU of a case grows with the count of cases at once, as [the record of the cases side by side, L39 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L39) says.
- **No rating scored the line of a wrong `PURBA_CASES_AT_ONCE`, or the line of the system's file.** The row of the seeds says which lines each rating scored. The build writes the two lines in the form of the line of the flag and of the line of the user's file. A reword of a rated line would change a rated form. It would then need a blind rating, as [a form that a tester meets is rated blind before it is decided, L28 at `4c36a63e`](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L28) says.
- **Both ratings scored each line as text that no run printed,** as [`issuecomment-8120270100.md` L9](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/issuecomment-8120270100.md) and [`issuecomment-8120680030.md` L8](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/issuecomment-8120680030.md) say.
- **Each rating scored few seeds, and few raters scored each.** The Context gives the counts.

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `run` of execution, and gives the dial `cases-at-once` to execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds what this record decides.
The item on a stock under Decision Outcome leans on [a case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome).

[How many cases of a module does purba run at once by default, and what raises the count?](https://github.com/kalonji-tools/purba/issues/1804) decided this record.
[How do raters who know nothing of the design score the name of the dial that sets how many cases of a module run at once, and the lines of its errors?](https://github.com/kalonji-tools/purba/issues/1854) and [How do raters who know nothing of the design score the lines of a wrong count of cases at once, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1855) measured it.

## Evidence

- **[cases-at-once-answers](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/cases-at-once-answers/).** The agent's table of the answers on [How many cases of a module does purba run at once by default, and what raises the count?](https://github.com/kalonji-tools/purba/issues/1804), as it read on 2026-12-27.
- **[cases-at-once-decision](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/cases-at-once-decision/).** The agent's spec on [How many cases of a module does purba run at once by default, and what raises the count?](https://github.com/kalonji-tools/purba/issues/1804), as it read on 2026-12-27. It reads `main` at `4c36a63e`.
- **[dial-name-rating](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/dial-name-rating/).** The agent's findings and answer on [How do raters who know nothing of the design score the name of the dial that sets how many cases of a module run at once, and the lines of its errors?](https://github.com/kalonji-tools/purba/issues/1854), as they read on 2026-12-27. It holds `README.md` and `means.txt` of the branch `proto/1854-dial-name` at `9d44b9ee`.
- **[fixed-lines-rating](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/fixed-lines-rating/).** The agent's findings and answer on [How do raters who know nothing of the design score the lines of a wrong count of cases at once, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1855), as they read on 2026-12-27. It holds `README.md` and `means.txt` of the branch `proto/1855-line-fixes` at `d7a44928`.
- **[joint-prototype](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/joint-prototype/).** Files of the branch `proto/1812-joint` at `e169c440`: its `README.md` and `raw/final-t2.txt`. `README.md` L4-L5 says that `final-t2.txt` ran on the wheel of `078d703f`, on CPython 3.13.13, on Linux.
- **[side-by-side-prototype](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/side-by-side-prototype/).** The agent's answer to [How much time does purba save when it runs modules or cases side by side, and what breaks in its Rust code?](https://github.com/kalonji-tools/purba/issues/1802), as it read on 2026-12-25. It times a grid of 960 tests on `main` and on a prototype that runs cases side by side, and probes what breaks.
- **[many-workers-measure](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/many-workers-measure/).** The agent's answer to [How much of a suite's time can many workers save, and what does purba spend on each case?](https://github.com/kalonji-tools/purba/issues/1778), as it read on 2026-12-25. It times six suites under pytest-xdist, and the cost of a case of purba.
- **[many-workers-research](../evidence/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once/many-workers-research/).** The agent's answer to [How do test runners run tests on many workers, and what has that cost them?](https://github.com/kalonji-tools/purba/issues/1777), as it read on 2026-12-25. It reads how other runners split tests over workers, and what that cost them.
