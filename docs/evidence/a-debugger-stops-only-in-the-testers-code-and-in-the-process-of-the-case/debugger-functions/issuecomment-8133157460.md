## Probe 1: the tests, on the code before the change

The tests are `db5555c6`. The purba is a wheel of `533e3822`, built with `maturin build` and installed in a venv for each CPython. Each has the GIL. On Linux.

```console
$ PATH="<venv>/bin:$PATH" bats --print-output-on-failure tests/debugger.bats
```

Each test fails, on each of the three:

```text
not ok 1 a debugger sees the test, its stock and its atexit function, and nothing of purba
not ok 2 a debugger sees nothing of a raises
not ok 3 a debugger sees nothing of a warns, but what Python runs as the test warns
not ok 4 a debugger sees nothing of purba after a test that raises
not ok 5 breakpoint() stops once, though a replay runs the test for each later expectation
not ok 6 breakpoint() in a later expectation stops once, though a process reads it alone
```

How many functions a debugger saw beyond the wanted ones, summed over its two ways, for the four tests that count them:

| test | 3.12.15 | 3.13.13 | 3.14.4 |
|---|---|---|---|
| 1 | 1154, 50 of them in a fork | 2278, 54 of them in a fork | 2355, 38 of them in a fork |
| 2 | 225, 0 of them in a fork | 301, 0 of them in a fork | 309, 0 of them in a fork |
| 3 | 1197, 0 of them in a fork | 2249, 0 of them in a fork | 2574, 0 of them in a fork |
| 4 | 6161, 0 of them in a fork | 6750, 0 of them in a fork | 10625, 0 of them in a fork |

The start of the output of test 1, then tests 5 and 6, on 3.12.15:

```diff
@@ -1,12 +1,1166 @@
+inspect.py iscoroutine in the case
+inspect.py isasyncgen in the case
 test_seen.py test_holds in the case
 test_seen.py count in the case
+threading.py main_thread in the case
+threading.py enumerate in the case
+threading.py _after_fork in a fork
```

```text
not ok 5 breakpoint() stops once, though a replay runs the test for each later expectation
# (in test file tests/debugger.bats, line 82)
#   `diff -u - seen <<<'stopped'' failed
# @@ -1 +1,3 @@
#  stopped
# +stopped
# +stopped
# Last output:
# test_replay.py::test_replay passed
# 1 case: 1 passed
not ok 6 breakpoint() in a later expectation stops once, though a process reads it alone
# (in test file tests/debugger.bats, line 89)
#   `diff -u - seen <<<'stopped'' failed
# @@ -1 +1,2 @@
#  stopped
# +stopped
# Last output:
# test_alone.py::test_alone passed
# 1 case: 1 passed
exit 1
```

Test 4 on 3.12.15 sees, by file:

```text
   3452 _parser.py
   1489 <frozen
    392 dis.py
    298 _compiler.py
    132 enum.py
    118 <string>
     82 sysconfig.py
     64 pathlib.py
```
