# What the build of #1971 prints

On Linux, with CPython 3.14.4, on 2027-01-01. Each output is of a release wheel.

| the file | the command | the wheel |
|---|---|---|
| `scenarios.txt` | `bash ../scenarios.sh c2-3.14`, with aiohttp 3.13.3, websockets 15.0.1 and cashews 7.6.0 | `73355534d8ae6aa2155d65ebd9c615633b0d4806` |
| `race.txt` | `bash ../scenarios.sh c2-3.14 test_race.py` | the same |
| `both-suppressed.txt`, `outside.txt` | `purba test_both.py --random-seed 1`, `purba test_outside.py --random-seed 1` | the same |
| `cost.txt` | `bash cost.sh` in `../cost`, in millions of instructions | "pull-request" is the same, and "main" is `bc5d267c` |
| `each-start.txt`, `race-apart.txt` | the two switches of the prototype, as `../README.md` says | `6835040c` |
