## The findings of the prototype

**An interrupt can reach each case that runs, and a second one can end each process of the run, while all of them stay in purba's process group.** A process group for each case, which [the prototype of cases side by side](https://github.com/kalonji-tools/purba/issues/1812) built, does worse on six rows of the table below, and better on two.

The person agreed to these answers on 2026-12-28, in the agent's session, which no link reaches:

1. The first interrupt stops each case that runs.
2. A test that interrupts itself stops the other cases too.
3. A second interrupt leaves no process of the run alive. The guard is the exception that its record names.
4. Each zygote, case, replay and fork that reads an expectation alone stays in purba's process group, as on `main`.
5. A test that never started is unreached.
6. One rule holds for each number of cases at once.

## How the prototype does it

Each zygote, case, replay and fork that reads an expectation alone writes its pid on a page that the run shares. The first process that an interrupt reaches signals each other pid on the page, once. At a second interrupt, purba sends SIGKILL to each pid on the page. After an interrupt, the zygote starts no case, and a case forks no reader.

It is on [`proto/1807-interrupt-each-case`](https://github.com/kalonji-tools/purba/tree/0d82d108a22aa3b5f07f1b94793ed95e6e98023d/proto/1807), on top of the prototype of the guard. One switch gives either design on one wheel.

## What it measured

The runs took place on Linux on 2026-12-28, with CPython 3.13.13. Four cases ran at once, and each row holds 3 or 5 runs of each design. The raw output is [`plain.txt`](https://github.com/kalonji-tools/purba/blob/0d82d108a22aa3b5f07f1b94793ed95e6e98023d/proto/1807/raw/plain.txt) and [`held-and-random.txt`](https://github.com/kalonji-tools/purba/blob/0d82d108a22aa3b5f07f1b94793ed95e6e98023d/proto/1807/raw/held-and-random.txt).

| | one process group | a process group for each case |
|---|---|---|
| Ctrl-C, and a test reads `/dev/tty` | ends in 0.02 s | still runs after 8 s |
| Ctrl-C, and a fork reads a slow expectation | ends in 0.02 s | still runs after 8 s |
| a test interrupts itself | the other cases are interrupted, and the later test is unreached; 0.6 s | the other cases pass, and the later test starts; 4.1 s |
| a test that never started | unreached | a project error, `the module's process exited 0` |
| Ctrl-Z | 7 of 8 processes stop: all but the guard | 2 of 8 stop, and the cases run on |
| Ctrl-Z, then `fg` | 5 passed | 5 passed |
| a second Ctrl-C or SIGTERM, and each case holds the first back | no process is left | 2 processes of purba are left |
| SIGTERM to purba alone, and a test started `sleep` | the cases are interrupted, and `sleep` lives on | the cases are interrupted, and `sleep` ends |
| SIGKILL to purba, and a test started `sleep` | `sleep` lives on | `sleep` ends |

- **One rule holds at 1, 4 and 16 cases.** A Ctrl-C at 1 case ends the run in 0.01 s.
- **An interrupt at a random time leaves no process alive.** This held for one Ctrl-C, two Ctrl-C and one SIGTERM, in 40 runs of 400 tests each. After one SIGTERM the count added up in 39 runs. The other SIGTERM came before purba had selected the tests, so no count printed.
- **After one Ctrl-C, 39 of the 40 runs named each outcome right.** The other one found a fault that `main` has too: [A Ctrl-C that lands while purba lists the threads of a test gives an internal error, and not `interrupted`](https://github.com/kalonji-tools/purba/issues/1891).

## What it costs

- **A test that ignores the interrupt holds the run until it ends,** as it does with one case. Here that took 3.6 s.
- **A test with its own signal handler can get one Ctrl-C twice:** once from the terminal, and once from the process that signals the others. In 5 runs, none got more than two. `main` does this too, by [the record of an interrupt, L60](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L60).
- **A process that a test started outlives a SIGTERM to purba alone,** as on `main`.

## What is not known

- Whether macOS does the same. The prototype waits for its cases with calls that only Linux has.
- What it costs in time on a real suite.
- What a test does that leaves purba's process group with `os.setpgid` or `os.setsid`.
