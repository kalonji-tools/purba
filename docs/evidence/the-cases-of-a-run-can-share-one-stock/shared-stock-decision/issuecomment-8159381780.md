## Spec

**The cases of a run can share one stock, which purba starts once.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1841#issuecomment-8159381196). Each line of a record below is at `f7f5ba2f`. No line of `crates/` changes. [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.

### 1. One new record

No title on `main` says that many cases share one stock (a judgement).

**"The cases of a run can share one stock"** Reach: `crates/**` `tests/**`. Area: execution, fixtures.

```python
class WebServer(Shared[str], Fingerprints[str]):
    def start(self) -> str: ...                            # once, as the first case takes it
    def stop(self, value: str, /) -> None: ...             # once, at the end of the run
    def fingerprint(self, value: str, /) -> object: ...    # before and after each case

def test_get(url: str = use(WebServer)) -> None: ...
```

- **purba starts it as the first case takes it, and stops it at the end of the run.** A run whose cases do not take it starts nothing.
- **Files that are built once take the same form.** `start` builds them and returns their path, and `stop` removes them.
- **A process that runs no test holds it.** That process imports the class again. It has a process group of its own, so a Ctrl-C does not end the server before the undo of a case.
- **A case gets a copy of what `start` returned.** purba refuses a value that cannot cross to the case, such as a `Popen`, a socket or a client.
- **Two modules name one stock when they import the class from one file.** The key is that file and the name of the class in it. purba refuses a class that a function makes.
- **A shared stock may take another shared stock in its `__init__`, and no stock of one case.**
- **When a case changed it, the case keeps its outcome and gets `stock-left-changed`.** purba stops the stock, and starts a new one for the next case that takes it. A stock of one case that sits on it undoes a change before purba compares.
- **For a late change, purba names a case only when a run of that case alone changed the stock too.** It first runs the case during which it saw the change. When that one leaves the stock as it was, purba runs the case before it, and waits as long as the change took. When neither run changes the stock, the line sits on the module and names no case as the cause. Those runs print nothing.
- **When a new start gives another first fingerprint than the first start, purba blocks each later case that takes the stock.**
- **purba tries a start once.** One that raises, or runs past its clock, is a project error of the case that asked for it. purba blocks each later case that takes the stock.
- **Each call of `start`, `stop` and `fingerprint` has a clock of its own, as long as the time limit of a case.**
- **What `stop` raises, and a process that it leaves alive, is a project error of the module that took the stock first.** purba ends that process. The name of the second is `stock-left-process`, and no suppression reaches it.

The lines:

```text
test_a project error: [stock-left-changed] WebServer after the case: give test_a a stock of its own on WebServer, which undoes the change
test_a project error: [stock-left-changed] WebServer after the case, late: test_b alone leaves it as it was: let test_a wait for the change
test_web.py project error: [stock-left-changed] WebServer after test_c, which alone leaves it as it was: an earlier test changed it late
test_a project error: WebServer.fingerprint raised ConnectionError: … after the case: look in test_a for what ends WebServer
test_b blocked: test_a left WebServer changed, and a new start of WebServer gives another fingerprint: expected '', reading 'x': let stop remove what start reads
test_a project error: WebServer.start gave a Process, which cannot reach the process of a case: TypeError: …; give an address, and let each case connect
test_a project error: WebServer, which the cases of a run share, takes Folder, a stock of one case: give WebServer a value that outlives a case
test_web.py project error: [stock-left-process] WebServer.stop left python alive (pid 4242: python -m http.server 8001): end it in stop
```

- **Considered Options:** those of the third column of the answers.
- **Downside.**
  - A new start is no full undo. What a case wrote to disk stays, unless `stop` removes it. A second run then takes its first fingerprint from it, and no line says so.
  - purba sees only what `fingerprint` reads. A server with no state still needs one.
  - A change that happens only in some runs can put the blame on an innocent case, or on none (a judgement).
  - purba does not run a case of an earlier module again, so such a case is never named.
  - A late change costs up to two more runs of a case, a new start for each, and the wait.
  - No limit stands on new starts. A run whose every case changes the stock starts one for each case.
  - A case that takes a shared stock costs about 16 ms more than one with no stock.
  - A server that starts a session of its own can outlive a second interrupt during its stop, and a SIGKILL to purba.
  - No probe ran on macOS, or on a server in a container.
