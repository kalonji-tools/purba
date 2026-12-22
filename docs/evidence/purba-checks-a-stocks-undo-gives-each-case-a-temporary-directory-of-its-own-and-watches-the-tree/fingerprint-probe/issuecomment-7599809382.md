## Probe of `b003f0d2`: what each fingerprint of the prototype returns

Run from a checkout of purba, with `b003f0d2` fetched. The script prints the first return of each `def fingerprint` under `prototypes/1015-form/`.

```bash
#!/usr/bin/env bash
# What each fingerprint of the prototype at b003f0d2 returns: the first return of each `def fingerprint`.
set -euo pipefail
rev=b003f0d2
git grep -n "def fingerprint" "$rev" -- prototypes/1015-form/ | while IFS=: read -r _ file line _; do
  echo "== $file:$line"
  git show "$rev:$file" | sed -n "$((line + 1)),$((line + 4))p" | grep -m2 -E "return|sha256|\.\.\." || true
done
echo "== the helper dumped() of probes-1437/library.py"
git show "$rev:prototypes/1015-form/probes-1437/library.py" | sed -n '25,28p'
```

```text
$ bash probe-fingerprints.sh   # exit 0
== prototypes/1015-form/benchmark/flaskr-blog/form-2/flaskr_fixtures.py:44
        return hashlib.sha256(Path(value.config["DATABASE"]).read_bytes()).hexdigest()
== prototypes/1015-form/benchmark/flaskr-blog/form/test_blog.py:39
        return value.read_bytes()
== prototypes/1015-form/cases.py:295
def use(factory: Case[T], /) -> T: ...
== prototypes/1015-form/probes-1429/test_refused.py:24
        return hashlib.sha256(str(sorted(value.rglob("*"))).encode()).hexdigest()
== prototypes/1015-form/probes-1437/library.py:54
        return dumped(value)
== prototypes/1015-form/probes-1437/library.py:70
        return dumped(value)
== prototypes/1015-form/probes-1437/library.py:86
        return hashlib.sha256(value.read_bytes()).hexdigest()
== prototypes/1015-form/probes-1437/library.py:113
        return dumped(value)
== prototypes/1015-form/probes/test_stock_fingerprint.py:25
        h = hashlib.sha256()
== prototypes/1015-form/probes/test_stock_in_a_fixture.py:21
        h = hashlib.sha256()
== prototypes/1015-form/probes/test_tree.py:80
        return hashlib.sha256(rows.read_bytes()).hexdigest() if rows.exists() else None
== prototypes/1015-form/rating-1430/benchmark/form-nest/tests/test_unix.py:33
        return sorted((str(p), p.lstat().st_mode) for p in value.rglob("*"))
== prototypes/1015-form/rating-1430/benchmark/form-tune/tests/test_unix.py:33
        return sorted((str(p), p.lstat().st_mode) for p in value.rglob("*"))
== prototypes/1015-form/rating-1438/benchmark/form/tests/test_dbm_backend.py:43
            return None
            return {key: db[key] for key in db.keys()}
== the helper dumped() of probes-1437/library.py
def dumped(path: Path) -> str:
    """The rows, not the bytes: a commit changes SQLite's file header even when it changes no row."""
    with sqlite3.connect(path) as db:
        return hashlib.sha256("\n".join(db.iterdump()).encode()).hexdigest()
```

Of the 14 hits, `cases.py:295` is the stub of the base `Fingerprints`. Of the other 13:

| what it returns | count | where |
|---|--:|---|
| a sha256 hash | 9 | `flaskr_fixtures.py:44`, `test_refused.py:24`, `library.py:54`, `:70`, `:86`, `:113` (`:54`, `:70` and `:113` through `dumped()`), `test_stock_fingerprint.py:25`, `test_stock_in_a_fixture.py:21`, `test_tree.py:80` |
| the bytes of a file | 1 | `test_blog.py:39` |
| a sorted list | 2 | the two `test_unix.py:33` |
| a dict | 1 | `test_dbm_backend.py:43` |

The two `h = hashlib.sha256()` lines start a hash that each function returns as `h.hexdigest()`, at [`test_stock_fingerprint.py` L31](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/probes/test_stock_fingerprint.py#L31) and [`test_stock_in_a_fixture.py` L27](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/probes/test_stock_in_a_fixture.py#L27).

`git grep -n -E 'Samples|Checkpoints|Fingerprints|fingerprint' a8e13661 -- docs/decisions CONTEXT.md` prints nothing, and exits 1: no record on `main` at `a8e13661`, and no word of `CONTEXT.md`, names the bases of a stock or a fingerprint.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
