## Spec

**When each test loads its module, the cases of the module run one at a time, at each count of cases at once.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1857#issuecomment-8157667967). Each purba line below is at `0e97bcbf`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.

### 1. One new record

[A new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46). The title of [cases run one at a time if a load leaves a process alive](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md) names a process only.

**"Cases run one at a time if each test loads the module"** Reach: `crates/**` `tests/**`. Area: execution.

- **A load that leaves a Python thread, a file descriptor or a shared mapping makes each test load the module.** So does one that leaves a process alive, and the record of the process keeps its own rule.
- **purba starts a case of such a module after the case before it, and each replay of that case, ends.** The tester wrote a load that runs once. Two loads meet on a port or a file only because each case loads the module.
- **purba knows it before it forks a case.** The first zygote compares its lists just after the load.
- **A list that the zygote cannot read counts here too**, as in [the record of such a load, L40](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L40).
- **No line says so.** A run at N=4 then gives the screen of N=1.
- **Considered Options.**
  - Side by side: in 8 of 15 scenarios, 0 of 12 runs at N=4 gave the outcomes of N=1. A test read what another test wrote to a log.
  - By what the load left: an event loop meets nothing, and a bound port does. A load that left only an event loop had written a csv, and 9 of 80 runs side by side read half of it. What a thread writes does not show in the lists.
- **Downside.**
  - Such a module saves nothing when the count rises, and no line tells the tester why. 20 tests of a module that makes an event loop took 1,173 ms, beside 364 ms side by side.
  - A module whose cases would give the outcomes of N=1 side by side runs them one at a time too, such as one that makes an event loop or opens a file to read.
  - On a CPython without `os.getrandom`, a module that imports `random` is such a module, until [Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832) decides. On uv's 3.13.13 that is 578 of 610 modules of six suites. [Does the zygote count the descriptor that libffi keeps open for `ctypes`?](https://github.com/kalonji-tools/purba/issues/1909) asks it of another descriptor.
  - No probe ran on macOS.
- **Confirmation.** No command checks it yet.
- **Evidence.** A copy of the answers, of this spec, and of `proto/1857/` at `19267c5a`.

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [a case that takes a stock, L49](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L49) | after a load that sends the module to a zygote that loads nothing, the first zygote names the tests that take a stock | the item goes: each case of such a module runs alone, so no zygote names a test |
| [the same, L62 and L68](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L62-L68) | a Downside about that item, and a wait on this issue | the Downside goes, and the wait becomes a link to the new record |
| [a load that leaves a file descriptor or a shared mapping, L34-L35](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L34-L35) | each test loads the module in its own process | also says that these cases run one at a time, and links the new record |
| [each test runs in a process of its own, L38](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L38) | the same, for a Python thread | the same |
| [cases run one at a time if a load leaves a process alive, L50](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md?plain=1#L50) | waits on this issue | links the new record |
| [the cases side by side, L51](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L51) | the list links the record of a process | the list links the new record too |
| [`cases-at-once`, L58](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md?plain=1#L58) · [the next test, L42](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md?plain=1#L42) · [the debugger, L87](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md?plain=1#L87) | name a load that leaves a process alive as an exception | name each load that makes each test load the module, and link the new record |

### 3. The facts that the person weighed

| fact | source |
|---|---|
| one zygote forks up to N cases of its module at once | [the cases side by side, L31](https://github.com/kalonji-tools/purba/blob/0e97bcbf/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L31) |
| each scenario at N=4 gave the outcomes of N=1 one at a time, and 8 of 15 never did side by side | [`scenarios-3.12.15.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/scenarios-3.12.15.txt), [`scenarios-3.14.4.txt`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/scenarios-3.14.4.txt) |
| side by side, test 1 read the line of test 4 in its log | [`file-log-side.out` L1-L4](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/file-log-side.out#L1-L4) |
| the times of 20 tests, the median of 5 runs | [`cost.txt` L5-L7](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/cost.txt#L5-L7) |
| on uv's CPython 3.13.13, 578 of 610 test modules leave `/dev/urandom`, and none leaves anything else | [`left-summary.txt` L2-L8](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/left-summary.txt#L2-L8) |

**Disclosed:**

- **The title is wider than the question.** It covers a process too, and any later reason for each test to load the module. The record of a process then holds one case of this rule.
- **An item of an agreed record goes.** [Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805) decided the item at L49 for a module whose other cases could run side by side. After this decision no such module is left.
- **The six suites ran without their `conftest.py`, and 66 of 676 modules did not load.**
- **The record adds no term to `CONTEXT.md`.**

Assisted-by: Claude:claude-opus-5-6
