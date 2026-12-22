## Shortlists

Each part not designed yet has a shortlist for each of its needs. A shortlist picks no crate. [A design in depth waits for what it assumes](https://github.com/kalonji-tools/purba/blob/2790c1e/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md#decision-outcome) holds the pick for the design of each part. The person decided each point below on 2026-11-14.

The candidates and their levels come from [Which needs of the parts not designed yet could a crate meet, and which crates meet purba's criteria for each need?](https://github.com/kalonji-tools/purba/issues/961#issuecomment-6875810592), in [`research/future-crates.md`](https://github.com/kalonji-tools/purba/blob/8607015ff23c21b1c41fea9d17c6f693502f6679/research/future-crates.md). They were measured on `main` at [`2790c1e`](https://github.com/kalonji-tools/purba/tree/2790c1e), on 2026-11-14. The criteria and the formula are those of [What must a crate meet to become a dependency of purba, and what threshold must it reach?](https://github.com/kalonji-tools/purba/issues/959#issuecomment-6874200802).

```
 41 candidates
      │
      ▼
 advisory ✗ ──► encoding is off
 source   ✓ all
 trust    ✓ all, the person
 licence  ✗ 10 ──► on the list, marked ⚖
      │
      ▼
 40 on the lists, each with the relief it needs:  relief > pain
      │
      ▼
 the design of each part scores relief, measures again, and picks
```

### How to read a shortlist

- **A crate on a list passes the advisory, source and trust checks.**
- **⚖ means that the licence gate refuses the crate today.** [`.cargo/deny.toml`](https://github.com/kalonji-tools/purba/blob/2790c1e/.cargo/deny.toml) says: "A licence that one crate needs is an exception for that crate." `ryu` and `is-macro` joined so. [Where is a waiver recorded, and when does a waiver change the algorithm that decides whether a crate joins?](https://github.com/kalonji-tools/purba/issues/969) decides whether such an exception is a waiver.
- **"needs" is the lowest relief that joins.** A crate joins when its relief exceeds its pain. Below pain 2 it needs relief 2, and from pain 2.00 it needs relief 3. Relief 1 never joins.
- **The design scores relief when it picks.** Relief depends on the code that the design would write without the crate, and that code is not designed yet.
- **If a design lets another part name a crate's types, the blast area of the crate becomes 3, and every crate on these lists needs relief 3.** Each blast area below is a floor, because no part has a design.
- **The levels are frozen at 2026-11-14.** The design measures them again when it picks.
- **"inferred"** marks a need that no line states. The design of its part confirms or drops it.
- **"met"** marks a need that std or a crate purba already names meets. It has no list.

### Strictness

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| read a test's code to judge its shape | met | | | `ruff_python_parser` and `ruff_python_ast` |
| fork a process for each assay | `nix` | 1.93 | 2 | `libc` has `fork`, `waitpid` and `pipe` today |
| | `rustix` | 2.07 | 3 | |
| carry an assay's reading back to the case's process | `rmp-serde` | 1.86 | 2 | std gives the channel, and `serde` derives the shape |
| | `serde_json` | 1.86 | 2 | |
| | `postcard` | 2.00 | 3 | |
| inferred: block a C library's own socket, below Python | `seccompiler` | 1.36 | 2 | ⚖ `Apache-2.0 OR BSD-3-Clause`. Linux only. Its repository is archived, and its code now lives in `rust-vmm/rust-vmm` |

### Parsing

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| decode a module by its encoding declaration, as CPython does | `encoding_rs` | 1.64 | 2 | ⚖ `(Apache-2.0 OR MIT) AND BSD-3-Clause`. It reads `latin-1` as windows-1252, so `0x80` decodes to `'€'`, where CPython gives `'\x80'` |
| | `textcode` | 1.79 | 2 | about 1/54 of the downloads of the next-smallest candidate |
| | ~~`encoding`~~ | | off | RUSTSEC-2021-0153 marks it unmaintained, with no patched version |
| report more than one syntax error for a file | met | | | `ruff_python_parser` |

### Configuration

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| read a configuration file that holds keys, and inferred: in TOML or in `[tool.purba]` | `toml` | 1.36 | 2 | only if the design picks TOML. No line states the format |
| | `toml_edit` | 1.36 | 2 | |
| | `pyproject-toml` | 2.43 | 3 | ⚖ through 21 crates: `pep508_rs`, `pep440_rs`, `version-ranges` and 18 ICU and zerovec crates |
| pick a run's files by platform | met | | | `std::env::consts::OS`, or `sys.platform` through `pyo3` |
| inferred: write the platform rule as PEP 508 markers (also selection) | `pep508_rs` | 2.57 | 3 | ⚖ `Apache-2.0 OR BSD-2-Clause`, and 20 crates it brings |

### Selection

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| find the test files under a directory | `walkdir` | 1.57 | 2 | std `fs::read_dir` with recursion written by hand |
| | `ignore` | 2.00 | 3 | |
| parse the query language that names tests | `nom` | 1.64 | 2 | |
| | `winnow` | 1.64 | 2 | |
| | `pest` | 1.71 | 2 | |
| | `chumsky` | 2.00 | 3 | ⚖ through `foldhash` 0.2.0, Zlib. 0.14.1 was published from a dirty tree |
| give one module one identity, whatever the spelling of its path | `normpath` | 1.50 | 2 | std `path::absolute` and `fs::canonicalize` meet it today |
| | `path-clean` | 1.64 | 2 | |
| inferred: match paths against glob patterns in a query | `globset` | 1.50 | 2 | |

### The Rust/Python seam

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| carry a live Python object between Rust and Python | met | | | `pyo3` |

### Fixtures

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| keep an async fixture on its event loop, and inside its test's task | `pyo3-async-runtimes` | 1.93 | 2 | ⚖ `Apache-2.0`. 0.30.0 needs `pyo3 ^0.30`, and purba pins 0.29.2. `pyo3` calls `asyncio` today |
| build, tear down, sample or checkpoint a stock | no crate | | | each runs the tester's Python |

### Assertion

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| show the values of an assert that did not hold | met | | | ruff rewrites at node ranges, and `pyo3` reads each `repr` |
| inferred: show a diff between two values that differ (also reporting) | `similar` | 2.00 | 3 | ⚖ `Apache-2.0` |
| | `imara-diff` | 2.14 | 3 | ⚖ `Apache-2.0`, and `foldhash` 0.1.5, Zlib |
| | `difflib` | 2.21 | 3 | |

### Execution

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| capture a test's output | `os_pipe` | 1.64 | 2 | `libc` has `pipe` and `dup2`, and std has `io::pipe` |
| | `gag` | 2.14 | 3 | |
| await an `async def` test | `pyo3-async-runtimes` | 1.93 | 2 | as in fixtures |

### Dispatch

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| fork each test from a zygote, and start a test on macOS | `nix` | 1.93 | 2 | `libc` has `fork`, `waitpid`, `kill` and `posix_spawn` today |
| | `rustix` | 2.07 | 3 | |
| end a test that hangs, on a timeout | `tokio` | 1.29 | 2 | `libc` has `kill`, `waitpid` and `poll`, and std has `time::Instant` |
| | `polling` | 1.43 | 2 | |
| | `nix` | 1.93 | 2 | |
| | `rustix` | 2.07 | 3 | |
| hand a worker's outcome to the parent, as data | `rmp-serde` | 1.86 | 2 | `serde` derives `Serialize` and `Deserialize` on `Outcome` today |
| | `serde_json` | 1.86 | 2 | |
| | `postcard` | 2.00 | 3 | |
| run tests in parallel | met | | | std `thread::available_parallelism` and `libc::waitpid` |
| plan a run as a graph before running it | `petgraph` | 1.57 | 2 | ⚖ through `foldhash` 0.1.5, Zlib. No part owns the plan yet |

### Reporting

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| write outcomes as data for an agent or an integrator | `serde_json` | 1.86 | 2 | |
| write JUnit XML | `quick-xml` | 1.36 | 2 | a record places JUnit output in reporting, and no record admits it |
| | `junit-report` | 2.00 | 3 | |
| | `quick-junit` | 2.00 | 3 | |
| render a location as a line and a column | met | | | `ruff_source_file::LineIndex` |
| inferred: colour the text, and find out whether stdout is a terminal | `owo-colors` | 1.36 | 2 | std `io::IsTerminal` finds a terminal |
| | `anstream` | 1.50 | 2 | |
| | `supports-color` | 1.57 | 2 | ⚖ `Apache-2.0`, and `is_ci` |

### Command

| need | crate | pain | needs | note |
| --- | --- | --- | --- | --- |
| read the command's flags | `clap` | 1.29 | 2 | the parser must return its error to command, and never end the process |
| | `bpaf` | 1.50 | 2 | |
| | `lexopt` | 1.50 | 2 | |
| | `pico-args` | 1.71 | 2 | |

### Decided

| point | decision | why |
| --- | --- | --- |
| relief | the design scores it when it picks, and each crate shows the relief it needs | relief depends on code that is not designed yet |
| a crate that the licence gate refuses | on the list, marked ⚖ | `.cargo/deny.toml` adds an exception for the crate that needs a licence |
| which needs | each need: stated, inferred and marked, or met and marked | every part has an entry |
| where the shortlists live | this comment, frozen at 2026-11-14 | the design measures again when it picks, so no file in the tree holds numbers that go stale |
| trust | passes for all 41 | the `repository` field matches the repository for each, and no advisory says malicious. A dirty tree, an archived repository and few downloads do not make a crate another project than the one meant |
| `clap` | on the list | [A run exits 0 only when it checked something and every test passed](https://github.com/kalonji-tools/purba/blob/2790c1e/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md) says: "Command reads its argument without clap. clap exits 2 on a usage error, and 2 means `unknown` here." Its reason holds for `get_matches_from` only. A probe of clap 4.6.7 shows that `try_get_matches_from` returns the error for `--bogus`, for a missing path and for `--help`, and command then chooses the code. The spec behind the record also said that the run takes one path and no flag, so a parser's relief was 1. Flags are coming, and the design scores relief when it picks. |

### Probe of clap 4.6.7

```
 call                   --bogus          (no path)        --help
 get_matches_from       exits 2          exits 2          exits 0
 try_get_matches_from   returns          returns          returns
                        UnknownArgument  MissingRequired  DisplayHelp
                        → the probe 3    → the probe 3    → the probe 3
```

Assisted-by: Claude:claude-opus-5-5
