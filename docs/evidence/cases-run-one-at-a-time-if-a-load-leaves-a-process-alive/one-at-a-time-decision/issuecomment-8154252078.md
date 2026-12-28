## Spec

**The cases of a module whose load leaves a process alive run one at a time, at each count of cases at once.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1843#issuecomment-8154246745). Each purba line below is at `1fbce502`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.

### 1. One new record

[A new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46). No title on `main` says how the cases of such a module run (a judgement).

**"Cases run one at a time if a load leaves a process alive"** Reach: `crates/**` `tests/**`. Area: execution.

- **purba starts a case of such a module once the case before it, and each replay of that case, has ended.** Each case loads the module, so each starts the process again. The tester wrote one process. Two of them meet on a port or a file only because purba starts one for each case.
- **purba knows it before it forks a case.** The first zygote lists its children just after the load.
- **No line says so.** A run at N=4 then gives the screen of N=1, as for a case that takes a stock.
- **A suppression of `process-left-alive` changes nothing here.** The process is still alive.
- **Considered Options.**
  - Side by side: with a fixed port or a fixed file, 0 of 36 runs at N=4 gave the outcomes of N=1. A test read the server of another case.
- **Downside.**
  - Such a module saves nothing when the count rises, and no line tells the tester why. 20 tests whose load starts a server took 3,991 ms, beside 1,196 ms side by side.
  - A module that would be right side by side waits too. One is a module whose server takes a free port. Another is a module that makes a `multiprocessing.Lock()` as it loads, on CPython 3.14: 20 tests took 5,152 ms, beside 1,537 ms.
  - On macOS, the zygote sees only its own children ([the record of a load's process, L73](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L73)). So the cases of a module whose load starts a process by a double fork can run side by side there. No probe ran on macOS, so that is a judgement.
- **Confirmation.** No command checks it yet.
- **Evidence.** A copy of the answers, of this spec, and of `proto/1843/` at `cc8dd613`.

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [the cases side by side, L49-L55](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L49-L55) | lists what changes when cases run side by side | the list links the new record too |
| [a case that takes a stock, L68](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L68) | waits on this issue and on the one of a thread, a file descriptor or a shared mapping | links the new record for a process, and waits on the other issue alone |
| [a load's process, L52](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L52) | each test loads the module in its own process | also says that these cases run one at a time, and links the new record |

### 3. The facts that the person weighed

| fact | source |
|---|---|
| one zygote forks up to N cases of its module at once | [the cases side by side, L31](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L31) |
| a load that leaves a process alive makes each test load the module, and the first zygote sees that process just after the load | [a load's process, L52](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md?plain=1#L52) |
| with a fixed port or a fixed file at N=4, 36 of 36 runs gave the outcomes of N=1 one at a time, and 0 of 36 side by side | [`scenarios-3.12.15.txt` L2-L11, L18-L38](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/scenarios-3.12.15.txt#L2-L38), [`scenarios-3.14.4.txt` L2-L10, L17-L40](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/scenarios-3.14.4.txt#L2-L40) |
| side by side, a test read 4 where its own server gives 1 | [`fixed-port-side.out` L1-L4](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/fixed-port-side.out#L1-L4) |
| the times of 20 tests, the median of 3 runs | [`cost.txt` L2-L5](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/cost.txt#L2-L5) |
| no line says that a case that takes a stock ran alone | [a case that takes a stock, L48](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L48) |

**Disclosed:**

- **The replays are new since the round.** A replay loads the module and starts its process again. In each run one at a time, the module loaded 17 times: once first, then for 8 cases and 8 replays, and each outcome was right ([L21-L23](https://github.com/kalonji-tools/purba/blob/cc8dd613/proto/1843/raw/scenarios-3.12.15.txt#L21-L23)).
- **[A case that takes a stock, L33](https://github.com/kalonji-tools/purba/blob/1fbce502/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L33) keeps its words.** It names this issue in an option that was not chosen, and waits on nothing.
- **The record adds no term to `CONTEXT.md`.**
