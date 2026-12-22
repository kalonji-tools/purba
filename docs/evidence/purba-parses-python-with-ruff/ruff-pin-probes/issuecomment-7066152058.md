## Probe: the tag of each pin, and CPython's compile of the tab module

For [the post pass of `92275769`](https://github.com/kalonji-tools/purba/pull/1145#issuecomment-7066035976), which found record facts with no source that shows its output. Run on 2026-11-21, on Linux, from the worktree at `92275769`.

### The commit that each pin names, and its tag

```
$ curl -sfL https://static.crates.io/crates/ruff_python_parser/ruff_python_parser-<v>.crate | tar xz
$ grep -o '"sha1": *"[0-9a-f]*"' ruff_python_parser-<v>/.cargo_vcs_info.json
0.0.2 "sha1": "7f0436561d013b190b2a7ccad6f6ddda749102f9"
0.0.12 "sha1": "22f65a2ab5052990503985c7c794de37598d531e"
0.0.17 "sha1": "5b27c1ccfaa230fb195855f5cf3404a21e3379cd"
0.0.23 "sha1": "a7ba68b4919e56b6af949a42b2da38fe4eec67a9"
$ git ls-remote --tags https://github.com/astral-sh/ruff 'refs/tags/0.15.19' 'refs/tags/0.16.6' 'refs/tags/0.17.0' 'refs/tags/0.17.6'
7f0436561d013b190b2a7ccad6f6ddda749102f9	refs/tags/0.15.19
22f65a2ab5052990503985c7c794de37598d531e	refs/tags/0.16.6
5b27c1ccfaa230fb195855f5cf3404a21e3379cd	refs/tags/0.17.0
a7ba68b4919e56b6af949a42b2da38fe4eec67a9	refs/tags/0.17.6
```

Each pin of the record's table names the commit of the ruff tag on its row.

### CPython's compile of `test_tabs.py`

`test_tabs.py` is the module of [the first probe](https://github.com/kalonji-tools/purba/issues/1144#issuecomment-7064632646): `x = 1`, `if x:`, ` \t \tpass`, `  \t\tpass`, then a test.

```
$ <python> -I -c "import sys,sysconfig; compile(open(sys.argv[1],'rb').read(), sys.argv[1], 'exec'); print(sys.version.split()[0], 'Py_GIL_DISABLED=%s' % sysconfig.get_config_var('Py_GIL_DISABLED'), 'compiles test_tabs.py')" test_tabs.py
3.12.15 Py_GIL_DISABLED=None compiles test_tabs.py
3.13.13 Py_GIL_DISABLED=0 compiles test_tabs.py
3.14.4 Py_GIL_DISABLED=0 compiles test_tabs.py
3.14.10 Py_GIL_DISABLED=1 compiles test_tabs.py
```

`<python>` is `uv run --no-project -p 3.12 python`, `-p 3.13` and `-p 3.14t`, and the path of CPython 3.14.4.

Assisted-by: Claude:claude-opus-5-5
