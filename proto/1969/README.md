# Prototype of the reach of an interrupt (#1969), throwaway

- `run.sh <purba> <out>` runs each scenario below. `raw/<purba>-<python>/` holds what it gave.
  - `signals.txt`: a second interrupt in a call, in a load and with no reader; a SIGHUP; the two bugs; an interrupt to one process alone (`probe.py`).
  - `own-handler.txt`: a wrong test with a signal handler of its own (`extra.py`).
  - `time-limit.txt`: two interrupts after the time limit (`more.py`).
  - `inside-a-test.txt`: a purba that runs inside a test (`inner.py`).
  - `second-after-a-delay.txt`: whether the count prints, by the delay of the second interrupt (`late.py`).
  - `roles.txt`: one interrupt to purba, to the zygote, to the test and to the guard alone (`roles.py`).
  - `third.txt`: whether purba dies with nobody at its stdout, also where the parent masks SIGALRM (`third.py`).
  - `storm-*.txt`: one or two interrupts at random moments of 150 runs each (`storm.py`).
- `suite.sh <tests> <venv> <fault venv>` runs the bats tests. `raw/suite.txt` holds what it gave.
- `raw/first-version/`: two faults of the version before `8824a18a`, a wrong test that passed and a process that purba ended.
- `wheel.sh <tree> <name> [fault]` builds the wheel and its three venvs.
