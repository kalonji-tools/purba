# Prototype: what a test writes and reads

Throwaway. It answers [Do the candidates for what a test writes and reads hold?](https://github.com/kalonji-tools/purba/issues/1878)

The code is `crates/execution/src/held.rs` and the places that call it, each marked `PROTOTYPE`. Four switches pick a form:

| switch | value | what purba does |
|---|---|---|
| `PURBA_PROTO_OUTPUT` | `main`, the default | what `main` does |
| | `bare` | holds what a case writes, and prints it before the line of a case that counts against the run |
| | `indented` | the same, under the line, after four spaces |
| | `headed` | the same as `indented`, under a line `wrote:`, after six spaces. Added after the findings, for the second blind rating |
| `PURBA_PROTO_HOLD` | `file`, the default, or `pipe` | what holds the text |
| `PURBA_PROTO_SHOW` | `1` | prints the text of each case, also of a pass |
| `PURBA_PROTO_CPYTHON` | `1` | also prints the text of a case, or of a load, in which CPython itself wrote a warning or an exception that it ignores. Added after the findings, for round 3 of the grilling |

- **How purba holds the text.** The case's process makes a file, points stdout and stderr at it, and sends its pid. purba opens the file and removes its name at once. With `pipe`, the file is a named pipe, and a thread of purba reads it.
- **What a replay and a reader write** goes to a file of their own, and purba drops it.
- **What a module writes as it loads** goes to a file that purba opens before it forks the zygote. purba prints it when the load fails or an interrupt lands in it.
- **stdin** is `/dev/null`.
- **How the debugger gets the terminal.** An object takes the place of `sys.breakpointhook` and `pdb.set_trace`. When purba's stdin is a terminal, it shows there what the case wrote so far, puts `/dev/tty` on the descriptors 0, 1 and 2, and leaves it there until the case ends. In a replay and in a reader, it returns at once.
- **What a second interrupt does.** purba's signal handler writes the held file to stdout before purba dies. It cannot do so with `pipe`.

## Run it

Build the wheel of `746357a4` and install it beside a wheel of `70e222b2`, which is `main`:

```console
$ proto/1878/install.sh <folder for the venvs> <venv of main>…
$ proto/1878/run.sh <venv of main> <venv of the prototype> <output> [form …]
$ proto/1878/keys.sh <python with pexpect> <venv of main> <venv of the prototype> <output> [form …]
$ python proto/1878/large.py <purba> [form …]
$ python proto/1878/cost.py one|many <purba of main> <purba of the prototype> [rounds]
```

A form is `main`, `bare`, `indented`, `bare+pipe` or `bare+show`. bash starts a background job with SIGINT ignored, and purba inherits that, so the scripts that send a SIGINT set it back first.

## What each file holds

| file | what |
|---|---|
| `cases/` | the scenarios; the number of a file is the number in the issue, 9 is question 4, 10 is question 3, and 11 is a reading that prints |
| `raw/<python>/<form>.terminal.txt`, `.pipe.txt` | each scenario that needs no key, in a terminal of 132 columns and into a pipe, on CPython 3.12.15, 3.13.13 and 3.14.4 |
| `raw/<python>/<form>.debugger.txt` | scenario 8: `terminal`, `to-a-file` (only stdout is a file) and `none` (no terminal at all) |
| `raw/<python>/<form>.hangs.txt` | scenario 6: one interrupt, two, and a SIGKILL to purba |
| `raw/hangup.txt` | the terminal closes at the debugger's prompt |
| `raw/columns.txt` | the width that a test reads with `COLUMNS=132`, into a pipe, in `bare` |
| `raw/large-3.12.txt` | 100 MB from one case |
| `raw/cost-3.12-one.txt`, `raw/cost-3.12-many.txt` | 960 trivial tests in one module, and 60 modules of one test |
| `raw/cost-3.12-inspect-in-each-case.txt` | the same 960 tests in modules that do not import `inspect`; [each case of `main` then imports it again](https://github.com/kalonji-tools/purba/issues/1799), and the prototype's import of `pdb` hides that, so it is no cost of the candidates |
| `cases-cpython/`, `cpython.sh`, `raw/cpython-*.txt` | the texts of CPython that three records promise, under `main`, `bare` and `bare` with `PURBA_PROTO_CPYTHON=1`, on 3.12.15, 3.13.13 and 3.14.4 |
| `raw/suite-*.txt` | the Rust tests, and the wheel tests under `main` and under `bare`, on 3.12.15 |

`main` is the wheel of `70e222b2` in each file but the suites, where it is the prototype with its switches off.
