## What purba does on an interrupt today

A probe on a wheel built from `main` at `79288dc`, installed in a new venv. `main` at `9051ab2` changes no line it reads. The module holds three tests that each sleep 3 seconds, and `test_one` writes to a log in its `finally`. The signal goes to purba's process group, as a terminal's Ctrl-C does.

| signal | stdout | `finally` of `test_one` | exit |
|---|---|---|---|
| none | `3 tests: 3 passed` | ran | 0 |
| SIGINT during `test_one` | `test_slow.py::test_one raised: KeyboardInterrupt:`, then `test_two` and `test_three` pass | ran | 4 |
| SIGINT while the module loads | `test_load.py project error: KeyboardInterrupt:`, and `test_one` blocked | (no test ran) | 4 |
| SIGTERM during `test_one` | nothing, not even the count | never ran | 143 |

- **Ctrl-C ends only the test that runs**, as [the exit-code record](https://github.com/kalonji-tools/purba/blob/9051ab2/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#L84) says in its Downside. The landscape's concern stops the run.
- **SIGTERM kills purba by its default action.** No line, no count and no cleanup reach the tester. No record promises otherwise, so it is not a defect.

A first run of the probe signalled the shell that wrapped purba, and not purba. It showed every test pass, and is discarded. To send a terminal's Ctrl-C, a script needs job control (`set -m`) and `kill -INT -- -<pid>`.

### SIGKILL

| what the process tries | SIGTERM | SIGKILL |
|---|---|---|
| `signal.signal` with a handler | accepted | `OSError: [Errno 22] Invalid argument` |
| `signal.signal` with `SIG_IGN` | accepted | `OSError: [Errno 22] Invalid argument` |
| `pthread_sigmask(SIG_BLOCK)` | the mask holds it | the call returns, and the mask does not hold it |
| sent while a `finally` waits | the handler and the `finally` ran, exit 0 | neither ran, exit 137 |

Assisted-by: Claude:claude-opus-5-5
