## Answer

**Most of the reach goes through one file, `forked.rs`.** It holds the code of each forked process, and it calls each other job of execution but the run of the modules. It alone knows the order in which a case calls the watch. So a change to nearly any job also changes it: 8 of the 10 `fix` commits since the file exists, and 18 of the 19 prototypes of this map that this review measured. The decision of an outcome, in `order.rs`, is the opposite: none of those 10 changed it.

Nothing ran for this review. It reads the source of `main` at `c565c0bb`, the commits, and the diffs of the prototypes. It decides nothing.

### The jobs and their seams

Each number is a leak, and the list below holds its evidence.

```text
             purba's process           :            each forked process
                                       :       zygote, test, replay, reader
 command                               :
    | hand()                           :
    v                                  :
 +---------+  run()  +-----------+  (4) (5) (7)  +-----------+   (1)   +---------------+
 |   run   |-------->|   fork    |<-- frames --->|   fork    |-------->|     watch     |
 | hand.rs |<--------| zygote.rs |     :         | forked.rs |         |    6 files    |
 +---------+   (6)   +-----------+     :         +-----------+         +---------------+
                      |         |      :          |         |
              order() | (2) (3) |      :          | (2) (3) | (5) (8)
                      v         v      :          v         v
            +-----------+ +-----------+:  +-----------+ +---------------+
            |  outcome  | | interrupt |:  | interrupt | |   assertion   |
            | order.rs  | |           |:  |  a copy   | | fixtures, kit |
            +-----------+ +-----------+:  +-----------+ +---------------+

 (1) the order of the watch's calls      (5) two ways to read an expectation alone
 (2) which process runs now              (6) the fork's own work, done by its caller
 (3) whether an interrupt came           (7) a line beside the outcome
 (4) one new fact, three jobs            (8) the end of a replay
```

