## Findings of the prototype

The branch is [`proto/1903-shared-loads` at `f8771be1`](https://github.com/kalonji-tools/purba/tree/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903). Its [README](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/README.md) says how to run each probe, and [`holder.rs`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/crates/execution/src/holder.rs) holds the candidates. Each number below comes from a release wheel of `e6bff653`. On Linux it ran on CPython 3.12.15.

A holder is a process that imports libraries and runs no test. purba asks it for the zygote of a module, and the zygote starts with those libraries. A holder refuses a library whose import raises, warns, writes, ends the process, or leaves something that purba would see, such as a thread or a changed warning filter. Each module then loads that library itself, as today. "Share all" refuses nothing.

I added a fifth candidate while I built the four. **Share the leading libraries** is "share the first imports", but an `import os` between two libraries is not shared by its name, and does not split what two modules share.

### Does each test keep its outcome?

29 scenarios ran at N=1 and at N=4, against the run that shares nothing ([`probe.txt`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L1-L59)). Each candidate gives the same answer at N=4 as at N=1.

| what differs from today | own imports | first imports | leading libraries | share all |
|---|---|---|---|---|
| ① a submodule that only another module imports ([L2](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L2-L3)) | – | – | – | differs |
| ② an environment variable or `sys.path`, set above an import ([L4](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L4-L7)) | differs | – | – | differs |
| ③ two libraries in opposite orders ([L8](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L8-L9)) | differs | – | – | differs |
| ④ a thread, a file or a process that an import leaves ([L10](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L10-L17)) | – | – | – | differs |
| ⑤ a warning filter, or a warning ([L20](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L20-L27)) | – | – | – | differs |
| ⑧ a file beside one module, with the name of a library ([L48](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L48-L49)) | – | – | – | differs |
| a library that keeps `os.getpid()`, reads which module imports it, or counts `sys.modules` ([L38](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L38-L43)) | differs | differs | differs | differs |
| a library that writes a file as it loads ([L46](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/probe.txt#L46-L47)) | writes once | writes once | writes once | writes once |

No candidate changes the other scenarios: a shared mapping, an `atexit` function, a signal handler, a seed of `random`, an import that raises, prints or ends the process, a test that changes a library, an interrupt during an import or a test, and a SIGKILL to purba.

- **No check of the prototype sees the last two rows.** Each library in them was written for this probe. How many real libraries do the same is unmeasured.
- **A holder must put back the state of `random` after each fork.** CPython seeds `random` again in a child, so a library that calls `random.seed(0)` as it loads would lose its seed. With the state put back, the modules of one holder start with the same state.

### How much time does it save?

Each module holds the import lines of one real test module, and one trivial test. The median of 3 runs, or one run for pydantic and networkx, at N=1 ([small](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/suites-small.txt), [large](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/suites-large.txt)). Each way prints the same screen in each suite.

| suite | modules | today | own imports | first imports | leading libraries | share all |
|---|---:|---:|---:|---:|---:|---:|
| networkx | 267 | 43.9 s | 7.0 s | 12.4 s | 6.7 s | 5.2 s |
| pydantic | 113 | 9.0 s | 4.9 s | 8.6 s | 5.1 s | 2.2 s |
| rich | 63 | 4.0 s | 2.4 s | 3.5 s | 3.1 s | 1.3 s |
| click | 43 | 2.3 s | 1.4 s | 1.9 s | 1.4 s | 0.6 s |
| jinja2 | 22 | 1.8 s | 1.0 s | 1.5 s | 1.0 s | 0.7 s |
| attrs | 25 | 1.3 s | 0.8 s | 1.2 s | 0.8 s | 0.6 s |

These modules do almost nothing but load. A real suite saves the same seconds, and a smaller part of its run. No real suite ran whole.

### What does it cost when nothing is shared?

Nothing that I can measure. One module of 960 trivial tests at N=4 takes a median of 986 ms today and 1,003 ms with the leading libraries. One module of 240 tests at N=1 takes 989 ms and 996 ms. Five runs of one way differ by more than that ([`nothing.txt`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/nothing.txt)).

### Which popular libraries can be shared?

A holder shares 19 of the 27 import names that I tried ([`libraries.txt`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/libraries.txt#L1-L29)). It refuses numpy, pandas, scipy, matplotlib, `matplotlib.pyplot`, requests, boto3 and sklearn, because each changes the warning filters as it loads. The base of this prototype also blocks each module that imports one of them, with sharing and without.

If the holder instead puts the filters back, it shares seven of the eight ([L30](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/libraries.txt#L30-L39)). sklearn also changes the environment. Ten modules that import numpy and pandas then take 0.5 s with the leading libraries, and all pass. Today they take 3.2 s, and all are blocked ([`pandas.txt`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/pandas.txt)). A build must put the filters back in a module that loads the library itself too, or sharing decides whether the module is blocked.

### macOS

The same scenarios ran on `macos-26-intel` ([`macos-intel.txt`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/macos-intel.txt)) and on `macos-latest`, which is ARM ([`macos-arm.txt`](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/macos-arm.txt)), with "share the first imports" and "share the leading libraries". Both ran macOS 26.7.3 and CPython 3.13.

- **Each scenario answers as on Linux, but one.** A process that a refused library started lives on ([L16](https://github.com/kalonji-tools/purba/blob/f8771be16f7b2babf2273cec9558dcf69985cb39/proto/1903/raw/macos-arm.txt#L16-L17)), because the prototype kills it on Linux alone.
- No time was measured there.

### What no probe covered

- A Python without `os.getrandom`, where `random` keeps a file open, so that a holder would refuse it. [My note on the `/dev/urandom` issue](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8142155139) has the times of such a Python.
- A library that reads which standard modules are loaded already. "Share the leading libraries" can load it before an `import os` that stands above it.
- Free-threaded CPython, and purba's own end-to-end tests under a candidate.

Assisted-by: Claude:claude-opus-5-6
