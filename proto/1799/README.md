# PROTOTYPE (#1799), throwaway: purba imports `inspect` before it forks

It builds on `main` at `4fab1265`, and answers where purba imports the standard modules that its code needs in a case, and which ones.
`proto_hold` at the end of `crates/execution/src/lib.rs` holds all of it.

| variable | value | what it does |
|---|---|---|
| `PURBA_PROTO_AT` | unset, or `off` | as `main` |
| | `purba` | purba's own process imports them, once a run, before the first fork |
| | `zygote` | each zygote imports them, before it loads its module |
| | `after` | each zygote imports them, after the load |
| `PURBA_PROTO_HOLD` | `inspect` | the default |
| | a list with commas | these modules; `module:function` also calls the function |

| file of `raw/` | command | what it shows |
|---|---|---|
| `trivial-main.txt`, `trivial-purba.txt` | `trivial.sh main`, `PURBA_PROTO_AT=purba trivial.sh proto` | the `.pyc` files that each process of 3 trivial tests opens |
| `bench-*.txt` | `bench.py` | the time of six workloads, 5 rounds in turns |
| `hook.txt` | purba in `hook/` | each import that a passing case makes, as an audit hook prints it |
| `edges.txt` | `edges.sh` | 16 scenes that an early import could change |
| `same-3.14.txt` | `PLANT=approx/test_far.py same.sh 3.14` | purba's own test modules, with and without the import |
| `own-proto-3.14-purba.txt` | `PURBA_PROTO_AT=purba own.sh proto-3.14` | what the cases of purba's own test modules still open |
| `left-3.14.txt` | `left.py` on the folder of `own.sh` | the same, for the 144 runs that exit 0 alone |

`wheel.sh` builds the wheels. In `bench-*.txt`, `purba failure` also holds `traceback`, `textwrap` and the data of `sysconfig`.
All of it ran on Linux on 2027-01-02, while another session used the machine. Nothing ran on a Mac.
