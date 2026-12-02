# Port notes

Run (`oxitest -vv --color=never`, Python 3.12, output in `run-output.txt`):
`1 passed · 1 skipped`, exit 0. pytest on the originals: `1 passed, 1 skipped`.

## Where the port differs, and why

- **Skips.** `@pytest.mark.skipif(cond, reason=...)` becomes
  `@oxi.mark.skip(when=cond, reason=...)`. The condition and the reason are the same.
- **`tmp_path` becomes `tmp: TempDir`.** The path is now `tmp.path`.
- **The `writer` fixture becomes a file-local class `_Writer`**, built by the test.
  It needs no setup or teardown from the runner. I dropped the unused `clear`.
- **Each `assert` has a message**, as `strict = "abort"` requires. The compared
  values are the same.
- **Annotations.** Injection works by type, so `TempDir` is required. I added
  `-> None` too.

## Rules that are missing, wrong or unclear

1. **`reason=""` is documented as clean, but it is a violation.**
   `explanation/strict-mode.md` shows `@oxitest.mark.skip(when=condition, reason="")  # clean`.
   I ran a probe with `skip(when=True, reason="")`:
   ```
   tests/test_zz_probe.py::test_empty_reason  missing-mark-reason   skip
   strict violations found — aborting (exit 3)
   ```
2. **The missing-reason check depends on the condition.** The doc says that
   `skip(when=condition)` triggers. But a false `when` attaches no mark
   (`_mark_api.py`, `_SkipMark`), and my probe `skip(when=False)` with no reason
   was not flagged. A reasonless skip passes the check wherever it does not skip.
3. **`when` is evaluated at import time, but the marks page says otherwise.**
   `reference/python-api/marks.md` says that `when` is evaluated at import time.
   `use-markers.md` says "evaluated at collection time", and that marks are read in
   a prescan "without importing Python modules". It is not clear which is true.
4. **The marks reference shows no `skip` example.** The `--8<--` snippet includes
   were not rendered. I found the `when=` form only in `strict-mode.md` and in the
   source.
5. **`query tests -v` does not work.** `cli.md` documents `-v` for `query tests`.
   But `oxitest query tests -v` (and `--verbose=detailed`) is parsed as a run with
   the path `query`:
   ```
   error: no such path
     query
   A path that does not exist is a usage error, not an empty run.
   ```
   (exit 4). `oxitest query tests` without `-v` works.

## Surprises in the output

- **`-vv` ("full") adds only two `scheduling:` lines** to the default output. It
  still shows `.s`, with no test names and no skip reason. The reason appears only
  in `--json` output (`"message": "Template Strings not supported"`).
