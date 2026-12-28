## Answer

Runners do not agree on a passing test. pytest, nextest, `cargo test`, `go test ./...` and bats hide what it wrote. `unittest`, Jest, Vitest, Node, Deno and CPython's own runner show it. So "print only when the case did not pass" is a common rule, but the evidence speaks against two parts of it. Every runner here that hides output has a way to see it, and the candidate has none. Most runners that print held output mark it with a heading, a prefix or an indent, and the candidate adds nothing. `go test` and CPython's own runner add no mark either. "Never give a test a terminal" is the rule of eight runners below. Where the terminal comes and goes, tests pass in one place and fail in another. The strongest evidence against it is Go. Go weighed the same rule in 2019 and [declined it][go-decl], for [two reasons][go-scratch]: a manual test may need the terminal, and its users already relied on it. The rule also cannot stand alone: in three probes `breakpoint()` then waited at a prompt that nobody saw, and one Ctrl-C did not end it. It needs a rule for stdin, for the debugger, and for a replay. On `main`, a replay already breaks both `isatty()` and `breakpoint()`.

A path that starts with `py/` or `fork/` is a file in [the first comment of probes](https://github.com/kalonji-tools/purba/issues/1875#issuecomment-8130900563), and one that starts with `purba/`, `rust/` or `node/` is in [the second](https://github.com/kalonji-tools/purba/issues/1875#issuecomment-8130900903). A file name with no folder is in the folder of the path before it. The probes ran on Linux on 2026-12-27, in a terminal of 132 columns and into a pipe. They used CPython 3.13.13 unless a line says otherwise. I ran pytest 9.2.0, pytest-xdist 3.9.0, `unittest`, `cargo test` 1.99.0, nextest 0.9.152, Node 24.21.0 and purba at `70e222b2`. For the other runners I read the source or the documentation at a release tag.

| Runner | What a passing test wrote | What a failing test wrote | How to see a passing test's text | The test's stdout, when the runner has a terminal | stdin |
|---|---|---|---|---|---|
| pytest `fd`, the default | hidden | at the end of the run, under `Captured stdout call` (`py/out/show-pytest-fd.pty.txt` L8-L27) | `-s`, [`-rP`][pt-rP], [`capsys.disabled()`][pt-dis] | a [temporary file][pt-file]; no terminal, width 80; a child gets the file | null |
| pytest `sys` | text of Python hidden; `os.write` and a child show live (`py/out/show-pytest-sys.pty.txt` L8-L13) | the same, and the heading | the same | an object with `isatty()` false, but width 132; a child gets the terminal | reads raise |
| pytest `tee-sys` | live | live, and again under the heading | already shown | as `sys` | reads raise |
| pytest `no` (`-s`) | live, before the word `PASSED` | live | already shown | the terminal | the terminal |
| pytest-xdist | hidden | as `fd` | `-rP`; [`-s` does not work][xd-lim] | a temporary file; with `-s`, `/dev/null` (`py/out/seen-xdist-s.pty.txt` L11) | null |
| `unittest` | live, before `ok` | live | already shown | the terminal | the terminal |
| `unittest -b` | [dropped][ut-b]; `os.write` and a child show live | under `Stdout:`, twice (`py/out/show-unittest-b.pty.txt` L5-L28) | leave out `-b` | a `StringIO`, but width 132; a child gets the terminal | the terminal |
| `cargo test` | `println!` [held][ru-cap]; `io::stdout()` and a child show live | at the end, under `---- name stdout ----` | [`--no-capture`, `--show-output`][ru-doc] | the terminal (`rust/out/cargo-default.pty.txt` L4-L32) | the terminal |
| nextest | [hidden][nx-std] | after the `FAIL` line, under `stdout ───`, indented by 4 (`rust/out/nextest-default.pipe.txt` L10-L28) | [`--success-output`, `--no-capture`][nx-opt], or a [setting for some tests][nx-over] | a pipe | null |
| `go test ./...` | [hidden for the whole package][go-doc] | all the text of the package, with no heading | `-v` | [a pipe; the terminal when no package is named][go-str] | null |
| Jest | after the line of its file, under [`Console`][je-con] | the same | already shown; `--silent` hides both | [Jest's own, or a pipe in a worker][je-band] | the same |
| Vitest | live, under [`stdout \| file > test`][vi-head] | the same | already shown; [`silent: 'passed-only'`][vi-sil] hides it | [a pipe][vi-fork] | a pipe |
| `node --test` | live, before the lines of the tests | the same | already shown | a socket, `isTTY` undefined (`node/out/node.pty.txt` L2-L48) | a socket |
| Deno | live, between [`output` and `output end`][de-out] | the same | already shown | [a pipe][de-pipe] | [the terminal][de-in] |
| bats | [hidden][ba-doc] | after its line, each row [behind `#`][ba-hash] | [a flag][ba-flag], or `>&3` in the test | [a file][ba-file] | not checked |
| CPython's own, with `-j` | [after its line, with no heading][cp-show] | the same | already shown; [`-W`][cp-W] hides it | [a temporary file][cp-tmp] | not checked |
| Bazel | hidden | [a file name][bz-out]; with `errors`, the text [under `Test output for`][bz-head] | `all`, `streamed` | ["unspecified"][bz-fd] | "Tests must not read from it" |
| CTest | [hidden][ct] | hidden, unless `--output-on-failure` | `-V` | not checked | not checked |

- **While a test runs, a held rule shows nothing.** nextest has an answer: [`t` or `SIGUSR1` prints what each running test wrote so far][nx-live].
- **After one Ctrl-C, held text is mostly lost.** pytest `fd` printed none of it (`py/out/hang-pytest-fd-INT.txt` L8-L14). Neither did nextest or `cargo test` (`rust/out/hang-nextest-INT.txt`, `hang-cargo-INT.txt`). nextest hides it on SIGINT by choice, and [shows it on SIGTERM since 0.9.67][nx-term].
- **A time limit prints it.** nextest did (`rust/out/hang-nextest-limit.pipe.txt` L7-L13), and so did pytest-timeout 2.4.0 (`py/out/hang-timeout-signal.txt` L15-L19).
- **`os._exit` loses it when the test shares the runner's process.** pytest `fd` lost the text and the rest of the run (`py/out/exit-pytest-fd.pipe.txt`). nextest, with a process for each test, kept it (`rust/out/exit-nextest.pipe.txt` L8-L13).
- **Text with no newline at its end joins the runner's line.** `unittest` printed `no newline at the endok` (`py/out/form-unittest.pty.txt` L2). Go [adds the newline][go-nl]. `unittest -b` [does too][ut-nl].
- **A test can print the runner's own lines.** pytest `-s`, `unittest`, Node and purba showed a false line as if it were theirs. Go's JSON mode marks its own lines with [a control character, which it escapes in the text of `t.Log`][go-mark].
- **pytest lets a debugger out because it replaces `pdb.set_trace`.** Its version [stops the capture first][pt-pdb]. A debugger that it does not replace, such as `ipdb`, fails at once with `reading from stdin while output is captured` (`py/out/raw-pytest-fd-Ip.txt` L11). Under xdist, `breakpoint()` fails the test with `BdbQuit` (`py/out/bp-xdist.txt` L45). nextest has [`--debugger`][nx-dbg]: one test, no capture, a real stdin and no time limit.

### The cost

**A terminal that comes and goes.**

- [pytest-xdist#1208][xd-1208]: a test of `--help` passes under pytest and fails under `-n 1`, because the width differs.
- [nextest#1357][nx-1357]: a test of a terminal library passes under `cargo test` and fails under nextest. The maintainer will not change the default, and wants a pseudo-terminal as a setting for some tests. It is open since 2024.
- [jest#4897][je-4897]: Jest's own tests failed in a worker, and passed in one process.
- [go#18153][go-18153]: colour went away in Go 1.8 beta, so Go gave the terminal back. [go#34877][go-34877] then showed one test that passes with `go test` and fails with `go test .`. Go declined to change it: people rely on it, although ["if we were designing from scratch it would be great to debate"][go-scratch].
- In pytest, the assumption is now the other way. A maintainer wrote that a change of [`isatty=False` would be "a big breaking change"][pt-break].

**No terminal, all the time.** Testers lose the width and the colour. [pytest#13713][pt-13713] asked for the real width, and a maintainer doubted that a fix is possible. [pytest#2640][pt-2640] asks for the same for pytest's own lines, and is open since 2017. [pytest#9483][pt-9483] asks why colour disappears.

**Hidden text of a passing test.** [pytest#125][pt-125] asked for a way to see it in 2012. [rust#78945][ru-78945], still open, comes from a tester whose test hung, and who needed time to find the flag.

**Shown text of a passing test.** [jest#14650][je-14650] asked for output only on failure, and closed with no change. Vitest added [`passed-only` in 3.1.0][vi-310], and uses it by default [when an AI agent runs it][vi-min].

**Held text that a hang swallows.** A Jest maintainer said that with an endless loop, held messages ["none will show up at all"][je-2080]. [vitest#1405][vi-1405] reports it.

**Two streams.** pytest cannot put stdout and stderr back in order ([pytest#5449][pt-5449], open). nextest [names the same trade][nx-split]: one stream keeps the order, two streams keep the source.

**Defaults that changed.** Go 1.14 began to [stream `t.Log` under `-v`][go-114]. nextest 0.9.95 began to [indent held output, "for easier-to-scan logs"][nx-indent]. Jest 27.2.5 [stopped holding text in verbose mode][je-verb].

**Counts, on 2026-12-27.** `gh issue list --state all --label "plugin: capture"` gives 94 issues in pytest, 24 of them open. The label `plugin: debugging` gives 39, 3 of them open. Both miss each issue that nobody labelled. Of the 94, 23 name `capsys` or `capfd` in the title, so they are about the fixtures. For xdist (713 issues), nextest (337), Jest (8,273) and Vitest (4,674), I listed all issues and read only the titles that matched words such as `stdout` and `tty`. So I give no count for them.

### The fit with purba

**A process for each case makes these easy.**

- purba can point descriptors 1 and 2 at a file in the child, and never put them back. That catches `os.write` and each child process, which `unittest -b` and `cargo test` miss.
- The parent still has the file after `os._exit` or a crash.

**A replay already has no terminal, and `main` breaks on it.** A replay [writes to `/dev/null`][pu-sil]. A test that opened a file and read `isatty()` got a project error, `readings-differ`, in a terminal (`purba/out/seen.pty.txt` L2, L7-L12). In a pipe, both processes read `False` (`purba/out/seen.pipe.txt`). The no-terminal candidate removes this fault for stdout.

**The debugger needs its own way out.**

- With stdout in a file and stdin still a terminal, `purba test_bp.py` showed no prompt and outlived one Ctrl-C (`purba/out/bp-3.12-stdout-in-file.txt`). `unittest -b` did the same (`py/out/bp-unittest-b.txt`), and so did a small fork of the candidate (`fork/out/plain-3.13.txt`).
- Two ways out worked in that fork, on 3.13 and 3.14. One puts the saved descriptors back (`fork/out/saved-3.14.txt`). The other opens `/dev/tty` (`fork/out/tty-3.14.txt`), and raises an `OSError` where no terminal exists (`fork/out/tty-no-terminal.txt`).
- **`main` has this hang today.** When a test calls `breakpoint()` and also gets a replay, the replay stops at the same call, at a prompt in `/dev/null`. A blind `c` ends it (`purba/out/bp-replay-blind-3.12.txt` L2-L7, and 3.14). No title in purba's tracker names it.
- A judgement: with N cases at once, two debuggers would share one terminal. A time limit must also leave out a case that waits in a debugger, as nextest and [pytest-timeout][to-dbg] do.

**The no-terminal candidate names stdout, but the place still leaks in.** `input()` with stdout in a file waited unseen too (`purba/out/input-stdout-in-file.txt`). pytest `fd`, xdist, nextest and Node replace stdin too. `COLUMNS=132 purba test_width.py | cat` passes, and fails without `COLUMNS` (`purba/out/width-columns.txt`), because Python [reads that variable first][cp-width].

**A held file loses text in two ways.**

- Python holds text for a file until a flush. After `os._exit`, the last line was there in a terminal and gone in a pipe (`purba/out/exit.pty.txt` L4, `exit.pipe.txt`). A SIGKILL loses it too (`purba/out/hang-KILL-pipe.txt`). Line buffering kept it (`fork/out/held.txt` L1-L2). pytest [writes through][pt-file] for its own process.
- A child that writes to `/dev/stdout` with `>` empties the file. pytest `fd` lost a line this way (`py/out/reopen-pytest-fd.pipe.txt` L13). A pipe kept each line. `O_APPEND` stops only the overwrite (`fork/out/held.txt` L3-L5).
- A judgement: a pipe has its own cost. purba must read it while the case runs, and a process that the case leaves can hold it open. That is [nextest's leaky test][nx-leak].

**A test that hangs.** On `main`, its flushed text shows while it runs, and one SIGINT also brings the rest (`purba/out/hang-INT-once.txt`). With the hide-when-passed candidate, nothing shows until the case ends. One Ctrl-C then prints it, if `interrupted` counts as "did not pass". A judgement: a second Ctrl-C, or the death of purba, loses it, as in the record that [a second interrupt prints nothing more][pu-second].

**The form.** `main` printed `no newline at the endtest_show.py::test_c_no_newline passed`, and showed a false `✓ test_show.py::test_e_real` (`purba/out/show.pty.txt` L15-L17). The candidate removes both for a case that passes, and keeps both for a case that fails. At the least, it needs a newline after held text.

**A module's own text.** What a module prints while it loads belongs to no case. `main` prints it first (`purba/out/load.pipe.txt` L2). pytest hides it, even with `-rP` (`py/out/load-pytest.pipe.txt`). The candidate does not say.

### Not established

- I did not run Go, Jest, Vitest, Deno, bats, Bazel or CTest. What they leave after an interrupt, and the cells marked "not checked", stay open.
- No probe ran on macOS or Windows.
- How many real tests read `isatty()` or the width. The issues show that they exist, not how common they are.
- Whether testers of purba would miss the text of a passing test. That is a question for the blind rating.
- On CPython 3.13.13, `breakpoint()` under purba stopped in a frame of `importlib`, not in the test (`purba/out/bp-3.13.txt` L3-L6). `unittest` on the same Python stopped in the test. I did not look for the cause.

[go-decl]: https://github.com/golang/go/issues/34877#issuecomment-556207946
[go-34877]: https://github.com/golang/go/issues/34877
[go-scratch]: https://github.com/golang/go/issues/34877#issuecomment-550455232
[go-18153]: https://github.com/golang/go/issues/18153
[go-doc]: https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L107-L115
[go-str]: https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L1467-L1509
[go-nl]: https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L1736-L1740
[go-mark]: https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L565-L680
[go-114]: https://go.dev/doc/go1.14
[pt-rP]: https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/output.rst?plain=1#L516-L517
[pt-dis]: https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/capture-stdout-stderr.rst?plain=1#L157-L164
[pt-file]: https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/capture.py#L488-L498
[pt-pdb]: https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/debugging.py#L240-L263
[pt-break]: https://github.com/pytest-dev/pytest/issues/9483#issuecomment-1007039218
[pt-9483]: https://github.com/pytest-dev/pytest/issues/9483
[pt-13713]: https://github.com/pytest-dev/pytest/issues/13713#issuecomment-3479371792
[pt-2640]: https://github.com/pytest-dev/pytest/issues/2640
[pt-125]: https://github.com/pytest-dev/pytest/issues/125
[pt-5449]: https://github.com/pytest-dev/pytest/issues/5449
[to-dbg]: https://github.com/pytest-dev/pytest-timeout/blob/2.4.0/pytest_timeout.py#L262
[xd-lim]: https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/known-limitations.rst?plain=1#L57-L71
[xd-1208]: https://github.com/pytest-dev/pytest-xdist/issues/1208
[ut-b]: https://github.com/python/cpython/blob/v3.13.13/Doc/library/unittest.rst?plain=1#L209-L213
[ut-nl]: https://github.com/python/cpython/blob/v3.13.13/Lib/unittest/result.py#L89-L92
[cp-W]: https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/cmdline.py#L257-L258
[cp-show]: https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/run_workers.py#L580-L591
[cp-tmp]: https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/run_workers.py#L230-L239
[cp-width]: https://github.com/python/cpython/blob/v3.13.13/Lib/shutil.py#L1439-L1478
[ru-cap]: https://github.com/rust-lang/rust/blob/1.99.0/library/test/src/lib.rs#L748-L762
[ru-doc]: https://github.com/rust-lang/rust/blob/1.99.0/src/doc/rustc/src/tests/index.md?plain=1#L240-L258
[ru-78945]: https://github.com/rust-lang/rust/issues/78945
[nx-std]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/reporting.md?plain=1#L49-L54
[nx-opt]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/reporting.md?plain=1#L56-L123
[nx-live]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/reporting.md?plain=1#L77-L110
[nx-over]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/configuration/per-test-overrides.md?plain=1#L50-L51
[nx-term]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/changelog.md?plain=1#L1572
[nx-indent]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/changelog.md?plain=1#L1066
[nx-dbg]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/integrations/debuggers-tracers.md?plain=1#L34-L70
[nx-split]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/nextest-runner/src/test_output.rs#L13-L30
[nx-leak]: https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/features/leaky-tests.md?plain=1#L9-L20
[nx-1357]: https://github.com/nextest-rs/nextest/issues/1357#issuecomment-1979587816
[je-con]: https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-reporters/src/DefaultReporter.ts#L238-L243
[je-band]: https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-core/src/testSchedulerHelper.ts#L40-L55
[je-verb]: https://github.com/jestjs/jest/blob/v30.5.2/CHANGELOG_PRE_v30.md?plain=1#L830
[je-4897]: https://github.com/jestjs/jest/issues/4897#issuecomment-344918711
[je-14650]: https://github.com/jestjs/jest/issues/14650
[je-2080]: https://github.com/jestjs/jest/issues/2080#issuecomment-260250062
[vi-head]: https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/reporters/base.ts#L570-L589
[vi-sil]: https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/config/silent.md?plain=1#L8-L14
[vi-fork]: https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/pools/workers/forksWorker.ts#L64-L69
[vi-310]: https://github.com/vitest-dev/vitest/releases/tag/v3.1.0
[vi-min]: https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/reporters.md?plain=1#L792-L799
[vi-1405]: https://github.com/vitest-dev/vitest/issues/1405
[de-out]: https://github.com/denoland/deno/blob/v2.9.10/cli/tools/test/reporters/pretty.rs#L183-L268
[de-pipe]: https://github.com/denoland/deno/blob/v2.9.10/cli/tools/test/channel.rs#L249-L253
[de-in]: https://github.com/denoland/deno/blob/v2.9.10/cli/tools/test/mod.rs#L785-L787
[ba-doc]: https://github.com/bats-core/bats-core/blob/v1.14.0/docs/source/writing-tests.md?plain=1#L670-L681
[ba-hash]: https://github.com/bats-core/bats-core/blob/v1.14.0/lib/bats-core/common.bash#L3-L10
[ba-flag]: https://github.com/bats-core/bats-core/blob/v1.14.0/libexec/bats-core/bats#L82-L83
[ba-file]: https://github.com/bats-core/bats-core/blob/v1.14.0/libexec/bats-core/bats-exec-test#L357-L361
[bz-out]: https://github.com/bazelbuild/bazel/blob/9.4.0/site/en/docs/user-manual.md?plain=1#L1571-L1587
[bz-head]: https://github.com/bazelbuild/bazel/blob/9.4.0/src/main/java/com/google/devtools/build/lib/exec/TestLogHelper.java#L58
[bz-fd]: https://github.com/bazelbuild/bazel/blob/9.4.0/site/en/reference/test-encyclopedia.md?plain=1#L482-L486
[ct]: https://github.com/Kitware/CMake/blob/v4.5.2/Help/manual/ctest.1.rst?plain=1#L139-L164
[pu-sil]: https://github.com/kalonji-tools/purba/blob/70e222b2/crates/execution/src/forked.rs#L239-L243
[pu-second]: https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L55
