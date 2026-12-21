# purba runs on Linux and macOS, and a Windows user runs it under WSL

## Context and Problem Statement

Build and publish ran each job on Linux, macOS and Windows, as [Prove the wheel builds, installs and imports everywhere purba claims](https://github.com/kalonji-tools/purba/issues/42) chose.
No record decided which platforms purba supports.
Windows has no `fork` and fewer signals than Linux and macOS.
purba's lockfile holds no `bats` for Windows.
So each process and signal decision got a second answer for Windows.
No end-to-end test ran that answer.

| fact | source |
|---|---|
| the Windows-only Rust in `crates/` was about 52 lines | [windows-support.md L188 at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#answer-1) |
| 7 of 98 records stated a Windows-only behaviour, a Windows exception or a Windows downside | [windows-support.md L189 at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#answer-1) |
| none of the 53 end-to-end cases ran on Windows | [windows-support.md L204 at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#answer-1) |
| one change to the interrupt code took the `cfg` lines that split by platform from 20 to 35 | [windows-support.md L21 at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#answer) |
| a zygote needs `fork`, so Windows needed a spawn for each test, and an outcome could differ by platform | [Each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/291f6ec35836dcba385c04b91c2cfa8760f0a2b8/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L34-L42) |
| no issue asked for Windows, and purba had no release | [windows-support.md L196 at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#answer-1) |
| `cargo clippy --target x86_64-pc-windows-gnu` checked the Windows code in every layout, so a Windows crate that each build picks by target added no check | [windows-support.md L465 at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#answer-2) |
| gunicorn, uvloop and pytest-forked, which each rest on `fork`, never shipped native Windows | [windows-support.md #survey at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#survey) |
| no surveyed project dropped Windows and restored it later | [windows-support.md #drops-and-what-followed at 99fce9cc](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/windows-support.md#drops-and-what-followed) |
| WSL 2 uses "an actual Linux kernel inside a managed VM" with "full system call compatibility" | [Microsoft's WSL documentation](https://learn.microsoft.com/en-us/windows/wsl/compare-versions) |

## Considered Options

- **Keep native Windows as it is.** Each process and signal decision keeps a second answer for Windows that no end-to-end test runs. The zygote needs a second design.
- **Move the Windows code into a crate of its own, which each build picks by target.** The move keeps the Windows answer of each decision. A lint of the Windows target already checks all that the crate checks.

## Decision Outcome

**Reach:** `crates/**` `.github/workflows/ci.yml` `.github/workflows/publish.yml` `.github/workflows/sign.yml` `.config/tasks.toml` `.config/mise.toml` `/README.md` `/CONTRIBUTING.md` `/CONTEXT.md`

**Area:** design, tooling

**purba builds, tests and publishes for Linux and macOS alone, and a Windows user runs purba under WSL2.**
No process or signal decision then needs a second answer for Windows.
WSL2 runs a Linux kernel, so purba runs there as it does on Linux.

- **A build for each target but Linux and macOS stops at once, and its message names WSL2.**
- **No record and no code carries a Windows exception.**
- **An issue that asks for native Windows, filed by somebody who does not maintain purba, opens the question again.** The person who decides judges whether the demand is enough. A new record then decides it, and names who maintains the Windows arm.

**Downside:**

- **A tester who cannot run WSL2 cannot run purba on Windows.**
- **A later Windows port starts from a design that assumes Unix.** Each process and signal decision then needs its Windows answer at once.
- **A contributor on Windows develops purba inside WSL2.**

## Confirmation

The matrices of `ci.yml` and `publish.yml` name no Windows runner. No command checks that.

`Quality-macOS` in `ci.yml` runs `mise run lint` on `macos-latest` when a pull request changes the code of a lint, the files of mise or what clippy compiles.
`Scripts-macOS` in `ci.yml` runs the tests of the scripts on `macos-latest`.
Like `Scripts`, it runs them only when a pull request changes a path that starts them.
`CI` requires each job to do what the job `changed` asked, so a failed one stops `Sign-off`.

When a pull request changes the build, the `rust` job runs the tests of dispatch and execution on `macos-latest`.
The macOS rows of the `wheel` job then run the end-to-end tests on `macos-latest`.
So CI checks on macOS each test that a [zygote](../../CONTEXT.md#zygote) forks, as on Linux.

The bash of `macos-latest` is 3.2.
The scripts need bash 4.4 or later and GNU sed, so `.config/mise.toml` supplies both from conda on every platform.
It supplies OpenSSL 3 from conda too, so the tests of the scripts verify a token with one tool.
Each of the two jobs names the bash it runs.
mise runs that bash through a launcher that exports `CONDA_PREFIX`, so `.config/mise.toml` also sets `PYO3_PYTHON` for the build script of pyo3.

A guard in `purba-execution` stops a build for each target but Linux and macOS, with a message that names WSL2.
`cargo check --target x86_64-pc-windows-gnu` prints that message as its first error.
The command needs Rust's standard library for that target, and a C compiler for that target.
The build scripts of `stacker` and `psm` need that compiler.

`cargo check --target x86_64-unknown-freebsd` prints the same message as its first error.
The command needs Rust's standard library for that target, and a C compiler for `stacker` and `psm`.
On x86-64 Linux, the host's compiler serves.
No CI job runs either command.

## Evidence

- **[windows-cost-study](../evidence/purba-runs-on-linux-and-macos/windows-cost-study/).** A study of what Windows support costs purba, and whether to keep it, split it out or drop it. Three research passes measured the tree, CI and issues, probed a Windows crate split, and surveyed 29 other projects.
