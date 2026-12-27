## The answers of the grilling

The person answered three rounds on 2026-12-27, with "agree" to each. Round 1 decided D1 to D4, and asked for a rating of the name of the dial. [How do raters who know nothing of the design score the name of the dial that sets how many cases of a module run at once, and the lines of its errors?](https://github.com/kalonji-tools/purba/issues/1854) rated it. Round 2 picked the name and the form of the lines, kept the variable of the environment, and asked for a rating of two fixed lines. [How do raters who know nothing of the design score the lines of a wrong count of cases at once, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1855) rated them, and round 3 picked them.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | The count is one by default: purba runs one case of a module at a time, until a level raises it. | four at once: 960 tests took 830 ms and not 2,175 ms, and tests that share a database without a stock can race in each run by default; all the threads of the machine: each of six suites ran slower under pytest-xdist at 22 workers than at 4, and the count moves with the machine | the record of this issue |
| D2 | The command line, `--cases-at-once`, the environment, `PURBA_CASES_AT_ONCE`, and the project, `cases-at-once` under `[tool.purba]`, may set the count. The user's file and the system's file may not, because the count can change an outcome. | the user's file and the system's file too: a count set once on a laptop races on that laptop only; the project alone: no tester can raise the count for one run | the record |
| D3 | No code beside a test sets the count. A test that cannot run beside another takes a stock. | a module sets its own count: a new form to rate, and purba still does not see what the module's tests share | the record |
| D4 | The value is a whole number of 1 or more. A count above the cores of the machine is allowed. | `auto`, the count of the cores: the count moves with the machine, and 22 ran slower than 4 on this laptop; a share of the cores, such as `50%`: the count moves with the machine | the record |
| D5 | The name of the dial is `cases-at-once`. | `numprocesses`, `jobs`, `parallel` and `test-threads`, which scored lower; `workers`, which [CONTEXT.md names for the code in a zygote](https://github.com/kalonji-tools/purba/blob/4c36a63e/CONTEXT.md?plain=1#L427-L429), and which no rater scored | the record |
| D6 | The lines of a wrong count also say what to write. On a count of 0 and on `"auto"`, they carry the fixes of the second rating. The lines are below. | lines that name the value and the rule only; on 0, a line that sends the tester to 4 only; on `"auto"`, a line that does not say that purba has no `auto` | the record |
| D7 | `PURBA_CASES_AT_ONCE` sets the count, as each variable may set a dial that the command line may set. No line names it. | the line of the user's file names the variable: that line refuses a file because it drifts, and a variable drifts too; purba refuses the variable: a new rule of configuration for each dial that can change an outcome, the time limit too | the record |
| D8 | This issue closes through a pull request of its record, as [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693) did. | | this issue |

The lines of D6:

```text
purba: invocation error: --cases-at-once must be a whole number of 1 or more, not 0: pass --cases-at-once 1 to run one case at a time, or 4 to run 4 at once
pyproject.toml project error: cases-at-once under [tool.purba] must be a whole number of 1 or more, not "auto": purba has no "auto"; write cases-at-once = 4
~/.config/purba/purba.toml project error: cases-at-once can change an outcome, so this file may not set it: move it to [tool.purba] of pyproject.toml, or pass --cases-at-once
```

### What the count gave

From the prototype of [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812#issuecomment-8089245929), on a release wheel of `e169c440`:

| tests | N=1 | N=4 | N=16 | source |
|---|--:|--:|--:|---|
| 960 trivial tests | 2,175 ms | 830 ms | 668 ms | [`final-t2.txt` L39-L41](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L39-L41) |
| 200 tests of 20 ms, 20 of which take a stock | 4,871 ms | 1,954 ms | 1,075 ms | [L43-L45](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L43-L45) |
| summaries of 20 runs of `tests/stock`, a case that takes a stock running alone | 1 | 1 | 1 | [L22-L25](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L22-L25) |

On the prototype of [How much time does purba save when it runs modules or cases side by side, and what breaks in its Rust code?](https://github.com/kalonji-tools/purba/issues/1802#issuecomment-8066871512), where a case that takes a stock ran beside the others, 20 runs gave six summaries at N=4, and one on `main`. A later 20 runs of the same commit gave two ([`final-t2.txt` L25](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L25)).

### What the raters scored

5 is best. Each cell is the mean of three raters.

[The first rating](https://github.com/kalonji-tools/purba/issues/1854#issuecomment-8120270100), criterion 9, "what the key tells":

| `cases-at-once` | `numprocesses` | `jobs` | `parallel` | `test-threads` |
|--:|--:|--:|--:|--:|
| 4.33 | 3.33 | 2.67 | 2.33 | 2.00 |

Criterion 8, "what the line tells", where A names the value and the rule, and B also says what to write. [The first rating](https://github.com/kalonji-tools/purba/issues/1854#issuecomment-8120270100) scored three seeds. [The second](https://github.com/kalonji-tools/purba/issues/1855#issuecomment-8120680030) scored the first rating's B as its A, beside the fixes as its B.

| seed | first, A | first, B | second, A | second, B |
|---|--:|--:|--:|--:|
| 2. `purba --cases-at-once 0` | 4.00 | 4.67 | 3.33 | 4.67 |
| 3. `cases-at-once = "auto"` under `[tool.purba]` | 4.00 | 5.00 | 3.67 | 4.33 |
| 4. `cases-at-once = 8` in `~/.config/purba/purba.toml` | 2.00 | 4.00 | | |
