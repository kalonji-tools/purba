## Findings

The candidates hold inside purba, on CPython 3.12.15, 3.13.13 and 3.14.4. Three things stand against them as they are written: they also hide text that CPython writes and that three records promise, a SIGKILL to purba loses what a hung test wrote, and four spaces alone do not stop a forged line.

The branch is [`proto/1878-held-output`](https://github.com/kalonji-tools/purba/tree/d2306385/proto/1878) at `d2306385`. The wheel comes from its commit `746357a4`. `main` is a wheel of `70e222b2`. Nothing on `main` changed.

| form | what purba does |
|---|---|
| `main` | the test writes straight to purba's stdout and stderr |
| `bare` | purba holds the text of a case, and prints it before the line of a case that counts against the run |
| `indented` | the same, under the line, after four spaces |

### 1. The screens

Between the three CPythons, the screens of both forms differ only in the text of CPython's own tracebacks, in what `pdb` itself prints, and in [the bug of `breakpoint()` on 3.13.13](https://github.com/kalonji-tools/purba/issues/1877).

| scenario | `main` | `bare` and `indented` |
|---|---|---|
| ① a pass, a known failure | their text shows | hidden |
| ① failed, raised, a known failure that passed, a project error under a pass | shows | shows ([L22-L55](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.terminal.txt#L22-L55)) |
| ① the order of stdout and stderr, into a pipe | stderr first, then stdout ([L30](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.pipe.txt#L30)) | the order in which the test wrote |
| ② no newline at the end | purba's line sits on the same line | purba's line starts a new one |
| ② text in the form of purba's lines | reads as a real test | `bare`: the same ([L60](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.terminal.txt#L60)). `indented`: set in by four spaces ([L64](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/indented.terminal.txt#L64)) |
| ② the same text after a `\r` | reads as a real test | reads as a real test in both, since `\r` goes back to the first column ([L76](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/indented.terminal.txt#L76)) |
| ② a colour that the test leaves on | colours purba's next lines | the same in both |
| ② bytes that are not UTF-8 | unchanged | unchanged |
| ③ `os.write`, a child process, a thread after the return | shows | shows, in order |
| ④ a fixture, the undo of a stock, an `atexit` function | shows | shows, with its case |
| ⑤ `os._exit`, a signal | whole lines show, and a last part of a line is lost | the same |
| ⑤ 100 MB | all of it, also under a pass | none under a pass, all of it under a failure ([`large-3.12.txt`](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/large-3.12.txt)) |
| ⑥ one interrupt | the text showed as the test wrote it | shows with the line `interrupted` ([L47](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.hangs.txt#L47)) |
| ⑥ two interrupts, where the test takes the first and goes on | the same in a terminal; into a pipe, what the test did not flush is lost ([L30](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.hangs.txt#L30)) | shows, because purba's signal handler writes the held file ([L56](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.hangs.txt#L56)) |
| ⑥ a SIGKILL to purba | the text showed before it | **lost** ([L5](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.hangs.txt#L5)) |
| ⑦ a module that prints as it loads | shows, and once more for each case when each case loads it again | hidden when the load passes, shows when it raises |
| ⑧ `breakpoint()` and `pdb.set_trace()` in a terminal | work | work |
| ⑧ the same, with a replay | the replay waits at a prompt that nobody sees ([L73](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.debugger.txt#L73)) | the replay goes on ([L67](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.debugger.txt#L67)) |
| ⑧ the same, with `purba … > file` | waits unseen, and one Ctrl-C does not end it ([L99](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.debugger.txt#L99)) | the prompt shows in the terminal ([L92](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.debugger.txt#L92)) |
| ⑧ the same, with no terminal | `raised: BdbQuit` on 3.12 | the same |
| ⑧ `input()` | waits for the tester | `raised: EOFError` |

Four choices that the candidates left open, as the prototype makes them:

- **After `breakpoint()`, the case keeps the terminal until it ends.** What it wrote before goes to the terminal first, so the order holds. Under `purba … > file`, that text is in the terminal and not in the file.
- **An interrupt in a load shows what the module wrote.** There is no line of a case to put it under, so it stands alone in both forms.
- **What a later expectation prints as purba reads it alone** is dropped, as a replay's is. `main` prints it twice in a terminal ([L16-L19](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.terminal.txt#L16-L19)).
- **purba's own panic text goes with the text of its case,** because the case's process writes it. So it is on stdout, and on `main` it is on stderr.

**CPython's own text under a pass is gone.** Three records say that it shows: a tuple assert, where ["only the warning on stderr shows the tuple"](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md?plain=1#L39), [a `SyntaxWarning` as the module compiles](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md?plain=1#L68), and [an exception of a `__del__`](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md?plain=1#L38). purba cannot tell this text from the test's own once both are in one file.

### 2. A file or a pipe

| | a file | a named pipe |
|---|---|---|
| a child of the test that runs `echo … > /dev/stdout` | empties it: the text before is lost ([L100](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.terminal.txt#L100)) | keeps each line ([L108](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare+pipe.terminal.txt#L108)) |
| 100 MB | keeps each line, and purba never reads the text of a pass | keeps each line, and purba holds each one in memory |
| a process that the case leaves alive | writes on, and nobody reads it | dies by SIGPIPE at its next write ([L204](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare+pipe.terminal.txt#L204)) |
| two interrupts | purba's signal handler can write the text | lost ([L25](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare+pipe.hangs.txt#L25)) |
| a SIGKILL to purba | leaves nothing in the temp folder | leaves the pipe's name there |
| purba's code | no thread | a thread for each case |

On `main`, what a process that the case leaves alive writes lands in the text of the next case ([L134-L137](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.terminal.txt#L134-L137)). Both keep it out.

In a judgement, the file is the better one. It loses only what a child empties itself.

### 3. A terminal, a pipe and a replay

- **On `main`, seven of the scenarios' tests have another outcome in a terminal than in a pipe. With the candidates, one has:** the test that opens `/dev/tty` itself ([L184](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.terminal.txt#L184)).
- **A replay gives the reading of its case** for `isatty()`, and for the kind and the size of the file behind stdout ([L3-L4](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/bare.terminal.txt#L3-L4)). On `main`, `isatty()` in a terminal gives `readings-differ` ([L3](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/3.12/main.terminal.txt#L3)).

### 4. What still tells a test where purba runs

`/dev/tty` opens in a terminal. The environment reaches the test, so `COLUMNS` still sets the width ([`columns.txt`](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/columns.txt)), and `TERM` is there. No descriptor of the test reaches a terminal before a `breakpoint()`.

### 5. The cost

CPython 3.12.15, the forms in turn, every module imports `inspect`:

| | `main` | `bare` | `bare`, with a pipe | a difference of |
|---|---|---|---|---|
| [960 trivial tests in one module, four rounds](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/cost-3.12-one.txt), median | 1,991 ms | 2,183 ms | 2,263 ms | 0.2 ms to 0.3 ms for each case |
| [60 modules of one test, five rounds](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/cost-3.12-many.txt), median | 849 ms | 1,182 ms | 1,184 ms | 5.6 ms for each module |

The cost for each module is mostly the import of `pdb`, which the prototype makes in each zygote so that `pdb.set_trace()` reaches purba. After `inspect`, that import takes about 5 ms on 3.12.15, and about 25 ms on 3.14.4. One import in purba's own process would pay it once. I did not try that.

The modules import `inspect` because [each case of `main` imports it again otherwise](https://github.com/kalonji-tools/purba/issues/1799), at about 10 ms, and the import of `pdb` hides that.

### purba's own tests

The 755 Rust tests pass. With the switches off, all 557 wheel tests pass. Under `bare`, [535 of 557 pass](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/suite-wheel-bare.txt), and the other 22 fail for these reasons:

- 16 compare the lines of stdout, and now find there the traceback of a thread or the text of a panic, which `main` leaves on stderr;
- 5 look for CPython's own text under a pass;
- 1 looks for what a module prints as it loads.

I did not run the wheel tests under `indented`.

### A defect that `main` has too

When the terminal closes at the debugger's prompt, purba, the zygote and the case's process live on, and one of them takes a whole core. It is the same on `main` and with the candidates, on the three CPythons ([`hangup.txt`](https://github.com/kalonji-tools/purba/blob/d2306385/proto/1878/raw/hangup.txt)). [A run lives on and takes a whole core when its terminal closes at the prompt of `pdb`](https://github.com/kalonji-tools/purba/issues/1880) holds it.

### Not measured

- macOS.
- A time limit, since purba has none yet.
- Several cases at once.
- A temp folder that is full or that refuses a file. The test's `print` would then fail, or its text would go where `main` sends it.
