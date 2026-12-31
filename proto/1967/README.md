# The held output of a case

The prototype of [the build of the streams, the text and the dial](https://github.com/kalonji-tools/purba/issues/1967). `main` is `041fe17c`, and each screen comes from a release wheel on Linux.

| file | what it holds |
|---|---|
| `scenarios.txt`, `scenarios.main.txt` | the tests of `scenarios/` on CPython 3.14.4, and what differs on 3.13.13 and 3.12.14 |
| `terminal.txt`, `terminal.main.txt` | the tests of `terminal/`, which `terminal.py` runs in a terminal of its own |
| `dial.txt` | what `dial.sh` prints: each level, and each wrong value |
| `cost.txt` | what `cost.py` prints: two sets of 14 rounds |
| `probes.txt` | a SIGKILL of purba (`killed.sh`), a stdout that nobody reads (`blocked.py`), the memory (`memory.py`), an audit event (`audit.py`), and the text of a load (`load.sh`) |
| `turned.txt` | the 55 tests of `tests/*.bats` that fail on the prototype, each with why |

Each file above, and each suite below, ran on wheels built at `f777bb05`. The later commits change no code.

- `tests/*.bats`: 1,010 pass and 55 fail.
- `cargo test --workspace --all-targets`: 821 pass and 1 fails. `each_strict_check_has_a_case_in_the_file_of_strictness` asks for a case of `ignored-exception` in `tests/strictness.bats`.
