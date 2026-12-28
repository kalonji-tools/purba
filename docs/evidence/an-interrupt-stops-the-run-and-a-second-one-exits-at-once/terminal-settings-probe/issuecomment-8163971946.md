## Probe 5: every check after the post pass

Head `0f032d03`. The two wheels are built from `ea53ca1d`, which has the same `crates` and `tests`. Linux, bats 1.14.0, CPython 3.12.15, 3.13.13 and 3.14.4.

| what ran | result |
|---|---|
| each test of `tests`, on each version | 650 of 650 on each |
| `mise run test:rust` | 766 passed, 0 failed |
| `mise run lint` | exit 0 |
| two Ctrl-C at the prompt of `pdb`, 36 runs on each version | the echo is on after all 108 |
| a Ctrl-C, and then a SIGTERM to purba alone, 18 runs on each version | on after all 54 |
| `purba test_file.py \| less` from a bash script, `q`, and one Ctrl-C, on 3.13 | on after all 3 |

`interrupt.bats` and `debugger.bats` ran with `bats --jobs 8`, which starts a test with SIGINT ignored. One test of each failed for that reason on each version. Each one passes in the foreground. [Probe 3](https://github.com/kalonji-tools/purba/pull/1938#issuecomment-8163336099) holds the script of the run.

macOS and free-threaded 3.14 did not run here.

<details><summary>The output</summary>

```text
3.12: 648 ok, 2 not ok, planned 650
not ok 11 a debugger sees nothing of purba after an interrupt, but the undo of the stock
not ok 76 a child that a test forks has the signal handlers that Python has without purba
3.12, the two in the foreground:
ok 1 a debugger sees nothing of purba after an interrupt, but the undo of the stock
ok 1 a child that a test forks has the signal handlers that Python has without purba
3.13: 648 ok, 2 not ok, planned 650
not ok 11 a debugger sees nothing of purba after an interrupt, but the undo of the stock
not ok 76 a child that a test forks has the signal handlers that Python has without purba
3.13, the two in the foreground:
ok 1 a debugger sees nothing of purba after an interrupt, but the undo of the stock
ok 1 a child that a test forks has the signal handlers that Python has without purba
3.14: 648 ok, 2 not ok, planned 650
not ok 11 a debugger sees nothing of purba after an interrupt, but the undo of the stock
not ok 76 a child that a test forks has the signal handlers that Python has without purba
3.14, the two in the foreground:
ok 1 a debugger sees nothing of purba after an interrupt, but the undo of the stock
ok 1 a child that a test forks has the signal handlers that Python has without purba

$ python stages.py v3.12/bin/purba 36 cc
   36 ECHO-OFF+raw > ECHO-OFF+raw > echo | SAME | SIGINT
$ python stages.py v3.12/bin/purba 18 ct
   18 ECHO-OFF+raw > ECHO-OFF+raw > echo | SAME | SIGTERM
$ python stages.py v3.13/bin/purba 36 cc
   36 ECHO-OFF+raw > ECHO-OFF+raw > echo | SAME | SIGINT
$ python stages.py v3.13/bin/purba 18 ct
   18 ECHO-OFF+raw > ECHO-OFF+raw > echo | SAME | SIGTERM
$ python stages.py v3.14/bin/purba 36 cc
   36 ECHO-OFF+raw > ECHO-OFF+raw > echo | SAME | SIGINT
$ python stages.py v3.14/bin/purba 18 ct
   18 ECHO-OFF+raw > ECHO-OFF+raw > echo | SAME | SIGTERM
$ python shells.py v3.13/bin/purba less   # 3 times
the echo after purba is on
the echo after purba is on
the echo after purba is on
```

[The spec](https://github.com/kalonji-tools/purba/issues/1894#issuecomment-8162578153) holds `stages.py`, and [probe 4](https://github.com/kalonji-tools/purba/pull/1938#issuecomment-8163659293) holds `shells.py`.

</details>

Assisted-by: Claude:claude-opus-5-6
