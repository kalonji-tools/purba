## Probe 6: the gates and the closed terminal, on the code after the post pass

The head is `8f0849d5`. On Linux. [Probe 3](https://github.com/kalonji-tools/purba/pull/1893#issuecomment-8139963689) holds the same runs for the first code.

### The gates

| what ran | result |
|---|---|
| the wheel suite, all files of `tests`, on CPython 3.12.15 | 593 ok, 0 not ok, of 593 tests |
| `tests/interrupt.bats`, on CPython 3.13.13 and 3.14.4 | 72 ok, 0 not ok, on each |
| `mise run test:rust` | exit 0 |
| `mise run lint` | exit 0 |

The files of the wheel suite ran side by side, each with `bats --print-output-on-failure`. macOS did not run.

### The time of the eight tests

`bats -T`, with one test after the other, on CPython 3.12.15:

```text
ok 1 two SIGHUPs of one closed terminal let the finally block of the test finish in 2659ms
ok 2 10 seconds after a first SIGHUP, a load, a test, a cleanup and a zygote that still run end in 11284ms
ok 3 a program that calls purba's _main outlives the 10 seconds, and its next SIGHUP ends it in 15100ms
ok 4 two SIGHUPs in the second run of one program let the finally block of the test finish in 1148ms
ok 5 each pair of interrupts but two SIGHUPs ends purba at once by the second in 1745ms
ok 6 a finally block that takes 13 seconds after a Ctrl-C or a SIGTERM finishes in 13670ms
ok 7 a SIGHUP that the parent ignores, as nohup does, stays ignored in 1144ms
ok 8 a test that its own alarm ends is raised by SIGALRM, and the next test runs in 1157ms
```

The whole command took 49 s.

### A terminal closes

`closed.py` of [the spec](https://github.com/kalonji-tools/purba/issues/1880#issuecomment-8139256421), on a wheel of the head. A name says the Python, the test, the shell and the number of the run:

```text
3.12.15-clean-bash-1 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-bash-2 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-bash-3 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-none-1 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-none-2 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-none-3 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-zsh-1 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-zsh-2 0 of 3 alive after 1.0 s; the finally ran
3.12.15-clean-zsh-3 0 of 3 alive after 1.0 s; the finally ran
3.12.15-pdb-bash-1 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-bash-2 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-bash-3 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-none-1 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-none-2 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-none-3 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-zsh-1 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-zsh-2 0 of 3 alive after 10.0 s; the finally did not run
3.12.15-pdb-zsh-3 0 of 3 alive after 10.0 s; the finally did not run
3.13.13-clean-bash-1 0 of 3 alive after 1.0 s; the finally ran
3.13.13-pdb-none-1 0 of 3 alive after 10.0 s; the finally did not run
3.14.4-clean-bash-1 0 of 3 alive after 1.0 s; the finally ran
3.14.4-pdb-none-1 0 of 3 alive after 10.0 s; the finally did not run
```

The `finally` that did not run is the one behind the prompt of `pdb`, on Pythons with libedit.

### A test in C code

The C call of probe 3 is too short to decide this case: it takes 7 s on an idle machine. This run makes it ten times as long, with `hashlib.pbkdf2_hmac("sha256", b"a", b"b", 600_000_000)`. No shell started purba, and the Python is 3.12.15:

```text
b92a0915, run 1: 3 of 3 alive after 14.0 s; the finally did not run
b92a0915, run 2: 3 of 3 alive after 14.0 s; the finally did not run
b92a0915, run 3: 3 of 3 alive after 14.0 s; the finally did not run
8f0849d5, run 1: 0 of 3 alive after 10.0 s; the finally did not run
8f0849d5, run 2: 0 of 3 alive after 10.0 s; the finally did not run
8f0849d5, run 3: 0 of 3 alive after 10.0 s; the finally did not run
```

That test has no `finally`.
