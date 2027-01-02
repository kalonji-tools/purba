# purba waits in one loop, and the guard holds the clock

## Context and Problem Statement

On `main`, purba runs one [case](../../CONTEXT.md#case) at a time, and waits for the next frame of that case alone.
[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets several cases run at once.
[At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) needs a clock.
No title on `main` says what purba waits for, or which process holds the clock.

Each probe ran on Linux. `stuck.py` set a time limit of 1 s, and `replays.py` set none.

| fact | source |
|---|---|
| the prototype of cases side by side reads the oldest case that it did not read yet, and asks for its replays before it reads the next one | [`hand.rs` L232, L243 at `e169c440`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/joint-prototype/hand.rs), [`zygote.rs` L491, L591 at `e169c440`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/joint-prototype/zygote.rs) |
| with 4 cases at once, 40 tests took 621 ms with no replay, and 2,737 ms with one replay for each of 39 tests | [`replays.txt` L3, L7 at `4a03d08c`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/replays.txt), [`replays.py` at `4a03d08c`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/replays.py) |
| in the prototype of the time limit, the guard holds the clock, and purba reads what the limit did from memory that the run shares | [`limit.rs` L1-L8 at `b623e9de`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/time-limit-prototype/limit.rs) |
| in that prototype, a Ctrl-Z stops the guard too, so a run that stands still uses up no limit | [`limit.rs` L9-L11 at `b623e9de`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/time-limit-prototype/limit.rs) |
| that limit also stops a load that hangs in C code | [`issuecomment-8141483514.md` L3](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/time-limit-prototype/issuecomment-8141483514.md) |
| while nobody read purba's output for 4 s, a test that hung lived 1.0 s with the clock in the guard, and 5.0 s with the clock in purba | [`stuck.txt` L1-L9 at `4a03d08c`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/stuck.txt) |
| the clock in the guard then made two failed tests `timed out`, because each one still waited for purba to read its result | [`stuck.txt` L1-L3 at `4a03d08c`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/stuck.txt) |
| with the clock of such a case still, purba printed each of them as failed | [`stuck.txt` L4-L6 at `4a03d08c`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/stuck.txt) |
| once something killed the guard, a test that hung ran on with the clock in the guard, and lived 1.1 s with the clock in purba | [`stuck.txt` L10-L18 at `4a03d08c`](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/stuck.txt) |

## Considered Options

- **purba reads the cases in the order of the tests, as in the prototype of cases side by side.** A case that ended gets its replays only after purba reads each case before it.
- **purba's own process holds the clock.** The clock then stops while purba waits for somebody to read its output, and a test that hangs lives on.
- **The clock of a case runs on while the case hands in its result, as in the prototype of the time limit.** Two failed tests then printed as `timed out`.

## Decision Outcome

**Reach:** `crates/**` `/.cargo/clippy.toml`

**Area:** execution

**purba waits in one loop, and the guard holds the clock.**
The loop wakes for whatever comes first: a frame of any case, the end of a process, or an [interrupt](../../CONTEXT.md#interrupt).

- **The [guard](../../CONTEXT.md#guard) asks a case to stop at its limit, and kills it 10 s later.** So a purba that waits for somebody to read its output delays no limit.
- **The clock of a case stands still while the case hands purba what it found.** So a late read never makes a failed case print as `timed out`.
- **A Ctrl-Z stops the guard with the rest of the run.** So the clock of each case stands still until `fg`.
- **A case gets its replays as soon as its own result is in, also while an earlier case runs.** The lines still print in the order of the tests.
- **The same loop serves a run of one case at a time, and a run of several cases at once.**
- **Outside the loop, purba waits for the process of a stock that [the cases of a run share](the-cases-of-a-run-can-share-one-stock.md#decision-outcome).** It waits there for an answer and for the end of that process. [A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome), so no other case waits then. purba also waits outside the loop for [a holder](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome), as it loads libraries, as it forks, and as it ends. No case runs then.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) names the modules, and the one that ends each process.
[When purba dies by SIGKILL, a guard process ends the run](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) holds the other job of the guard.

**Downside:**

- **Without its guard, a run has no time limit.** The operating system can refuse the guard, and something can kill it. No line says that the run has no guard.
- **The guard has two jobs.** It holds the clock, and it ends the run when purba dies.
- **That the one loop saves the time of the replays is a judgement.** No run measured it on a build.

## Confirmation

`mise run test:wheel` runs these tests in `tests/zygote.bats`:

- `a zygote that dies ends its case, though a process that the test forked runs on` gives the loop the end of a process, and then a frame, while the pipe stays open.
- `a load that exits stops its module, though a process that it forked runs on` gives the loop the end of a process, and no frame.

It runs these tests of the clock in `tests/timeout.bats`:

- `the time that a test waits for purba to take its result does not count` stops purba alone while a case hands in its result.
- `a test that hangs as purba stands still ends at its time limit` stops purba alone while a case runs.
- `the time that a Ctrl-Z holds a run does not count` stops the whole run.

`mise run test:rust` runs `an_interrupt_ends_the_wait_once_though_no_frame_comes` in `crates/execution/src/run.rs`, which gives the loop an interrupt and no frame.
It also runs `crates/execution/tests/interrupt_replay_arrived.rs`, where an interrupt arrives while a replay runs.

`mise run lint:rust` refuses a call of `poll` outside the loop, but for the one in `crates/execution/src/process/guard.rs` that carries an `#[expect]`. The guard is a process of its own, and the loop runs only in purba. A zygote and a holder call the function that holds the `poll` of the loop. Each one waits there for a request of purba, and for the end of a process that it forked. The lint misses `select`, and each other function that waits for a descriptor. The reviewer looks for one.

In `tests/cases_at_once.bats`, `the lines keep the order of the tests, and the next test starts as a case ends` checks a replay beside an earlier case that runs.

[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided this record.
[Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812) and [Do the candidates for the time limit of a test hold?](https://github.com/kalonji-tools/purba/issues/1897) built the two prototypes.

## Evidence

- **[joint-prototype](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/joint-prototype/).** Two files of the branch `proto/1812-joint`, which ran the cases of a module side by side.
- **[time-limit-prototype](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/time-limit-prototype/).** The agent's answer on [Do the candidates for the time limit of a test hold?](https://github.com/kalonji-tools/purba/issues/1897), as it read on 2026-12-29, and `limit.rs` of the branch `proto/1897-time-limit`.
- **[clock-probe](../evidence/purba-waits-in-one-loop-and-the-guard-holds-the-clock/clock-probe/).** Two scripts and what they printed on 2026-12-29, on Linux and CPython 3.14.4. They ran a wheel of the source at `4a03d08c`, on the branch `proto/1785-shape`. A variable there moves the clock to purba, and another one makes the clock of a case stand still.
