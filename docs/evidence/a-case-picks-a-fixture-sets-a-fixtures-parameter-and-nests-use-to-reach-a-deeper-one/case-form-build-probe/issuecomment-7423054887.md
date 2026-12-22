## Resolved

**Yes: the 1015 runner, pyright and ty build each form of the candidates of #1427.** No candidate reopens.

The prototype is [`proto/case-and-fixtures` at `9434d914`](https://github.com/kalonji-tools/purba/tree/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form), from `proto/1015-form` at `107b09a6`. It is never merged. [Its README](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/README.md#L6-L37) holds the commands. Runs: CPython 3.12.15, pyright 1.1.414 (strict), ty 1.1.0.

| # | item | result |
|---|---|---|
| 1 | `use(factory, **kwargs)` | Both checkers refuse a wrong key and a wrong type, and reveal `Library` for a bare and a tuned `use(stocked)` ([pyright](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_checkers.txt#L3-L8), [ty](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_checkers.txt#L20-L24)) |
| 2 | nested `use(cat, library=use(stocked, …))` | Both reveal `Member`, and refuse `library=use(pg_db)` and a wrong key one level down. Each checker flags exactly the 7 lines marked `# ✗`, and no other ([pyright](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_checkers.txt#L10-L17), [ty](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_checkers.txt#L25-L29)) |
| 3 | one `stocked` for the whole case | `deep` tunes `stocked` through `cat`; the test's bare `use(stocked)`, built first, reads the tuned library ([`test_tune.py`](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/probes-1429/test_tune.py), [run](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429.txt)) |
| 4 | `case(stocked, …)` | Refused, with `case(test_…, x=use(stocked, books=…))` as the hint ([run L2](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429.txt#L2)). No checker refuses it, as `stocked` is callable. |
| 5 | two TUNEs of one factory | `sets the inputs of stocked twice, at test_refused.py:35 and test_refused.py:44` ([run L16-L17](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429.txt#L16-L17)). The same test with no TUNE in its case passes. |
| 6 | a TUNE of a stock | Refused ([run L21](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429.txt#L21)). Both checkers refuse it too, as the stock takes no such parameter. |
| 7 | a tunable parameter with no default | Refused, also when the case tunes it ([run L26](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429.txt#L26)) |

Each probe can fail:

- The runner at `107b09a6` refuses each TUNE file at import: `use() got an unexpected keyword argument 'books'`. It already runs a PICK ([run](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_old-runner.txt)).
- With the `cases.py` of `107b09a6`, pyright refuses every TUNE line ([run](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_checkers_old-cases.txt)).
- A mutant runner, whose TUNE holds only where it is written, fails `deep` and `once`: whichever input asks first builds `stocked` ([run](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/runs/probes-1429_mutant.txt)).

Two changes outside the 7 items:

- A plain default of a fixture's parameter is now an input that a case may set. The 1015 probe [`test_parameter_with_a_plain_default`](https://github.com/kalonji-tools/purba/blob/9434d914fa612717c10778720b0cac031ec1d247/prototypes/1015-form/probes/test_composed.py) now passes. Every other 1015 probe matches its docstring.
- The 1015 runner claimed its monitoring tool twice when the first file it armed held no test code. The prototype fixes it with one line in `arm`.

Unmeasured: a stage inside a TUNE, `use(cat, library=use(ann))`. `FORM.md` is unchanged, because the rating #1430 writes what its porters read.
