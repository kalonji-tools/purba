# The lines of a load that raised, and a load that forks

A prototype for [The project error of a load that raised names the line at the module's top that ran, and the frame that raised](https://github.com/kalonji-tools/purba/issues/1787) and [A module that forks as it loads, and goes on in both processes, hangs the run](https://github.com/kalonji-tools/purba/issues/2002).
It is never merged.

- `8bcd5414` names where a load raised.
- `913e41ae` adds the check of the process that a load forked.

Each wheel is a release build, and each run took place on Linux with CPython 3.12.15, 3.13.13 and 3.14.4.
The scripts read the wheels from `/tmp/claude-1787`.

| file | command |
|---|---|
| `raw/main-<version>.txt`, `raw/both-<version>.txt` | `run.sh main <version>` on `188847f6`, `run.sh both <version>` on `913e41ae`. Each module of `scenarios/` runs alone. The `blocked` lines and the line of the seed are left out. |
| `raw/forks-main.txt`, `raw/forks-both.txt` | `race.sh 40 <wheels>`. Each module of `forks/` runs 40 times on each Python, 10 at once. |
| `raw/forks-first.txt` | `race.sh 40 main-3.12 main-3.14 load-3.12 load-3.14`, where `load` is `8bcd5414` |
| `raw/cost.txt` | `hyperfine -N -i -w 2 -r 15` on three modules of `scenarios/` with CPython 3.14.4, while other work ran on the machine |
| `raw/suite.txt` | `suite.sh` on `913e41ae`, and on `188847f6` for the files with a failure; `cargo test --all-targets` on `913e41ae` |
