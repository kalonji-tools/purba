## Spec

**A case may run for 60 s, unless `timeout` says otherwise. Then purba asks it to stop, and kills it 10 s later.** The person decided it on 2026-12-28, in two rounds of this grilling and after two blind ratings: [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1897#issuecomment-8141482846), [the picks of the first rating](https://github.com/kalonji-tools/purba/issues/1900#issuecomment-8141876937) and [of the second](https://github.com/kalonji-tools/purba/issues/1901#issuecomment-8142144636). Each purba line below is at `1652588e`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds the clock.

### 1. Two new records

[A new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46). [The record of the time limit, L32](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L32) says that purba stops such a test, and no title on `main` says after how long, or how (a judgement). Neither record has a command that checks it yet.

**"A case may run for 60 s, unless a comment, a flag, a variable or the project sets `timeout`"** Area: execution, configuration.

- **The default is 60 s.** The slowest test of six real suites took 8.3 s.
- **Each process has a clock of its own.** One clock covers the inputs of a case, its test and its undo. Each [replay](https://github.com/kalonji-tools/purba/blob/1652588e/CONTEXT.md?plain=1#L335), and each fork that reads one expectation alone, has another.
- **The load of a module has the same limit, and so has its end**, when Python runs the module's `atexit` functions.
- **The name of the dial is `timeout`, and its value is a whole number of seconds, 1 or more, with its unit.** The space is optional: `60 s` and `60s` are one value. A bare number, `0` and another unit are errors. So no value turns the limit off.

  | order | where | example |
  |:-:|---|---|
  | 1 | a comment above one test | `# purba: timeout[300 s]` |
  | 2 | the command line | `purba --timeout 60s` |
  | 3 | the environment | `PURBA_TIMEOUT=60s` |
  | 4 | the project | `timeout = "60 s"` under `[tool.purba]` |

- **The user's file and the system's file may not set it**, because it can change an outcome.
- **The comment stands where a known failure stands, and covers each case of its test, with its replays.** It can raise the limit or lower it. Two on one test are a project error. A load and an end take the limit of the run, because no comment stands above them.
- **Considered Options.** No limit until a level sets one: a hang then holds the run by default. 300 s: each hang costs five minutes. A clock for the test's body alone: a fixture that hangs never ends. One clock for a case and its replays: more asserts leave less time. A load with no limit: the run never ends. The name `time-limit`: it has two spellings, and scored the same. A bare number: it does not say its unit. Minutes beside seconds: `300 s` and `5 min` are two ways to write one value.
- **Downside.**
  - A test that is only slow stops at the limit.
  - A case with replays can take longer than its limit in all.
  - A module that needs more than 60 s to load raises the limit of each test.
  - Of 245 limits that public projects set, 129 are above 60 s. So a project with slow tests sets its own.

**"At its time limit, purba asks a case to stop, and kills it 10 s later"** Area: execution, reporting.

- **purba asks first, so the undo of the case runs.** In a sync test, the ask raises an exception that `except Exception` does not catch. In an async test, it cancels the test's task. When a task holds the loop, as `time.sleep` does, the ask raises in that task too.
- **The ask never cuts an undo that already runs.** The undo has the 10 s to end.
- **A process still alive 10 s after the ask gets SIGKILL.** No dial sets the 10 s, which [the guard](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md?plain=1#L51) gives too. purba then blocks each later case of a stock that the killed case had open.
- **The case has the [outcome](https://github.com/kalonji-tools/purba/blob/1652588e/CONTEXT.md?plain=1#L231) `timed out`, whatever it does after the ask.** So a test that catches the ask and passes is `timed out`, and so is a known failure. The run goes on, exits 4 unless a case failed, and names the case in its rerun.
- **A replay, or a fork that reads one expectation alone, that runs past its limit makes its case `timed out`.** The first row names the expectation.
- **A load or an end past the limit is a project error of the module.** A load blocks each test of the module.
- **The line of a kill says why, and each call of the project's own code is a row, innermost first:**

  ```text
  test_report.py::test_sends_the_report timed out: 60 s; it went on when asked to stop, so purba killed it
      in send() at shop/report.py:7
      in send_until_it_works() at shop/report.py:15
      in test_sends_the_report() at test_report.py:11
  test_report.py::test_starts_with_five_pears blocked: test_report.py::test_sends_the_report left Stock unchecked
  test_stock.py::test_waits_for_plums timed out: 60 s
      in wait_for() at shop/stock.py:22
      in test_waits_for_plums() at test_stock.py:16
  test_server.py project error: its load ran past 60 s
      in wait_until_up() at shop/server.py:12
      in <module>() at test_server.py:3
  test_audit.py project error: Python's exit ran past 60 s
      in flush() at shop/audit.py:19
  ```

- **A case that calls the debugger has no limit from then on**, also while it waits for its turn.
- **Ctrl-Z pauses the clock.**
- **A case that an interrupt reached before its limit stays `interrupted`.** The limit still ends it, so one Ctrl-C also ends a test that is stuck in C code, at the limit plus 10 s.
- **Considered Options.** `raised`: the test raised nothing. `failed`: no expectation broke. A kill with no ask: the stock stays changed. An ask that cuts a running undo: the stock is left half undone. A cancel alone in an async test: a test that holds the loop is killed, with no undo. A hung end as a notice: the run exits 0. A clock that pauses at the debugger, or runs on there: more to build, or a prompt that is lost.
- **Why forms below the top mean.** [A pick below the top mean on the first criterion says why, L79](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L79). On the test that waits, pytest scored 5.00 and the rows 4.00, because pytest prints the source and the values. On the other four files pytest never ended, and scored 1.00.
- **Downside.**
  - No line says how to raise the limit. `(timeout)` after the limit gained nothing.
  - Code that catches everything is often killed, and its stock then stays unchecked. In one rater's loop, the ask got through in 2 of 5 runs.
  - A test that blocks SIGUSR1, or handles it itself, is killed, and its line has no row.
  - A child that the test started can live on, until [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786) is built.
  - After its debugger, a case that hangs ends only at an interrupt.
  - The rows start at the innermost call and do not say so. The two rows of [a load that raised](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md?plain=1#L34) start at the module's top.
  - A stop comes up to 0.2 s late (a judgement, from the code of the prototype).

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [the time limit, L38, L44](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L38-L44) | this issue decides the default, and how | links the two new records |
| [the debugger, L86, L93](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md?plain=1#L86-L93) | does not say whether the limit runs there | it ends there, with a link |
| [an async case, L65, L92, L101](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md?plain=1#L65-L101) | the limit cancels the task, and only SIGKILL ends a test that awaits nothing | it also raises in a task that holds the loop |
| [the exit codes, L65](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md?plain=1#L65) | a case that raised gives 4 | so does one that timed out |
| [the order of the count, L63](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md?plain=1#L63) | known failures, interrupted | `timed out` stands between them |
| [the kinds, L131-L132](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L131-L132) | six outcomes | adds `timed out`, and the project error of a load or an end past the limit |
| [the rerun, L150](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L150), [a line for each case, L65](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L65) | failed, raised, blocked | adds `timed out` |
| [what a case wrote, L48](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md?plain=1#L48) | shows it for failed, raised, interrupted | for `timed out` too |
| [a known failure, L48](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md?plain=1#L48) | `interrupted` wins over the mark | `timed out` does too |
| [a purba comment, L41](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md?plain=1#L41) | suppression, tag, known failure | adds `timeout` |

None of these lines waits for the build: each only adds a case that no test of today's tree reaches (a judgement).

### 3. `CONTEXT.md`

- **A new term, Time limit:** how long one process of a case, or the load or the end of a module, may run before purba stops it. The dial `timeout` sets it.
- **[Outcome, L233](https://github.com/kalonji-tools/purba/blob/1652588e/CONTEXT.md?plain=1#L233)** gains `timed out`.

### 4. The facts that the person weighed

| fact | source |
|---|---|
| the slowest test of six suites took 8.3 s | [`networkx-n16-durations.log`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/networkx-n16-durations.log) |
| of 245 limits of 240 public projects, the median is 120 s, and 129 are above 60 s | [`limits.tsv`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/limits.tsv) |
| each scenario gives the same outcomes on Linux and macOS, and with one case at a time and four | [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1897#issuecomment-8141482846) |
| no case was stopped before its process had run for the limit | the same findings, "Close to the limit" and "macOS" |
| 960 tests that do nothing take 3% to 4% longer | [`cost-linux.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/cost-linux.txt) |
| the words of a kill 4.00 and 3.00, the reason of a kill 4.00 and 3.00, each call 4.67 and 3.00 on the raters' own tests | [`means.txt` of the first rating](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/means.txt), [of the second](https://github.com/kalonji-tools/purba/blob/c158be8ebfd8964710a26bc43830be1dec9d72e1/proto/1901/means.txt) |

### Disclosed

- **No run used 60 s and 10 s**, and none let a laptop sleep. Each scenario ran with 1 s to 3 s.
- **No runner read `timeout` in any of its places.** The raters scored it on paper.
- **No rating scored the line of a wrong `timeout`.** The build writes it in the form of the lines of [`cases-at-once`](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md?plain=1#L60).
- **No rater saw the four fixes on one screen.** The block above joins them.
- **That a killed case leaves no temporary directory is unmeasured.** purba lives on, so it can remove it (a judgement).
- **Both ratings used three raters of one model.** Two raters of the second had notes of the purba project in their context.
