# The cases of a run can share one stock

## Context and Problem Statement

A [case](../../CONTEXT.md#case) that needs a server gets it from a `Samples` [stock](../../CONTEXT.md#stock), and each case pays for the start of a server of its own.
[A load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) charges each case for a server that its module starts.
No title on `main` says that many cases share one stock.
That is a judgement.

| fact | source |
|---|---|
| `sample` starts the server for each case, and `discard` stops it | [the record of a stock's undo after an interrupt, L45 at `69129938`](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L45) |
| PostgreSQL's 5 cases in two modules took 1,232 ms with one server for the run, 2,037 ms with one for each module and 3,442 ms with one for each case; on pytest, one for the session took 973 ms; each is the median of 5 runs | [`cost.txt` L1-L13 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/cost.txt) |
| from 10 to 40 Redis cases, a run with a shared stock went from 715 ms to 1,335 ms, and a run with no stock from 365 ms to 497 ms, so each case of the first cost about 16 ms more | [`cost.txt` L14-L15 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/cost.txt), [`cost-40-cases.txt` L2-L3 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/cost-40-cases.txt) |
| where the process that held the stock was a fork of the first module's zygote, a `start` that read `os.environ` got the value that this module had set; where that process imported the class again, it did not | [`names-zygote.txt` L30-L42 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/names-zygote.txt), [`names.txt` L30-L35 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/names.txt), [`issuecomment-8157839262.md` L11](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/issuecomment-8157839262.md) |
| after a Ctrl-C, the undo of a case's own stock on the server failed where the server was in purba's process group, and worked where the server was in another | [`signals-undo-and-own-session.txt` L1-L16, L25-L40 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/signals-undo-and-own-session.txt) |
| after a SIGKILL to purba in a slow `stop`, the server lived on in 6 of 6 runs in purba's process group, and in 0 of 6 in another | [`signals-stop-repeated.txt` L1-L4 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/signals-stop-repeated.txt) |
| a server that started a session of its own outlived a second interrupt during its `stop`, and a SIGKILL to purba | [`signals-undo-and-own-session.txt` L54-L59, L79-L82 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/signals-undo-and-own-session.txt), [`issuecomment-8157839262.md` L66](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/issuecomment-8157839262.md) |
| after a SIGKILL to purba, the undo of a case's own stock on the server failed, because the server had stopped | [`signals-undo-and-own-session.txt` L73-L77 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/signals-undo-and-own-session.txt), [`issuecomment-8157839262.md` L59](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/issuecomment-8157839262.md) |
| a `Popen`, a socket and a Redis client cannot cross to the process of a case | [`values.txt` L17-L24 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/values.txt) |
| a key of the module's name and the class's name gave one server to two classes, each in a file of its own; a key of the file and the class's name gave each its own | [`names-key-without-file.txt` L1-L6 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/names-key-without-file.txt), [`names.txt` L23-L28 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/names.txt) |
| rows that a case wrote to disk outlived a new start, and each later case failed on them | [`new-trust.txt` L37-L53 at `ccef3219`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/new-trust.txt) |
| on ease of use, three blind raters gave pytest a mean of 4.00, the base of its own 3.67 and the keyword 3.00; on clarity, they gave the base 4.00 and the keyword 3.67; on five more criteria, those two got the same score | [`issuecomment-8159103437.md` L7-L17](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/issuecomment-8159103437.md) |
| on the four faults where one test harms another, pytest's lines name the test that suffers, and not the test that did it | [`issuecomment-8159103437.md` L41](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/issuecomment-8159103437.md) |
| two of the three left `shared=True` out, and no line told them; each case then got a server of its own | [`issuecomment-8159103437.md` L37](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/issuecomment-8159103437.md), [`out.txt` L1-L7 at `7774547d`](../evidence/the-cases-of-a-run-can-share-one-stock/keyword-left-out/out.txt) |
| on what a line tells, the raters scored the lines that also say what to do higher on seven faults, and the same on the control | [`issuecomment-8159103437.md` L19-L32](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/issuecomment-8159103437.md) |
| after a change that landed late, a line that names the case that ran named a case that did nothing | [`issuecomment-8157839262.md` L93-L98](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/issuecomment-8157839262.md) |
| where purba ran only the case during which it saw a late change, its line could name an innocent case | [`issuecomment-8159103437.md` L45](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/issuecomment-8159103437.md) |
| where purba also ran the case before that one, its line named the case that made the change, or none, in each of 8 orders at N=1 and at N=4 | [`scenarios.py` L55-L81 at `7774547d`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/scenarios.py), [`out.txt` L1-L108 at `7774547d`](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/out.txt) |
| a second run took its first fingerprint from what the first run left on disk, and no line said so | [`issuecomment-8159103437.md` L47](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/issuecomment-8159103437.md) |

## Considered Options

- **A server for each case, as on `main`.** Each case pays for a start. The row of PostgreSQL gives the times.
- **One stock for each module.** The run pays for a start in each module. The same row gives the times.
- **A keyword on `Samples`, as `class WebServer(Samples[str], Fingerprints[str], shared=True)`.** Where a tester leaves `shared=True` out, each case gets a server of its own, and no line says so.
- **A line that says only what purba saw.** The raters scored it lower on each fault where the two lines differ.
- **Block each later case that takes the changed stock, as for a `Checkpoints` stock.** One case then stops each later case that takes the stock.
- **For a late change, name the case that ran, as each breach after a case does.** That case can be innocent.
- **For a late change, a run alone of only the case during which purba saw it.** Its line can name an innocent case.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, fixtures

**The cases of a [run](../../CONTEXT.md#run) can share one [stock](../../CONTEXT.md#stock), which purba starts once.**
The run then pays for one start, as the row of PostgreSQL shows.
On ease of use, its form scored below pytest.
[A blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form](a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md#decision-outcome) asks why a form below the top mean wins.
It wins because pytest's lines name the test that suffers, and not the test that did it.

```python
class WebServer(Shared[str], Fingerprints[str]):
    def start(self) -> str: ...                            # once, as the first case takes it
    def stop(self, value: str, /) -> None: ...             # once, at the end of the run
    def fingerprint(self, value: str, /) -> object: ...    # before and after each case

def test_get(url: str = use(WebServer)) -> None: ...
```

- **purba starts it as the first case takes it, and stops it at the end of the run.** A run whose cases do not take it starts nothing.
- **Files that are built once, such as a wheel, take the same form as a server.** `start` builds them and returns their path, and `stop` removes them.
- **A process that runs no test holds it.** That process imports the class again. It has a process group of its own, so a Ctrl-C does not end the server before the undo of a case.
- **A case gets a copy of what `start` returned.** purba refuses a value that cannot cross to the case, such as a `Popen`, a socket or a Redis client.
- **Two modules name one stock when they import the class from one file.** The key of a stock is that file and the name of the class in it. purba refuses a class that its own name does not give in its file, such as one that a function makes.
- **A shared stock may take another shared stock in its `__init__`.** It may not take a stock of one case, which is a `Samples` or a `Checkpoints` stock.
- **purba refuses a value that a case sets for a shared stock, as `stock-parameter-set`, also under a suppression.** Each later case would get that value too. So its line offers no suppression. The same holds for a value that a case sets for a fixture that the shared stock takes.
- **purba refuses an `async` method of a shared stock, also in an async test.** The process that holds the stock has no event loop. The line says to make the method a plain `def`, which can call `asyncio.run`.
- **When a case changed it, the case keeps its outcome and gets `stock-left-changed`.** purba stops the stock, and starts a new one for the next case that takes it. A stock of one case that sits on it undoes a change before purba compares the fingerprints.
- **purba takes no fingerprint of a shared stock around a [reading](../../CONTEXT.md#reading).** A change that a reading made shows after the case.
- **After a case that purba killed at its [time limit](../../CONTEXT.md#time-limit), purba compares the fingerprints as after each other case.** Such a case blocks no later case of a shared stock by itself.
- **When the `restore` of a stock of one case leaves the shared stock changed, the case gets the line of its own stock alone.** Both lines would name the same change.
- **For a late change, purba names a case only when a run of that case alone changed the stock too.** A late change lands after its case ended. purba first runs the case during which it saw the change. When that run leaves the stock as it was, purba runs the last earlier case of the module that took the stock. It runs only that one when it saw the change between two cases.

  After the run of the earlier case, purba watches the stock. It watches for at least as long as the change took to show after that case first asked for the stock. So a slow run does not hide the change. When no run changes the stock, the line sits on the module and names no case as the cause. Those runs print nothing.
- **Where purba cannot run again the case during which it saw the change, the line of that case says what to do.** Such a run needs a new start. When that start fails, or gives another fingerprint, the line tells the tester what to change in `stop`. When that run ends before it takes the stock, the line gives no reason, and says to run the case alone. Where purba cannot run the earlier case again, the line sits on the module and names no case as the cause.
- **After purba runs a case again, it stops each shared stock that the run took.** Otherwise purba could charge the next case with a late change of that run.
- **When the first fingerprint of a new start differs from that of the first start, purba blocks each later case that takes the stock.**
- **Each call of `start`, `stop` and `fingerprint` has a clock of its own.** Its limit is the time limit that the dial `timeout` sets for the run.
- **purba tries a start once.** One that raises, or runs past its clock, is a [project error](../../CONTEXT.md#project-error) of the case that asked for it. purba blocks each later case that takes the stock.
- **What `stop` raises, or a `stop` that runs past its clock, is a project error of the module that took the stock first.** A process that `stop` leaves alive is one too, under the name `stock-left-process`, and purba ends that process. No suppression reaches that name. Its module changes with the selection, so a suppression there would come and go.
- **At a first [interrupt](../../CONTEXT.md#interrupt), purba stops the stock after the undo of the case.** An interrupt during a `start` or a `fingerprint` ends that call. At a second interrupt, purba kills the process that holds the stock, and its process group. After an interrupt, purba takes no fingerprint and runs no case again, so no line tells of a change.
- **A [replay](../../CONTEXT.md#replay) takes the stock that its case took.** purba starts no new one for it.
- **Where a test has cases, a line names the function and the case, as `give test_given::picked a stock of its own`.**
- **What a stock writes shows only under a line that names the stock.** So the log of a server stays hidden when a case that used it fails.
- **A `breakpoint()` in a method of a shared stock does nothing.** [A debugger stops only in the tester's code, and in the process of the case](a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md#decision-outcome) holds for it too, and no case runs in the process of a shared stock.
- **A run holds at most 64 shared stocks at once.** One more is a project error of the case that asked for it.

```text
test_a project error: [stock-left-changed] WebServer after the case: give test_a a stock of its own on WebServer, which undoes the change
test_a project error: [stock-left-changed] WebServer after the case: run test_a alone to see whether it changes WebServer
test_a project error: [stock-left-changed] WebServer after the case, late: test_b alone leaves it as it was: let test_a wait for the change
test_web.py project error: [stock-left-changed] WebServer after test_c, which alone leaves it as it was: an earlier test changed it late
test_a project error: [stock-left-changed] WebServer after the case, and a new start of WebServer gives another fingerprint: let stop remove what start reads
test_a project error: [stock-left-changed] WebServer after the case, and a new start of WebServer fails: let stop free what start needs
test_a project error: WebServer.fingerprint raised ConnectionError: … after the case: look in test_a for what ends WebServer
test_b blocked: test_a left WebServer changed, and a new start of WebServer gives another fingerprint: expected '', reading 'x': let stop remove what start reads
test_a project error: WebServer.start gave a Process, which cannot reach the process of a case: TypeError: …; give an address, and let each case connect
test_a project error: WebServer, which the cases of a run share, takes Folder, a stock of one case: give WebServer a value that outlives a case
test_web.py project error: [stock-left-process] WebServer.stop left python alive (pid 4242: python -m http.server 8001): end it in stop
```

**Downside:**

- **A new start is no full undo.** What a case wrote to disk stays, unless `stop` removes it. A second run then takes its first fingerprint from what stayed, and no line says so.
- **purba sees only what `fingerprint` reads.** A server with no state still needs one.
- **A change that a case makes in only some of its runs can put the blame on an innocent case, or on none.** That is a judgement.
- **purba does not run a case of an earlier module again, so it never names such a case.**
- **A change costs one more run of its case and one more start, when an earlier case took the stock.** A late change can cost a second run, a second start and the wait.
- **No limit stands on new starts.** A run whose every case changes the stock starts one for each case.
- **A case that takes a shared stock costs more than one with no stock.** The row of the Redis cases gives the times.
- **A server that starts a session of its own can outlive a second interrupt during its stop, and a SIGKILL to purba.**
- **After a SIGKILL to purba, the stock stops and waits for no case.** So the undo of a stock that sits on it fails.
- **A fingerprint that never gives the same value blames the first case that takes the stock.** purba then blocks each later one, as [`weak.txt` L2-L10](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-build-probe/weak.txt) shows.
- **A case that hangs and changes the stock runs to its time limit twice,** when an earlier case took the stock, as [`weak.txt` L11-L25](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-build-probe/weak.txt) shows.
- **One change can show in two shared stocks, when one sits on the other.** It then gets a line for each.
- **On a busy machine, a late change can show only after one more case took the stock and ended.** purba then does not run alone the case that made the change, so its line can name no case. That is a judgement.
- **No rater saw the line that names no case, or the pid and the command in the line of `stock-left-process`.** No rater saw the two lines on a new start after the case. No rater saw a line that names a function and its case. No rater saw the line of a value for a fixture that the stock takes. No rater saw the line that refuses a suppression of `stock-left-process`, or the line that says to run a case alone.
- **No probe ran on a server in a container.**

## Confirmation

`mise run test:wheel` checks in `tests/shared_stock.bats` that two modules and a replay take one start, and that the run ends with its `stop`.
It checks there the key of a stock and the copy of its value in each case.
It checks there the order of two stocks when one takes the other.
It checks there the line of a change, of a late change, of a method that raises, and of a case that ends the stock.
It checks there which test or which module each of those lines names.
It checks there each refusal, the clock of each call, and that a run holds 64 shared stocks and no more.

It checks there what a stock writes, and which case purba charges with a file that the stock changes.
It checks there that a `breakpoint()` in `start` does nothing.

`tests/interrupt.bats` checks a first and a second interrupt in a case, in `start`, in `fingerprint` and in `stop`.
`tests/guard.bats` checks a SIGKILL to purba in a case and in `start`.
`tests/timeout.bats` checks a case that purba killed at its time limit.
`tests/fork.bats` checks a refused fork of the process of a stock.
`tests/strictness.bats` checks that no suppression reaches `stock-left-process`.

`mise run test:rust` checks in `crates/execution/src/process/guard.rs` that a first interrupt signals the process of a stock only while its `start` or its `fingerprint` runs.

No command checks a server in a container.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) lets the module `run` of execution say when the stock starts and stops.
[purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) lets two test files import one class from a file beside them.
[A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome) holds for a shared stock too.
These records name this one as an exception:

- [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome)
- [A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome)
- [purba runs an async case on a loop of its own, in one task from its first input to its last undo](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome)
- [The Rust/Python seam is a kit of pieces that a test imports and that fit together](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome)
- [purba crosses the seam in execution, assertion, parsing, fixtures and kit](the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome)
- [purba waits in one loop, and the guard holds the clock](purba-waits-in-one-loop-and-the-guard-holds-the-clock.md#decision-outcome)
- [A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome)
- [A first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome)
- [An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome)
- [When purba dies by SIGKILL, a guard process ends the run](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome)
- [Execution runs the modules of a run](execution-runs-the-modules-of-a-run.md#decision-outcome)
- [At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome)
- [An error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome)
- [A blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome)
- [A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome)

[Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841) decided this record.
[Do the candidates for a stock that the cases of a run share hold?](https://github.com/kalonji-tools/purba/issues/1925) measured it.

## Evidence

- **[shared-stock-answers](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-answers/).** The agent's table of the answers on [Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841), as it read on 2026-12-28.
- **[shared-stock-decision](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-decision/).** The agent's spec on [Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841), as it read on 2026-12-28. It reads `main` at `f7f5ba2f9dac95800e949b58e73430a554717c15`.
- **[shared-stock-prototype](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-prototype/).** The agent's findings on [Do the candidates for a stock that the cases of a run share hold?](https://github.com/kalonji-tools/purba/issues/1925), as they read on 2026-12-28, and nine files of `proto/1925/raw/` on the branch `proto/1925-shared-stock` at `ccef3219`. Each ran on Linux, on CPython 3.12.15, on a wheel of `50b6ad59`.
- **[shared-stock-rating](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-rating/).** The agent's findings on [How do raters who know nothing of the design score a stock that the cases of a run share, on a base of its own beside a keyword on `Samples`, and its lines with and without what to do?](https://github.com/kalonji-tools/purba/issues/1928), as they read on 2026-12-28, and the three files of `proto/1928/proof/` on the branch `proto/1928-shared-stock-rating` at `7774547d`. `proof.sh` ran the projects of `scenarios.py` on a wheel of `c73fca0c`, and wrote `out.txt`.
- **[keyword-left-out](../evidence/the-cases-of-a-run-can-share-one-stock/keyword-left-out/).** The file `out.txt` of `proto/1928/claims/keyword-left-out/` on the branch `proto/1928-shared-stock-rating` at `7774547d`. It is what purba printed for five cases of a stock on `Samples` with `shared=True` left out.
- **[shared-stock-build-probe](../evidence/the-cases-of-a-run-can-share-one-stock/shared-stock-build-probe/).** `weak.sh` shows two weak points of a shared stock, and `weak.txt` holds what it printed. It ran on a wheel of `8ab35538`, on Linux with CPython 3.14.4, on 2027-01-01.
