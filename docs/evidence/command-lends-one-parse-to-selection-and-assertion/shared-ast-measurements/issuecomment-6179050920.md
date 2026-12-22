## Measurement: what a parse costs beside what a run already pays

A ruff parse is cheap beside the work a run already does to load the same module. A tree kept in memory costs ten times its source.

### Method

- **Corpus.** The 50 `tests/test_*.py` files of loguru at `03de324`, 475 KB of source.
- **Rust.** `ruff_python_parser`, `ruff_python_ast` and `ruff_text_size` pinned at `=0.0.17`, in a release build. Each time is the median of 21 runs for each file, summed over the files.
- **Memory.** A global allocator counted the live bytes before and after one `parse_module`, with its source kept beside the tree.
- **Store request.** A `Mutex<HashMap<PathBuf, Arc<_>>>` lookup with an `Arc` clone, the median of 1,001 requests.
- **CPython.** 3.13.13. `compile()` is the median of 21 runs for each file. The import is one pass for each file, after `loguru` and `pytest` loaded. The cached bytecode is `marshal.loads` of the compiled code, the median of 21 runs.

### Results

| measure | 50 files |
|---|---|
| file read | 0.13 ms |
| ruff parse | 3.48 ms |
| ruff parse, for each KB of source | 7.3 µs |
| ruff parse, median file | 53 µs |
| store request, all 50 | 0.005 ms |
| CPython `compile()` | 44.9 ms |
| import | 211.8 ms |
| `marshal.loads` of cached bytecode | 1.0 ms |
| `sha256` of each source | 0.25 ms |
| live bytes a kept tree and its source hold | 4.7 MB, 10.0 times the source |

- **A ruff parse costs about one thirteenth of CPython's `compile()` of the same file.**
- **The ruff parse is 1.4% of the compile and the import together.**
- **A store saves one ruff parse for each module, so its saving stays near that fraction.** The saving grows with the number of parts that parse one module, and not with the size of the suite.
- **The ruff tree cannot be written to disk, because no node is serializable.** Across runs, the large saving is cached bytecode: 1.0 ms in place of 44.9 ms.

### Limits

- One machine, with the files in the page cache.
- The import is one pass, not a median.
- Live bytes count what the allocator was asked for, not the resident set.
- The corpus is the test suite of one project.

Assisted-by: Claude:claude-opus-5-5