- **Confirmation.** No command checks it yet.
- **Evidence.** A copy of the answers, of this spec, of `proto/1925/` at `ccef3219`, and of `proto/1928/` at `7774547d`.

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [a stock's undo, L126](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L126), and its figure | the fixture of a stock subclasses one of `Samples` and `Checkpoints` | one of `Samples`, `Checkpoints` and `Shared` |
| [the same, L86-L90](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L86-L90) and [L160](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L160) | "both or neither", and `add Samples or Checkpoints` | "more than one, or none", and `add Samples, Checkpoints or Shared` |
| [a stock's undo after an interrupt, L45](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L45) | a fixture that starts a server is the fixture of a `Samples` stock | of a `Samples` or a `Shared` stock |
| [a load's process, L64, L69, L82](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L64-L82) | a test gets a server from a `Samples` stock, each case pays for the start, and this issue is open | or from a `Shared` stock, whose start the run pays once, and links the new record |
| [the interrupts, L58](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md?plain=1#L58) | each process of the run stays in purba's process group | but for the process that holds a shared stock |
| [the guard, L84](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md?plain=1#L84) | the processes that the guard ends | and each process that holds a shared stock |
| [a suppression, L57](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L57) | the names that no suppression reaches | and `stock-left-process` |
| [no plan of a run, L33](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/purba-makes-no-plan-of-a-run.md?plain=1#L33) | links this issue | links the new record |

[A case that takes a stock runs alone](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L41-L48) keeps its words, and holds for a shared stock too. `CONTEXT.md` gains no term.

### 3. The facts that the person weighed

| fact | source |
|---|---|
| one server for the run: PostgreSQL's 5 cases in 1,232 ms, 3,442 ms with one for each case, and 973 ms on pytest | [`cost.txt`](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/cost.txt) |
| the form: 3.67 beside 3.00 on ease of use, 4.00 beside 3.67 on clarity, and level on five criteria | [the rating](https://github.com/kalonji-tools/purba/issues/1928#issuecomment-8159103437) |
| the words: higher on seven faults of eight, and level on the control | the same |
| a late change, on eight orders at N=1 and at N=4: purba names the case that did it, or none, and no innocent one | [`out.txt`](https://github.com/kalonji-tools/purba/blob/7774547d/proto/1928/proof/out.txt), on a wheel of `c73fca0c` |
| a `Popen`, a socket and a client cannot cross to a case | [`values.txt`](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/values.txt) |
| rows on disk survive a new start | [`new-trust.txt`](https://github.com/kalonji-tools/purba/blob/ccef32192df0edd8bc194a9f3b05ea29f2486149/proto/1925/raw/new-trust.txt) |

**Disclosed:**

- **No rater saw two pieces of the lines.** They are the line that names no case, and the pid and command in the line of `stock-left-process`. Two raters asked for the second.
- **`stock-left-process` takes no suppression, unlike `process-left-alive`.** The module on its line is the one that took the stock first, and that changes with the selection. So a suppression there would come and go.
- **The clock of a start follows the time limit of a case.** The prototype used 60 s for both, and no round asked.
- **After a `restore` that did nothing, the case gets two lines: one for its own stock and one for the shared stock.** Both name the right case, and the second gives advice that the tester already followed. The build drops the second line.
- **A test file cannot import the class from another file today.** The build of [`pythonpath`](https://github.com/kalonji-tools/purba/blob/f7f5ba2f/docs/decisions/purba-puts-the-folders-of-pythonpath-after-the-base-folder.md) comes first, or two files cannot share a stock.

Assisted-by: Claude:claude-opus-5-6