| job | files | lines, and of code | its interface | what it calls |
|---|---|---:|---|---|
| run the modules | `hand.rs` | 235, 156 | [`hand`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L136-L141), which hands on [7 kinds of result](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L62-L95) | fork |
| fork the processes | `fork.rs`, `zygote.rs`, `forked.rs` | 3,296, 1,644 | [`Purba::zygote`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L174) and [`Zygote::run`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L371) | each other job but the run, and assertion, fixtures and kit |
| carry the frames | `frame.rs` | 1,069, 546 | [`Message`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/frame.rs?plain=1#L61-L131), with one write and one read | the types of the facts, of assertion and of fixtures |
| decide the outcome | `order.rs`, `facts.rs`, `step.rs` | 2,218, 497 | [`order`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/order.rs?plain=1#L314), [`marked`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/order.rs?plain=1#L375), [`Case::later`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/order.rs?plain=1#L71), [`decide`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/step.rs?plain=1#L24) | the words of an end in [`fork.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/fork.rs?plain=1#L137-L151), and kit |
| watch a case | `paths.rs`, `descriptors.rs`, `mappings.rs`, `thread.rs`, `warning.rs`, `whence.rs` | 1,706, 1,146 | none of its own: 19 functions of six files | kit, and types of assertion and of the outcome |
| keep the interrupt | `interrupt.rs` | 777, 465 | 17 functions | [`own`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L636) and [`pid`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L367) of `fork.rs` |

`lib.rs` holds the other 169 lines. "Of code" leaves out comments, blank lines and test modules. Execution holds 9,470 of the 28,072 lines of the crates' source, still 34%.

### The leaks

1. **Only the fork job knows the order of the watch's calls.**
   - [A load](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L793-L824) calls three files of the watch in turn. So does [a case](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L1006-L1033), around the build, the call and the undo. No type refuses a wrong order.
   - The words for a replaced hook sit in [assertion](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/assertion/src/readers.rs?plain=1#L87-L116), while the watch finds it.
   - Cost: [`b1f01221`](https://github.com/kalonji-tools/purba/commit/b1f01221) changed the watch, the fork job, assertion and kit in one fix.
2. **The interrupt keeps which process runs now.**
   - It holds [one pid for the zygote, one for the test's process and one for the reader](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L102-L110). The fork job sets them from [`zygote.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L310-L320) and [`forked.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L575-L578).
   - It also holds [a fact of a case, `MET`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L486-L496): whether the interrupt came before the replays. That fact goes from [`zygote.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L555-L558) through [a frame](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/frame.rs?plain=1#L75-L80) to [`forked.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L113-L115), and back into the interrupt.
   - Cost: [`9a05a148`](https://github.com/kalonji-tools/purba/commit/9a05a148) changed three jobs to add the pid of the reader. [`a21cc9ce`](https://github.com/kalonji-tools/purba/commit/a21cc9ce) changed four jobs, and added `MET`.
   - With several cases at once, one pid is not enough: [an interrupt to purba alone then stopped one case of four](https://github.com/kalonji-tools/purba/issues/1802#issuecomment-8066871512).
3. **Each caller asks for itself whether an interrupt came.**
   - There are eight ways to ask: [`first`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L402), [`kept`, `arrived` and `opened_late` of a window](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L430-L444), [`met`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L494), and [`kept`, `came` and `kept_now`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L659-L681). Each answers a slightly different question.
   - 43 lines of `zygote.rs` and `forked.rs` name the interrupt or one of its windows.
   - Cost: [`45b496a1`](https://github.com/kalonji-tools/purba/commit/45b496a1) added one ask that was missing. [An interrupt just before purba runs a module or a replay lets that code run to its end](https://github.com/kalonji-tools/purba/issues/1917) is open, and names two more moments that no ask covers.
4. **One new fact of a case changes three jobs.**
   - The fork job [gathers it](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L1069-L1084), the frame writes and reads it, and [the outcome holds its type](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/facts.rs?plain=1#L66-L82) and reads it.
   - Cost: three changes since 2026-12-17 did all three: [`d64e92bd`](https://github.com/kalonji-tools/purba/commit/d64e92bd), [`d11b700f`](https://github.com/kalonji-tools/purba/commit/d11b700f) and [`f8bf0c3b`](https://github.com/kalonji-tools/purba/commit/f8bf0c3b).
5. **purba reads an expectation alone in two ways, on two sides of the pipe.**
   - The test's process [forks each reader](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L549-L589), whose verdict is [an exit code](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L510-L528). purba's process [asks for each replay](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L547-L600), whose verdict is a frame.
   - The words for a process that another wait took stand in three places: [assertion](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/assertion/src/hooks.rs?plain=1#L429-L433), [`order.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/order.rs?plain=1#L58-L61) and [`zygote.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L691-L694).
   - Cost: [`e9c2dafd`](https://github.com/kalonji-tools/purba/commit/e9c2dafd), [`42b56789`](https://github.com/kalonji-tools/purba/commit/42b56789) and [`0cc2ba39`](https://github.com/kalonji-tools/purba/commit/0cc2ba39) each changed assertion too. [`e40c15ed`](https://github.com/kalonji-tools/purba/commit/e40c15ed) and [`d48ec5a7`](https://github.com/kalonji-tools/purba/commit/d48ec5a7) then moved the question and the fork of a reader into execution, so that part of the leak is closed.
6. **The caller of a fork does part of the fork's work.**
   - Each of the three callers handles `SIGCHLD` around the fork itself: [`zygote.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L227-L229), [the zygote](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L120-L151) and [the reader](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L556-L579).
   - Each wait must let a debugger answer, so [`waiting`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/fork.rs?plain=1#L77-L85) stands at five places, one of them in [`hand.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L203).
   - Cost: [`e9c2dafd`](https://github.com/kalonji-tools/purba/commit/e9c2dafd) added the first. [`a21cc9ce`](https://github.com/kalonji-tools/purba/commit/a21cc9ce) added the second, and changed `hand.rs` only for that.
7. **A line beside an outcome travels as the error of a thread.**
   - An error of an undo becomes [`Thread::Test`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L518-L521), and `hand` hands it on as [`TestThread`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L84-L86). After that, nothing in execution tells the two apart.
   - No `fix` commit shows a cost yet. Records decide at least five more such lines, and nothing builds them: `process-left-alive`, `file-left-in-tree`, `task-left-pending`, `task-raised` and `not-repeatable`.
8. **Assertion ends the process of a replay.**
   - [`Ends::end` never returns](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/assertion/src/readers.rs?plain=1#L38-L42), so [the replay undoes its stocks there](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L643-L661), from [a static that keeps them](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L596-L620). A case undoes its stocks [in another place](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L1138-L1157).
   - Cost: [`305b1aaf`](https://github.com/kalonji-tools/purba/commit/305b1aaf) gave a replay the error of a build that stopped, which a case already gave. The seam also blocks [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791).

Two more facts for the talk:

- **Most tests of execution step past `hand`.** 60 tests in `crates/execution/tests` step the zygote by `Purba::zygote` and `Zygote::run`, and 23 call `hand`. [A lint refuses those two steps](https://github.com/kalonji-tools/purba/blob/c565c0bb/.cargo/clippy.toml?plain=1#L63-L78) everywhere else. So a move of that seam moves those tests, 51 of them in `run.rs`.
- **A new check that a suppression reaches adds its name to [a list in `lib.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/lib.rs?plain=1#L126-L140)**, beside the table of selection. Four commits since 2026-12-17 added a name.

### What each new job would change

The middle column gives the code lines that a prototype added, against the branch it grew from. A new file is in bold.

| the job | what its prototype added | the places on `main` |
|---|---|---|
| [cases side by side](https://github.com/kalonji-tools/purba/issues/1812) | [`forked.rs` 211, `hand.rs` 149, `zygote.rs` 144, fixtures 31](https://github.com/kalonji-tools/purba/compare/c1792f58...e169c440) | One case at a time is written in five places: [the loop of `hand.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L201-L203), [the one pipe of frames](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L29-L32), [the zygote's wait](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L138-L139), [the one pid of a test's process](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L105-L106), and [the messages, which name no case](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/frame.rs?plain=1#L61-L131) |
| [an interrupt that reaches each case](https://github.com/kalonji-tools/purba/issues/1807) | [**`death.rs`** 290, `forked.rs` 55, `zygote.rs` 11, `interrupt.rs` 8](https://github.com/kalonji-tools/purba/compare/e169c440...0d82d108) | leak 2 |
| [an async test](https://github.com/kalonji-tools/purba/issues/1781) | [fixtures 42, `forked.rs` 26](https://github.com/kalonji-tools/purba/compare/ec981eba...991b5224), then with stocks [fixtures 45, `forked.rs` 39, `paths.rs` 15](https://github.com/kalonji-tools/purba/compare/e169c440...033f656c) | [the call and the undo of a case](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L1021-L1032); [selection refuses it today](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/selection/src/def.rs?plain=1#L53-L54) |
| [a task that a test left](https://github.com/kalonji-tools/purba/issues/693) | [`forked.rs` 9, fixtures 7](https://github.com/kalonji-tools/purba/compare/a9ebee08...aa8a7f92) | the same, and leak 7 |
| [the time limit](https://github.com/kalonji-tools/purba/issues/1822) | [**`limit.rs`** 268, `forked.rs` 48, `zygote.rs` 35, reporting 32, fixtures 30, errors 8](https://github.com/kalonji-tools/purba/compare/77c805e0...b623e9de) | The prototype sets `timed out` in `zygote.rs`, after [the order decided](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L466-L476). In the build, it is a step of the order (a judgement) |
| [the seed](https://github.com/kalonji-tools/purba/issues/1835) | for `random` alone, [`fork.rs` 51, `forked.rs` 3](https://github.com/kalonji-tools/purba/compare/ed8820ae...cd4bb6d2) | [the start of each child](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L261-L270); command and reporting for the flag and the line |
| [a process that a load leaves alive](https://github.com/kalonji-tools/purba/issues/1784) | [**`proto_load.rs`** 127, `forked.rs` 41](https://github.com/kalonji-tools/purba/compare/f6947c74...ca00b5c0) | [the check after the load](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L74-L93), and leak 7 |
| [the end of a run when purba dies](https://github.com/kalonji-tools/purba/issues/1821) | [**`death.rs`** 278, `forked.rs` 7, `zygote.rs` 2](https://github.com/kalonji-tools/purba/compare/70e222b2...9a95e4ba) | [before the first zygote](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L174-L178) |
| [what a test writes](https://github.com/kalonji-tools/purba/issues/1810) | [**`held.rs`** 393, `zygote.rs` 89, reporting 40, `hand.rs` 25, `forked.rs` 14](https://github.com/kalonji-tools/purba/compare/70e222b2...42578a29) | [the start of each child](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L261-L270), and [a second interrupt](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/interrupt.rs?plain=1#L351-L363) |
| [the import roots](https://github.com/kalonji-tools/purba/issues/637) | [assertion 66](https://github.com/kalonji-tools/purba/compare/e7075189...cc2adeea), and nothing in execution | [the load, which assertion holds](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/assertion/src/load.rs?plain=1#L277-L291) |
| [a holder of libraries, in place of a plan of a run](https://github.com/kalonji-tools/purba/issues/691) | [**`holder.rs`** 631, `zygote.rs` 56, `forked.rs` 40, `hand.rs` 9](https://github.com/kalonji-tools/purba/compare/c922894c...b71073e7) | [purba forks each zygote](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L223-L248) and [waits for its pid](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L654-L664). A holder is then the parent, so the prototype reads the wait status from a pipe |
| [a stock that the cases of a run share](https://github.com/kalonji-tools/purba/issues/1841) | [**`shared.rs`** 923, **`fixtures/shared.rs`** 350, `hand.rs` 101, fixtures 45, `forked.rs` 45, `frame.rs` 36](https://github.com/kalonji-tools/purba/compare/b71073e7...ccef3219) | between two cases, and across the modules, in [`hand.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L142-L172) |
| [the warning filters](https://github.com/kalonji-tools/purba/issues/1831) | [**`filters.rs`** 165, `forked.rs` 32, `thread.rs` 27, kit 18, assertion 9](https://github.com/kalonji-tools/purba/compare/cad75910...a82e68fe) | leak 1 |
| [`not-repeatable`](https://github.com/kalonji-tools/purba/issues/1836) | [**`proto.rs`** 132, assertion 47, `frame.rs` 7, `forked.rs` 6, `zygote.rs` 4, `order.rs` 1](https://github.com/kalonji-tools/purba/compare/ed50e64b...e3f9f1b9) | Only the order [compares two readings](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/order.rs?plain=1#L479-L488), and it runs [once, after the last replay](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/zygote.rs?plain=1#L462-L470). The new runs start from that comparison |
| [a descriptor of `ctypes`](https://github.com/kalonji-tools/purba/issues/1909) or [of `/dev/urandom`](https://github.com/kalonji-tools/purba/issues/1832) | none in Rust | before the first zygote, and before [its first list](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L75) |

| the build that waits | the places on `main` |
|---|---|
| [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786) | [the end of each child of the zygote](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L326-L342), and leak 7 |
| [The project error of a load that raised names the line at the module's top that ran, and the frame that raised](https://github.com/kalonji-tools/purba/issues/1787) | [the load](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L800-L801) makes its error by [`error`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/lib.rs?plain=1#L84-L87), which drops the frame |
| [Each case gets a temporary directory of its own, and each fork that reads an expectation alone puts it back](https://github.com/kalonji-tools/purba/issues/1788) | [the start](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L261-L270) and [the end](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L326-L342) of each child, and [between two readers](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L580-L581) |
| [purba walks the tree once between two cases](https://github.com/kalonji-tools/purba/issues/1789) | [the loop of `hand.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/hand.rs?plain=1#L201-L218), and before it for a load. The prototype for cases side by side added [119 lines there](https://github.com/kalonji-tools/purba/compare/e169c440...017c19cb) |
| [purba takes the fingerprint of each stock before and after each reading](https://github.com/kalonji-tools/purba/issues/1790) | [`Readers`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/assertion/src/readers.rs?plain=1#L59-L85) has no call around a reading. Fixtures takes a fingerprint only [as a stock opens](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/fixtures/src/lib.rs?plain=1#L1258-L1261) and [after `restore`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/fixtures/src/lib.rs?plain=1#L1313-L1314) |
| [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) | leak 8 |
| [The zygote holds the standard modules that purba's code imports in a case, so that no test's process imports them after its fork](https://github.com/kalonji-tools/purba/issues/1799) | [the zygote, before its load](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/forked.rs?plain=1#L73-L76). Fixtures imports `inspect`, `ast` and `dis`, [`paths.rs`](https://github.com/kalonji-tools/purba/blob/c565c0bb/crates/execution/src/paths.rs?plain=1#L371) `dis`, and kit `re` |

### What these counts do not show

- **They start on 2026-12-17**, when [`d4921d8d`](https://github.com/kalonji-tools/purba/commit/d4921d8d) gave each process files of its own. Before it, `lib.rs` held several jobs, so a file named no job. Since 2026-11-01, 33 of the 68 `fix` commits on the crates touched the source of execution.
- **A prototype takes the cheapest place, not the right one.** Some passed a value by a static, a file or an environment variable, where a build would send a frame. So their low counts for `frame.rs` (2 of 19) and `order.rs` (1 of 19) say little.
- **Prototypes that only changed words for a rating are left out.**

<details><summary>Which job each fix since 2026-12-17 changed</summary>

Code lines only. The other parts are in brackets.

| commit | the jobs |
|---|---|
| [`b1f01221`](https://github.com/kalonji-tools/purba/commit/b1f01221) | fork, watch (assertion, kit) |
| [`f7f5ba2f`](https://github.com/kalonji-tools/purba/commit/f7f5ba2f) | fork |
| [`a21cc9ce`](https://github.com/kalonji-tools/purba/commit/a21cc9ce) | run, fork, frames, interrupt |
| [`9a05a148`](https://github.com/kalonji-tools/purba/commit/9a05a148) | fork, frames, interrupt |
| [`368ec712`](https://github.com/kalonji-tools/purba/commit/368ec712) | interrupt (purba) |
| [`af423d38`](https://github.com/kalonji-tools/purba/commit/af423d38) | fork (assertion, fixtures, kit) |
| [`45b496a1`](https://github.com/kalonji-tools/purba/commit/45b496a1) | fork, in `zygote.rs` alone |
| [`8418f968`](https://github.com/kalonji-tools/purba/commit/8418f968) | fork, frames |
| [`0cc2ba39`](https://github.com/kalonji-tools/purba/commit/0cc2ba39) | fork, watch (assertion) |
| [`42b56789`](https://github.com/kalonji-tools/purba/commit/42b56789) | fork, watch (assertion) |

So 9 of 10 changed the fork job, 8 of them `forked.rs`, and 6 changed more than one job.

</details>

<details><summary>How the counts were made</summary>

The list of commits, in a clone of purba:

```bash
git log --no-merges --format='%h %cs %s' d4921d8d..c565c0bb -- crates/execution/src
```

`changed.sh <from> <to>` prints the code lines that differ in each source file. For a commit, `<from>` is its parent. For a prototype, `<from>` and `<to>` are the two ends of its link above.

```bash
#!/usr/bin/env bash
# The code lines that differ between two commits, for each source file of the crates.
# It leaves out comments, blank lines and the test module at the end of a file.
set -euo pipefail
from=$1 to=$2
tests_at() { # the line where the test module of a file starts
  { git show "$1:$2" 2>/dev/null || true; } |
    awk '/^#\[cfg\(test\)\]/ {at = NR} /^(pub )?mod tests/ && at {print at; found = 1; exit}
         END {if (!found) print 999999}'
}
git diff --no-renames --name-only "$from" "$to" -- 'crates/*/src/*.rs' | while read -r file; do
  git diff --no-renames -U0 "$from" "$to" -- "$file" |
    awk -v file="$file" -v old="$(tests_at "$from" "$file")" -v new="$(tests_at "$to" "$file")" '
      /^@@/ {split($2, a, ","); split($3, b, ","); o = -a[1]; n = b[1] + 0; body = 1; next}
      !body {next}
      /^-/ {if (o < old && $0 !~ /^-[ \t]*(\/\/|$)/) gone++; o++}
      /^\+/ {if (n < new && $0 !~ /^\+[ \t]*(\/\/|$)/) added++; n++}
      END {if (added + gone) printf "%s +%d -%d\n", file, added, gone}'
done
```

The count of a file's tests is `grep -c '#\[test\]'` on each file of `crates/execution/tests`. A file counts for `hand` when it calls `hand(`, and for the zygote when it names `Purba`, `attach(` or `.zygote(`.

</details>

Assisted-by: Claude:claude-opus-5-6
