# How often CPython ignores an exception in a case that passes, and what one collection costs

`ignored_plugin.py` is a plugin of pytest that counts each call of `sys.unraisablehook` in a case. After each case it also collects garbage, so it sees a cycle too. `result.txt` holds the counts and the commit of each suite. It counts no exception of an import and none at the end of the process.

```bash
IGNORED_OUT=<out>/<suite> PYTHONPATH=<this folder> python -m pytest -p no:cacheprovider -p no:unraisableexception -p ignored_plugin -q
```

networkx and pydantic ran on several workers of pytest-xdist, and pydantic ran without `tests/pydantic_core`. `test_control.py` shows that the plugin sees a plain object and a cycle.

`collect.py` times `gc.collect()` after an import, and `collect.txt` holds its output on Linux with CPython 3.14.4.
