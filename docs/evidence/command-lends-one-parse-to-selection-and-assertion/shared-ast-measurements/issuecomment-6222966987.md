## Measurement: what assertion's rewrite costs before the run

The rewrite costs a small fraction of the parse it reads. [The second spec](https://github.com/kalonji-tools/purba/issues/580#issuecomment-6222202049) runs it for every selected module before the first test, so its cost is a cost of that decision.

### Method

- **Corpus.** The 50 `tests/test_*.py` files of loguru at `03de324`, 475 KB, 865 asserts.
- **Rust.** `ruff_python_parser` and `ruff_python_ast` pinned at `=0.0.17`, in a release build.
- **Rewrite.** A `Visitor` collects the range of the test of each `Stmt::Assert`. The splice inserts `_purba_ran(i, ` before each range and `)` after it, and copies the source text of each test.
- **Time.** The median of 21 runs for each file, summed over the files, in three separate runs. The parse is timed in the same runs.
- **Check.** Each rewritten text is parsed again, and its line count is compared with the source.

### Results

| measure | value |
|---|---|
| rewrite, all 50 modules | 0.43 to 0.44 ms |
| ruff parse, the same runs | 7.19 to 7.30 ms |
| rewrite as a share of the parse | about 6% |
| rewritten text against the source | 1.03 times |
| rewritten texts that parse, with every line kept | 50 of 50 |

### Limits

- The parse took 3.48 ms in [the first measurement](https://github.com/kalonji-tools/purba/issues/580#issuecomment-6179050920) and 7.2 ms here, on the same machine. Only the ratio inside one run counts.
- The rewrite does not capture values. That belongs to the design in depth of assertion.
- The corpus is the test suite of one project.

Assisted-by: Claude:claude-opus-5-5
