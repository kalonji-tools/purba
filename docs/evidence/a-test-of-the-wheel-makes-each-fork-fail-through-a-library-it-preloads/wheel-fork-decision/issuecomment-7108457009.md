## Resolution

**Yes. A test of the installed wheel makes each fork of purba fail, through a library that the test preloads into purba.**
It checks all four places where purba meets a refused fork, on Linux and on macOS.

### Decisions

1. **The test is built.** No test of the wheel reaches a refused fork today. A prototype on a wheel of `dda17c8e` reached each place, and each of five mutants turned red the cases that reach its line, and no other case.
2. **It checks four places, and the order at one of them.**
   - ① Main forks the zygote: [`zygote.rs` L590](https://github.com/kalonji-tools/purba/blob/dda17c8e/crates/execution/src/zygote.rs#L590).
   - ② The zygote forks a test's process: [L1129-L1139](https://github.com/kalonji-tools/purba/blob/dda17c8e/crates/execution/src/zygote.rs#L1129-L1139), arm `Way::Test`.
   - ③ The zygote forks a replay, when a thread is alive: the same lines, arm `Way::Replay`. This is the place the question names.
   - ④ A test's process forks a reader, when no thread is alive: [`load.rs` L663-L667](https://github.com/kalonji-tools/purba/blob/dda17c8e/crates/assertion/src/load.rs#L663-L667).
   - ③ and ④ print the same line. A case of ③ shows the refusal only when an expectation that did not hold comes first, as [the order](https://github.com/kalonji-tools/purba/blob/dda17c8e/crates/execution/src/order.rs#L681) puts a refused fork after a raise and before a failure. A second case of ③ puts a raise first. Only that case turns red when the zygote sends the refusal as a project error.
3. **It runs on Linux and on macOS.** [purba runs on Linux and macOS, and a Windows user runs it under WSL, L61](https://github.com/kalonji-tools/purba/blob/dda17c8e/docs/decisions/purba-runs-on-linux-and-macos.md?plain=1#L61) says that CI checks on macOS each test that a zygote forks. On macOS, `DYLD_INSERT_LIBRARIES` loads the library, and `__DATA,__interpose` replaces `fork`. The probe below measured it.
4. **The library is C, and the test compiles it.** Its source lives beside the test. The bats file compiles it with `cc` once, before its first test. [`.config/mise.toml` L1](https://github.com/kalonji-tools/purba/blob/dda17c8e/.config/mise.toml?plain=1#L1) already needs a C compiler on the host. The compile took 57 ms on Linux.
5. **An interrupt during a refused fork gets no test of its own.** Both a refused fork and the end of the module's process reach [`replays`](https://github.com/kalonji-tools/purba/blob/dda17c8e/crates/execution/src/zygote.rs#L867-L893) as `Err(refused)`, and [L880](https://github.com/kalonji-tools/purba/blob/dda17c8e/crates/execution/src/zygote.rs#L880) reads the interrupt before either. The test of #1156 already turns red when that check moves below the refusal. The rider in this issue's body is dropped.

The test must also do these things, with no choice:

- **It ends each run of purba after 30 seconds.** With no `Ended(0)` after a refusal, purba waited forever, and `BATS_TEST_TIMEOUT` did not stop it. macOS has no `timeout`, so the venv's Python starts purba in a session of its own and kills that session.
- **Only purba gets the library.** A program that starts purba and is itself preloaded cannot fork once the file exists. `timeout` failed that way in the first probe.

### Rejected

- **No test, and the fakes of `run_on` only.** The four places stay unchecked in the wheel that a tester installs.
- **A test of ③ only.** ①, ②, and ④ stay unchecked, and so does the order at ③.
- **Linux only.** It breaks L61 of the record of platforms, and the preload works on macOS.
- **A switch in the `fault` wheel, `PURBA_FAULT=fork` in `fork.rs`.** It needs no C, and it passed every case in each job of the probe. But [the record of the switch, L31](https://github.com/kalonji-tools/purba/blob/dda17c8e/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md?plain=1#L31) makes `fault` cause an error that purba never expects, and a refused fork is one that purba expects. The record would widen. The switch adds code to the crate, and the fault wheel differs from the wheel that a tester installs.
- **A test of an interrupt while a fork fails.** It checks L880 a second time.

### The probe

A local branch added the library, the switch, and `tests/fork.bats`: four cases and the second case of ③, by each route, and a control with no file. [Draft pull request #1207](https://github.com/kalonji-tools/purba/pull/1207) ran it at `71dcdb8e`. It was never meant to merge.

| system | Python | 11 cases |
|---|---|---|
| Linux | 3.12, 3.13, 3.14, 3.14t | pass |
| macOS | 3.13, 3.14 | pass, [job 137850506981](https://github.com/kalonji-tools/purba/actions/runs/45219710905/job/137850506981) |
| macOS | 3.12, 3.14t | pass, [job 137861225476](https://github.com/kalonji-tools/purba/actions/runs/45219710905/job/137861225476), a rerun after no runner took the first |

Mutants, on Linux, each on both routes. Each was reverted.

| mutant | red cases |
|---|---|
| ① the refusal drops the error of the system | ① |
| ② the zygote sends a test's refusal as the refusal of a replay | ② |
| ③ the zygote sends a replay's refusal as a project error | the second case of ③ only |
| ②③ no `Ended(0)` after a refusal | ②, ③, and the second case of ③, each after 30 s |
| ④ the reader's refusal is dropped | ④ |

`mise run lint` passed on the branch. The 11 cases took about 1 s on Linux.

### Where it lands

- [#1209](https://github.com/kalonji-tools/purba/issues/1209): the test, the library, and any record that the change needs.

Assisted-by: Claude:claude-opus-5-5
