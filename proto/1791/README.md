# Prototype: a replay runs to the end of its test

Throwaway. It answers what [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) does on a real run, before its spec.

The branch is `main` at `b448e3f3`, then [the draft of the fingerprints](https://github.com/kalonji-tools/purba/pull/2015) at `bce13313` as one commit, and then two commits:

| wheel | commit | what it does |
|---|---|---|
| `base` | `62881ec9` | a replay ends at its expectation, as on `main` |
| `to-the-end` | `ae1b7b1a` | a replay runs to the end of its test, and each breach of a replay gives a line |
| `once` | `80c1d30e` | the same, but a replay adds no line of what its case left too |

- `scenarios/` holds each test module. `run.sh` runs one on a wheel, in a folder of its own.
- `screens.txt` holds what each wheel printed for each module, and what each run left.
- `interrupt.txt` holds a Ctrl-C while a replay waits for a thread, and while it leaves its `with`.
- `suite.txt` holds the tests of the branch that each wheel fails. No test of the branch was changed for the new behavior. The Rust tests got only the new signatures.
- `cost.txt` holds the times.

All of it ran on Linux, with CPython 3.14.4. Nothing ran on macOS, or on another Python.
