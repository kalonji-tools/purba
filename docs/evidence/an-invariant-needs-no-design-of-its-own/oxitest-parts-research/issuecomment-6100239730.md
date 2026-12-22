## Findings

oxitest split into 29 Rust modules and one large, flat Python package, and cost did not follow size. The pipeline and the Python fixture model drew the most defects in total. Among large parts, the worker protocol drew the most defects per line, and the large `inspect` TUI drew few. The seam was narrow going into Rust and concentrated coming out: two files still hold 89% of the Rust-to-Python calls. Several earlier line counts did not survive. `parallel` has 859 production lines, not 318, and `config` has 2,395, not 1,347. The cause is the line-split method, which this comment states. Most boundary moves happened in the first seven weeks. Later seam commits added fields to the wire but did not relocate code.

**Measured at** `kalonji-tools/oxitest` `main`, commit `731c2b3f76c708125eb4984d9725652208f5ae81` (2026-08-19), in a fresh clone. The history runs from 2026-05-11 to 2026-08-19: 2,134 commits, 314 `fix` commits, 1,317 issues, 901 pull requests. [A]

<details><summary>Commands: clone, HEAD, history size</summary>

```
$ git clone https://github.com/kalonji-tools/oxitest.git oxitest-clone
$ git log -1 --format='%H %cI %s' origin/main
731c2b3f76c708125eb4984d9725652208f5ae81 2026-08-19T23:26:25+02:00 docs: correct ADR-0019's worker.py row and add the uncovered state (#2176)
$ git log --oneline | wc -l                         # 2134
$ git log --reverse --format=%ad --date=short | head -1   # 2026-05-11
$ git log --format=%s | sed -E 's/^([a-zA-Z]+)(\([^)]*\))?!?:.*/\1/' | sort | uniq -c | sort -rn
    435 refactor / 377 docs / 371 feat / 314 fix / 229 test / 212 chore / 91 ci / 34 perf ...
$ gh issue list -R kalonji-tools/oxitest --state all --limit 3000 --json number,title,labels,closedAt,state,stateReason   # 1317
$ gh pr list -R kalonji-tools/oxitest --state all --limit 3000 --json number,createdAt,mergedAt,title,state            # 901
```
</details>

### How the Rust lines were split

The split uses a lexer and brace matching, not the "first `#[cfg(test)]` to end of file" rule. The lexer blanks comments, strings, raw strings and char literals first. A code line that starts with `#[cfg(test)]` opens a test item. The item ends at the first `;` at bracket depth 0, or at the `}` that closes its first `{`. A `#[cfg(test)] mod name;` (with or without `#[path]`) makes that whole file test code. Counts are physical lines, with blanks and comments included. [A]

The scan found 140 test items. `rg '#\[cfg\(test\)\]' src` finds 143 lines. The three extra lines are two comments and one item nested inside another test block. Every block ends on a `}` at the same indent as its attribute, or on a `;`. [A]

⚠️ **The method changes a module's count by up to 3.6 times** (`bridge`: 1,295 against 358). The first-to-EOF rule treats everything after the first test item as test code. Several files put a small test item near the top: a test-only `const` in `parallel/drain.rs` line 24, and a test-only `impl` in `bridge.rs` line 359. That rule then counts the rest of the file as test. The table in Q1 shows both columns. [A]

<details><summary>The splitter (<code>rsplit.py</code>), run as <code>python3 rsplit.py oxitest-clone rsplit.json</code></summary>

```python
"""Split oxitest's Rust lines into production and #[cfg(test)] lines.

Method: a lexer masks comments, string, raw-string and char literals.
Each code line whose text starts with `#[cfg(test)]` opens a test item.
Following attributes are skipped (a `#[path = "..."]` is recorded).
The item ends at the first `;` at bracket depth 0, or at the `}` that
closes its first depth-0 `{` (a `use` item always runs to its `;`).
A `mod name;` item makes the named file wholly test code.
Physical lines are counted (blank and comment lines included).
"""
import json
import os
import re
import sys
from collections import defaultdict

ROOT = sys.argv[1]
SRC = os.path.join(ROOT, "src")


def mask(text):
    """Return text with comments and literals replaced by spaces (newlines kept)."""
    out = list(text)
    i, n = 0, len(text)

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        c = text[i]
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "*":
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth += 1
                    j += 2
                elif text.startswith("*/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            blank(i, j)
            i = j
            continue
        if c.isalpha() or c == "_":
            j = i
            while j < n and (text[j].isalnum() or text[j] == "_"):
                j += 1
            ident = text[i:j]
            if ident in ("r", "br", "cr") and j < n and text[j] in '#"':
                k = j
                while k < n and text[k] == "#":
                    k += 1
                if k < n and text[k] == '"':
                    hashes = k - j
                    end = text.find('"' + "#" * hashes, k + 1)
                    end = n if end < 0 else end + 1 + hashes
                    blank(j, end)
                    i = end
                    continue
            if ident in ("b", "c") and j < n and text[j] in "\"'":
                i = j  # let the literal branch handle it
                continue
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            blank(i + 1, j)
            i = j + 1
            continue
        if c == "'":
            if i + 1 < n and text[i + 1] == "\\":
                j = text.find("'", i + 2)
                if text[i + 2] == "'":  # '\''
                    j = i + 3
                blank(i + 1, j)
                i = j + 1
                continue
            if i + 2 < n and text[i + 2] == "'":
                blank(i + 1, i + 2)
                i += 3
                continue
            i += 1  # lifetime
            continue
        i += 1
    return "".join(out)


def item_end(masked, start):
    """Return (end_index, is_mod_decl, mod_name, path_attr)."""
    n = len(masked)
    i = start
    path_attr = None
    raw_attrs = []
    # skip whitespace and attributes
    while True:
        while i < n and masked[i].isspace():
            i += 1
        if masked.startswith("#[", i):
            depth, j = 0, i + 1
            while j < n:
                if masked[j] == "[":
                    depth += 1
                elif masked[j] == "]":
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            raw_attrs.append((i, j + 1))
            i = j + 1
            continue
        break
    item_start = i
    head = masked[item_start:item_start + 200]
    is_use = re.match(r"(pub(\([^)]*\))?\s+)?use\b", head) is not None
    m = re.match(r"(pub(\([^)]*\))?\s+)?mod\s+(\w+)\s*;", head)
    depth = 0
    j = item_start
    while j < n:
        ch = masked[j]
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
            if depth == 0 and ch == "}" and not is_use:
                return j, None, raw_attrs, item_start
        elif ch == ";" and depth == 0:
            return j, (m.group(3) if m else None), raw_attrs, item_start
        j += 1
    return n - 1, None, raw_attrs, item_start


def lineno(text, idx):
    return text.count("\n", 0, idx)  # 0-based


files = []
for dp, _, fns in os.walk(SRC):
    for fn in fns:
        if fn.endswith(".rs"):
            files.append(os.path.join(dp, fn))
files.sort()

whole_test = set()
BLOCKS = []
test_lines = {}  # file -> set of 0-based line numbers
crossings_narrow = {}
crossings_broad = {}
first_cfg_eof = {}
masked_cache = {}
raw_text = {}

NARROW = re.compile(
    r"\.(call|call0|call1|call_method|call_method0|call_method1|getattr|setattr)\s*\(|"
    r"\bPyModule::import\b|\.import\s*\(|\bpy\.(run|eval)\s*\("
)
PYREF = re.compile(r"\bPython<|\bPython::(attach|with_gil)|\bPy<|\bBound<|\bFixtureSession\b|\bPyPluginReporter\b")
BROAD = re.compile(
    NARROW.pattern
    + r"|\.(extract|set_item|get_item|del_item|downcast\w*|cast\w*|hasattr|is_instance\w*|repr|str)\s*\("
    r"|\bPy(Dict|List|Tuple|String|Set|FrozenSet|Bytes|Int|Float|Bool)::\w+"
)

for f in files:
    text = open(f, encoding="utf-8").read()
    raw_text[f] = text
    m = mask(text)
    masked_cache[f] = m
    lines = m.split("\n")
    excluded = set()
    pos = 0
    offsets = []
    for ln in lines:
        offsets.append(pos)
        pos += len(ln) + 1
    first = None
    for idx, ln in enumerate(lines):
        if idx in excluded:
            continue
        if ln.strip().startswith("#[cfg(test)]"):
            if first is None:
                first = idx
            start = offsets[idx] + ln.index("#[cfg(test)]") + len("#[cfg(test)]")
            end, modname, attrs, item_start = item_end(m, start)
            BLOCKS.append((os.path.relpath(f, ROOT), idx + 1, lineno(m, end) + 1, text.split("\n")[lineno(m, end)].strip()[:60]))
            for k in range(idx, lineno(m, end) + 1):
                excluded.add(k)
            if modname:
                pth = None
                for a, b in attrs:
                    rawattr = text[a:b]
                    pm = re.match(r'#\[path\s*=\s*"([^"]+)"\]', rawattr)
                    if pm:
                        pth = pm.group(1)
                base = os.path.dirname(f)
                stem = os.path.basename(f)[:-3]
                if pth:
                    target = os.path.normpath(os.path.join(base, pth))
                else:
                    d = base if stem in ("mod", "lib") else os.path.join(base, stem)
                    cand = [os.path.join(d, modname + ".rs"), os.path.join(d, modname, "mod.rs")]
                    target = next((c for c in cand if os.path.exists(c)), cand[0])
                whole_test.add(target)
    test_lines[f] = excluded
    nlines = len(lines) if not text.endswith("\n") else len(lines) - 1
    first_cfg_eof[f] = (nlines - first) if first is not None else 0

# propagate wholly-test files: children of a wholly-test file are test too
changed = True
while changed:
    changed = False
    for f in files:
        if f in whole_test:
            continue
        for w in list(whole_test):
            stem_dir = w[:-3] if not w.endswith("mod.rs") else os.path.dirname(w)
            if w.endswith("mod.rs") and f.startswith(os.path.dirname(w) + os.sep):
                whole_test.add(f); changed = True; break
            if not w.endswith("mod.rs") and f.startswith(stem_dir + os.sep):
                whole_test.add(f); changed = True; break

# attribute files to top-level modules
OWNER_OVERRIDE = {
    "pipeline_tests.rs": "pipeline",
    "pipeline_phase_tests.rs": "pipeline",
    "pipeline_contract_tests.rs": "pipeline",
    "test_doubles.rs": "lib (crate root)",
    "lib.rs": "lib (crate root)",
}


def owner(f):
    rel = os.path.relpath(f, SRC)
    parts = rel.split(os.sep)
    if len(parts) == 1:
        return OWNER_OVERRIDE.get(parts[0], parts[0][:-3])
    return parts[0]


rows = defaultdict(lambda: dict(raw=0, test=0, prod=0, heur_test=0, narrow=0, broad=0, files=0))
perfile = []
for f in files:
    text = raw_text[f]
    nl = text.count("\n") + (0 if text.endswith("\n") else 1)
    if f in whole_test:
        t = nl
        excluded = set(range(nl))
    else:
        excluded = test_lines[f]
        t = len([k for k in excluded if k < nl])
    mlines = masked_cache[f].split("\n")
    nar = sum(len(NARROW.findall(mlines[k])) for k in range(nl) if k not in excluded)
    bro = sum(len(BROAD.findall(mlines[k])) for k in range(nl) if k not in excluded)
    pyref = sum(1 for k in range(nl) if k not in excluded and PYREF.search(mlines[k]))
    heur = nl if f in whole_test else first_cfg_eof[f]
    o = owner(f)
    r = rows[o]
    r["raw"] += nl; r["test"] += t; r["prod"] += nl - t; r["heur_test"] += heur
    r["narrow"] += nar; r["broad"] += bro; r["pyref"] = r.get("pyref", 0) + pyref; r["files"] += 1
    perfile.append(dict(file=os.path.relpath(f, ROOT), owner=o, raw=nl, test=t, prod=nl - t,
                        heur_prod=nl - heur, narrow=nar, broad=bro, pyref=pyref, whole_test=f in whole_test))

json.dump(dict(rows=rows, perfile=perfile, blocks=BLOCKS), open(sys.argv[2], "w"), indent=1)
tot = defaultdict(int)
print(f"{'module':22} {'files':>5} {'raw':>7} {'cfgtest':>7} {'prod':>7} {'heurprod':>8} {'narrow':>6} {'broad':>6}")
for o, r in sorted(rows.items(), key=lambda kv: -kv[1]["prod"]):
    print(f"{o:22} {r['files']:5} {r['raw']:7} {r['test']:7} {r['prod']:7} {r['raw']-r['heur_test']:8} {r['narrow']:6} {r['broad']:6}")
    for k, v in r.items():
        tot[k] += v
print(f"{'TOTAL':22} {tot['files']:5} {tot['raw']:7} {tot['test']:7} {tot['prod']:7} {tot['raw']-tot['heur_test']:8} {tot['narrow']:6} {tot['broad']:6}")
print("wholly-test files:", sorted(os.path.relpath(w, ROOT) for w in whole_test))
```
</details>

### 1. Which parts did oxitest divide into?

`src/lib.rs` declares 29 production modules and one test-only module (`test_doubles`). Three more test-only files belong to `pipeline`. Python has three packages: `oxitest`, `oxitest._bridge` and `oxitest._bridge._builtins`. The `_bridge` package holds 16,701 of the 18,657 Python lines in one flat directory, so the packages do not show the parts. The second Python table groups its 75 files by name, under a rule written out below. [A]

**Rust modules.** Production excludes every `#[cfg(test)]` item and the eight wholly-test files. The "first-to-EOF" column is the older method, shown for comparison only. `fix` commits are commits with a `fix:` subject that changed any file of the module, at the file's path at that time. [A]

| Rust module | files | raw lines | `#[cfg(test)]` lines | **production** | first-to-EOF production | fix commits | fix per 1k prod |
|---|--:|--:|--:|--:|--:|--:|--:|
| `pipeline` | 16 | 9,373 | 4,057 | **5,316** | 5,312 | 59 | 11.1 |
| `inspect` | 19 | 11,633 | 7,362 | **4,271** | 3,861 | 7 | 1.6 |
| `reporter` | 23 | 8,233 | 4,666 | **3,567** | 3,156 | 33 | 9.3 |
| `config` | 11 | 5,672 | 3,277 | **2,395** | 1,347 | 11 | 4.6 |
| `query` | 11 | 2,935 | 1,241 | **1,694** | 1,694 | 7 | 4.1 |
| `doctest` | 5 | 3,221 | 1,845 | **1,376** | 1,375 | 5 | 3.6 |
| `bridge` | 1 | 1,303 | 8 | **1,295** | 358 | 23 | 17.8 |
| `prescan` | 1 | 2,277 | 1,245 | **1,032** | 1,032 | 10 | 9.7 |
| `types` | 6 | 2,320 | 1,403 | **917** | 882 | 7 | 7.6 |
| `parallel` | 3 | 2,467 | 1,608 | **859** | 318 | 23 | 26.8 |
| `worker_result` | 4 | 1,926 | 1,283 | **643** | 643 | 8 | 12.4 |
| `filter` | 1 | 1,668 | 1,080 | **588** | 588 | 9 | 15.3 |
| `assert_rewriter` | 1 | 804 | 284 | **520** | 520 | 1 | 1.9 |
| `cache` | 6 | 1,465 | 948 | **517** | 297 | 4 | 7.7 |
| `worker_session` | 1 | 1,113 | 613 | **500** | 497 | 15 | 30.0 |
| `python_ast` | 1 | 972 | 475 | **497** | 414 | 5 | 10.1 |
| `strict` | 1 | 780 | 363 | **417** | 417 | 2 | 4.8 |
| `affected` | 1 | 546 | 226 | **320** | 320 | 4 | 12.5 |
| `collector` | 1 | 573 | 364 | **209** | 208 | 7 | 33.5 |
| `scheduler` | 1 | 310 | 169 | **141** | 140 | 3 | 21.3 |
| `retry` | 1 | 207 | 77 | **130** | 130 | 0 | 0.0 |
| `import_graph` | 1 | 340 | 223 | **117** | 117 | 2 | 17.1 |
| `bare_asserts` | 1 | 232 | 129 | **103** | 103 | 0 | 0.0 |
| `test_returns` | 1 | 208 | 114 | **94** | 94 | 0 | 0.0 |
| `lib.rs` + `test_doubles.rs` (crate root) | 2 | 97 | 5 | **92** | 36 | 6 | 65.2 |
| `module_defs` | 1 | 200 | 108 | **92** | 92 | 0 | 0.0 |
| `parallel_context` | 1 | 154 | 89 | **65** | 65 | 0 | 0.0 |
| `edit_distance` | 1 | 155 | 98 | **57** | 57 | 0 | 0.0 |
| `target` | 1 | 92 | 51 | **41** | 41 | 1 | 24.4 |
| `colors` | 1 | 29 | 0 | **29** | 29 | 1 | 34.5 |
| **total** | 125 | 61,305 | 33,411 | **27,894** | 24,143 | | |

Insta snapshot files add test lines outside the `.rs` files: `inspect` 20 files (456 lines), `reporter` 25 (262), `query` 9 (79). [A] `src/` is 54.5% test code by this method (33,411 of 61,305 lines). [A]

**Python packages.** [A]

| package | files | production lines |
|---|--:|--:|
| `oxitest` (`__init__`, `__main__`, `_exit_code`, `plugin`) | 4 | 732 |
| `oxitest._bridge` | 64 | 16,701 |
| `oxitest._bridge._builtins` | 7 | 1,224 |
| **total** | 75 | **18,657** |

**Python parts, grouped by file name.** The grouping is a judgment; the counts are measured. The mapping is in the collapsed block below. "Live-state lines" counts lines that match frame, traceback, namespace or `ContextVar` patterns; Q2 uses it. [A for the counts, judgment for the grouping]

| Python part (by file name) | files | production lines | fix commits | fix per 1k | churn | live-state lines (frame / traceback / namespace / ContextVar) |
|---|--:|--:|--:|--:|--:|---|
| fixture model | 19 | 6,222 | 57 | 9.2 | 16,244 | 0 / 0 / 6 / 11 |
| execution | 10 | 2,417 | 29 | 12.0 | 7,119 | 4 / 5 / 2 / 3 |
| collection | 8 | 2,207 | 21 | 9.5 | 4,875 | 0 / 3 / 35 / 0 |
| plugin API | 4 | 1,402 | 11 | 7.8 | 2,986 | 0 / 0 / 3 / 0 |
| built-in fixtures | 7 | 1,224 | 9 | 7.4 | 2,186 | 0 / 0 / 2 / 0 |
| shared errors | 3 | 1,026 | 13 | 12.7 | 1,604 | 0 / 0 / 0 / 0 |
| async | 4 | 790 | 6 | 7.6 | 1,160 | 0 / 0 / 0 / 5 |
| parallel worker | 1 | 613 | 15 | 24.5 | 1,215 | 0 / 0 / 0 / 0 |
| seam wire types | 1 | 545 | 4 | 7.3 | 853 | 0 / 0 / 0 / 0 |
| query | 2 | 525 | 2 | 3.8 | 1,773 | 0 / 0 / 0 / 0 |
| timeout | 1 | 446 | 8 | 17.9 | 680 | 0 / 0 / 0 / 0 |
| assertion helpers | 4 | 390 | 1 | 2.6 | 512 | 0 / 1 / 0 / 0 |
| public API | 4 | 311 | 3 | 9.6 | 559 | 0 / 0 / 0 / 0 |
| doctest | 1 | 180 | 2 | 11.1 | 436 | 0 / 0 / 7 / 0 |
| coverage | 1 | 142 | 0 | 0.0 | 164 | 0 / 0 / 0 / 0 |
| debugger | 1 | 101 | 0 | 0.0 | 129 | 0 / 5 / 0 / 0 |
| strict checks | 1 | 92 | 0 | 0.0 | 292 | 0 / 0 / 0 / 0 |
| assert rewriter | 1 | 24 | 0 | 0.0 | 370 | 0 / 0 / 0 / 0 |

The narrow glob `_fixture*.py` gives **4,441** lines, which reproduces the earlier figure. The wider fixture model adds the registrar, proxies, lifetimes and visibility files and gives 6,222. [A]

**Python test lines.** Most test files import only the public `oxitest` package: 1,013 import statements name `oxitest` alone. So imports do not trace most tests to a package. Test lines per Python package are therefore **[C]**. The table below maps `test_*.py` files to parts by a file-name rule instead. Each file counts once, under the first rule that matches. [A for the counts, judgment for the rule]

| Python test part (file-name rule) | test files | test lines |
|---|--:|--:|
| fixture model | 62 | 14,857 |
| collection | 24 | 7,194 |
| tooling scripts | 11 | 5,414 |
| execution | 22 | 5,149 |
| async | 10 | 3,683 |
| parallel worker | 20 | 3,574 |
| plugin API | 11 | 3,383 |
| doctest | 8 | 2,171 |
| public API / CLI | 7 | 2,134 |
| built-in fixtures | 4 | 1,500 |
| strict checks | 5 | 1,180 |
| query | 9 | 1,171 |
| cache | 5 | 1,060 |
| seam wire types | 2 | 958 |
| assert rewriter / assertion helpers | 7 | 832 |
| coverage | 2 | 367 |
| inspect TUI | 2 | 245 |
| affected | 1 | 154 |
| unmapped `test_*.py` | 3 | 434 |
| docs example tests (`python/tests/docs/`) | | 2,051 |
| test data projects (`data/`, `fixtures/`) | | 6,411 |
| support modules (not `test_*.py`) | | 912 |
| **total `python/tests/**/*.py`** | | **64,834** |

<details><summary>File-to-part mapping and the test file-name rule (from <code>measure.py</code>)</summary>

```python
PY_GROUP = {
    "fixture model": "_fixture_context _fixture_decorator _fixture_instantiator _fixture_registry "
    "_fixture_session _fixtures _fixture_type _fixture_validator _module_source_registrar "
    "_arrange_api _read_fixtures _lifetime _visibility _namespace_validation proxy proxy_ns "
    "_session_factory _builtin_context _test_identity "
    "conftest_loader fixtures _helper_namespace _helper_registry _helpers _read_helpers",  # last line: deleted files
    "async": "_async_backend _async_orchestrator _async_session_guard _async_fixture_handle",
    "execution": "executor _middleware _runners _diagnostics _diagnostic_collector _test_meta "
    "_test_kind _cwd_guard _streams _mark_registry marks",
    "collection": "importer _loader _module_identity _syspath parametrize _metadata _fn_metadata _mark_api _marks",
    "parallel worker": "worker",
    "seam wire types": "result",
    "assert rewriter": "_assert_error ast_rewriter",
    "assertion helpers": "_approx _raises _warns _importorskip",
    "strict checks": "_violation_checkers _allow_comment _ast_utils",
    "plugin API": "plugin plugin_loader _plugin_config _plugin_entry",
    "query": "query_bridge fixture_lister plugin_lister",
    "doctest": "_doctest_runner", "coverage": "_coverage", "debugger": "_debugger", "timeout": "_timeout",
    "affected": "import_graph",
    "shared errors": "_errors _boundary _paths _exceptions",
    "public API": "__init__ __main__ _exit_code",
}   # plus: anything under _bridge/_builtins/ -> "built-in fixtures"

LIVE = {  # production Python lines, comment lines skipped
    "frame": r"sys\._getframe|inspect\.currentframe|\bf_back\b|\bf_locals\b|\bf_globals\b|\btb_frame\b|inspect\.stack\(|FrameType",
    "traceback": r"__traceback__|\btb_next\b|\btraceback\.|TracebackType|with_traceback",
    "namespace": r"\bglobals\(\)|\bvars\(|__dict__|\bexec\(|sys\.modules|module_from_spec|spec_from_file_location",
    "contextvar": r"\bContextVar\b",
}

TEST_RULES = [  # matched against the file name after "test_"; first match wins
    ("tooling scripts", r"check_|dispose_finding|rollup_results"),
    ("doctest", r"doctest"),
    ("strict checks", r"strict|returns_none|declaration_refusals|alias_enforcement|builtin_shape_rule"),
    ("inspect TUI", r"inspect|graph_stability"),
    ("query", r"query|fixture_lister|tree|list_count|show_flags|autouse_entries|completions"),
    ("plugin API", r"plugin"),
    ("async", r"async|backend"),
    ("parallel worker", r"worker|parallel|process_tier|scheduling"),
    ("built-in fixtures", r"builtins|warncapture|capture|tempdir|patch"),
    ("assert rewriter / assertion helpers", r"assert|approx|raises|warns|importorskip|field_diffs"),
    ("coverage", r"coverage"), ("affected", r"affected"), ("cache", r"cache"),
    ("fixture model", r"fixture|arrange|lifetime|package_|module_source|proxy|provided_type|resolve_|teardown|testcontext|test_identity|namespace|visibility|b1_collection|ancestor_declaration|helper_retirement|union_annotation|shortcut_miss|session_middlewares"),
    ("collection", r"importer|loader|module_identity|syspath|parametrize|markers|module_marks|lazy_collection|collection|node_ids|wildcard|target|gitignore|fn_metadata|rootdir|test_kind"),
    ("seam wire types", r"bridge|result"),
    ("execution", r"executor|middleware|timeout|cwd_guard|exception_handlers|streams|diagnostic|errors|_tb|debug|exit|duration|locale|internal_frame|retry|unicode"),
    ("public API / CLI", r"public_api|cli_output|basic|flags|version|color|usage_error|post_review"),
]
```
</details>

**Earlier figures that disagree.** [A for this session's column; B for the earlier one]

| figure | earlier | this session | why |
|---|---|---|---|
| `parallel` production lines | 318 ([#10](https://github.com/kalonji-tools/purba/issues/10)) | **859** | first-to-EOF stops at a test `const` on `drain.rs` line 24 |
| `config` production lines | 1,347 (#10) | **2,395** | same cause, `config/mod.rs` line 9 |
| `inspect` production lines | 3,863 (#10) | **4,271** | same cause, mostly in `app.rs` and `overview.rs` |
| `worker_result` production lines | 1,924, "0% test" (#10) | **643** | `worker_result/tests.rs` (1,281 lines) is a `#[cfg(test)] mod tests;` file |
| `reporter` production lines | 3,199 (#10) | **3,567** | first-to-EOF cause, `reporter/mod.rs` and `format/diagnostic.rs` |
| `cache` production lines | 334 (#10) | **517** | first-to-EOF cause, `cache/mod.rs` |
| `types` production lines | 1,082 (#10) | **917** | `types/test_support.rs` is a test-only module |
| `src/` test share | 56% (#10) | **54.5%** | method |
| Rust production, total | 26,644 ([#6](https://github.com/kalonji-tools/purba/issues/6)) | **27,894** | method; [#4](https://github.com/kalonji-tools/purba/issues/4)'s brace count minus its whole-file tests gives 27,887 |
| Python production, total | 18,665 (#6) | **18,657** | small; #6 does not state its method |
| Rust-to-Python calls | 165 (#6 body) / 208 (#6 comment) | **202** call-shaped, **410** all object operations | method: masked comments and strings, production lines only |
| `bridge.rs` / `assert_rewriter.rs` calls | 118 / 67 (#6) | **124 / 56** | method; the 89% share holds |

The figures that agree: `pipeline` 5,316 against 5,312; `query` 1,694; `doctest` 1,376 against 1,375; `bridge.rs` 1,295 and `assert_rewriter.rs` 520, both equal to #4. The fixture glob gives 4,441, and the brief's "4 `#[pyfunction]`, no `#[pyclass]`" holds. [A]

### 2. Where did the Rust/Python seam sit?

oxitest had two seams, not one. The in-process seam is PyO3: Rust exposes four functions to Python, and Rust calls back into Python from seven files. The second seam is a process boundary: Rust spawns `python -m oxitest._bridge.worker` and reads one JSON line per test. That second seam has no PyO3 in it. [A]

**Python into Rust.** `src/lib.rs` declares 4 `#[pyfunction]`, 1 `#[pymodule]` and 0 `#[pyclass]`. Production Python calls three of them. `builtin_markers` has no production caller: only `test_marker_sync.py` and the `.pyi` stub name it. [A]

| Rust function | production Python callers |
|---|---|
| `run` | `oxitest/__init__.py` |
| `rewrite_asserts` | `_bridge/_loader.py` |
| `trace` | `_bridge/_runners.py`, `_diagnostics.py`, `_boundary.py`, `query_bridge.py` |
| `builtin_markers` | none (one test only) |

**Rust into Python, by file.** A "call-shaped crossing" is one match of `.call*(`, `.getattr(`, `.setattr(`, `.import(`, `PyModule::import`, `py.run(` or `py.eval(`. "All PyO3 object operations" adds `.extract(`, `.set_item(`, `.get_item(`, `.downcast*(`, `.cast*(`, `is_instance*`, `.repr(`, `.str(` and `PyDict::`/`PyList::`-style constructors. Matches are counted on production lines after comments and strings are blanked. [A]

| Rust file | part | call-shaped crossings | all PyO3 object operations | lines naming a Python handle |
|---|---|--:|--:|--:|
| `src/bridge.rs` | `bridge` | 124 | 222 | 54 |
| `src/assert_rewriter.rs` | `assert_rewriter` | 56 | 147 | 66 |
| `src/query/bridge.rs` | `query` | 13 | 21 | 11 |
| `src/reporter/plugin.rs` | `reporter` | 3 | 12 | 8 |
| `src/pipeline/mod.rs` | `pipeline` | 2 | 2 | 11 |
| `src/prescan.rs` | `prescan` | 2 | 2 | 1 |
| `src/reporter/bridge.rs` | `reporter` | 2 | 4 | 4 |
| `src/inspect/mod.rs` | `inspect` | 0 | 0 | 3 |
| `src/lib.rs` | `lib (crate root)` | 0 | 0 | 4 |
| `src/pipeline/collection.rs` | `pipeline` | 0 | 0 | 12 |
| `src/pipeline/execution.rs` | `pipeline` | 0 | 0 | 12 |
| `src/pipeline/helpers.rs` | `pipeline` | 0 | 0 | 8 |
| `src/pipeline/transitions/collected.rs` | `pipeline` | 0 | 0 | 4 |
| `src/pipeline/transitions/executed.rs` | `pipeline` | 0 | 0 | 2 |
| `src/pipeline/transitions/files_collected.rs` | `pipeline` | 0 | 0 | 1 |
| `src/pipeline/transitions/ready.rs` | `pipeline` | 0 | 0 | 2 |
| `src/pipeline/transitions/session_ready.rs` | `pipeline` | 0 | 0 | 3 |
| `src/query/fzf.rs` | `query` | 0 | 0 | 2 |
| `src/query/mod.rs` | `query` | 0 | 0 | 10 |
| `src/retry.rs` | `retry` | 0 | 0 | 2 |
| **total** | | **202** | **410** | |

`bridge.rs` and `assert_rewriter.rs` hold 180 of 202 call-shaped crossings (89.1%) and 369 of 410 operations (90.0%). Seven files cross at all. Code outside them makes no calls; `retry`, `inspect` and parts of `pipeline` and `query` only pass the session handle along. [A]

⚠️ **The assert rewriter crosses so often because it does not use the Rust parser.** It calls Python's own `ast.parse` and builds every new node through `ast.<Node>(...)` calls (`assert_rewriter.rs` line 507). `python_ast.rs` and `rustpython-parser` serve twelve other files, but not this one. So oxitest ran two Python parsers: `rustpython-parser` for prescan, strict checks, doctest and query, and CPython's `ast` for the rewriter. [A]

**Which Python modules Rust imports directly.** [A]

```
$ rg -n 'import\("' src --type rust
bridge.rs:       _errors, _session_factory, plugin_loader (x3), _async_backend, importer (x3),
                 _coverage (x2), _plugin_config, executor, _test_meta, _test_kind, _runners, json (x2), dataclasses
query/bridge.rs: fixture_lister, query_bridge (x4)
assert_rewriter.rs: ast (x2)      pipeline/mod.rs: sys      prescan.rs: sys
```

**Which parts held live Python state.** No Rust part holds a frame, a traceback or a namespace. Rust receives frames as copies: `bridge.rs` lines 83–95 extract the Python `Frame` dataclass from `result.py` into a Rust `RawFrame`. Frame filtering itself moved from Rust to Python in PR #588 (Q5). [A]

| part | live Python state it holds | evidence |
|---|---|---|
| Rust `bridge` | the Python `FixtureSession` object, as `Py<PyAny>` | `bridge.rs:115` `pub struct FixtureSession(Py<PyAny>)` [A] |
| Rust `pipeline` | owns that session handle across phases; holds a coverage handle | `pipeline/mod.rs:42–61`, `pipeline/mod.rs:824` [A] |
| Rust `reporter` | Python plugin reporter objects, called on every test | `reporter/plugin.rs:8–9` `obj: Py<PyAny>` [A] |
| Rust `assert_rewriter` | a live Python AST tree, for the length of one call | `assert_rewriter.rs:507` [A] |
| Rust `query`, `retry`, `inspect` | borrow the session handle only | `query/mod.rs`, `retry.rs:28` [A] |
| Python collection | module namespaces: `spec_from_file_location`, `sys.modules` (35 lines) | live-state column, Q1 [A] |
| Python execution | frames and tracebacks (4 + 5 lines); `ContextVar` (3) | live-state column, Q1 [A] |
| Python fixture model | `ContextVar` state (11 lines), namespaces (6) | live-state column, Q1 [A] |
| Python debugger, doctest | tracebacks (5); doctest globals (7) | live-state column, Q1 [A] |

### 3. Which parts drew the most defects, rewrites and reverts?

The pipeline and the Python fixture model lead in commits, `fix` commits and cited defect issues. In churn the pipeline leads and `inspect` is second. Among parts with at least 500 production lines, the worker protocol leads per line. `worker_session` has 30 fixes per 1,000 production lines, `parallel` 26.8 and `worker.py` 24.5. The fixture model has 9.2 and `inspect` has 1.6. Small files give unstable ratios, so read the per-line column for the large parts only. [A]

**Rules.** A commit counts for a part when it changed a product file of that part (`src/**` or `python/oxitest/**`). A commit can count for several parts. A **defect issue** is an issue with the `bug` label: 226 issues, 224 closed. A defect issue maps to a part when a commit that changed that part cites `#N` in its subject. 106 of 226 map this way; **120 cannot be placed on a path [C]**. Churn is lines added plus lines deleted over the whole history, including test blocks. A `src/X` row covers every path the module had; for Python parts, raw lines equal production lines. [A]

| path | commits | `fix` | `refactor` | bug issues cited | churn (+/−) | churn ÷ raw lines |
|---|--:|--:|--:|--:|--:|--:|
| `src/pipeline` | 276 | 59 | 115 | 33 | 36,805 | 3.9× |
| Python: fixture model | 243 | 57 | 76 | 34 | 16,244 | 2.6× |
| `src/reporter` | 192 | 33 | 86 | 13 | 18,774 | 2.3× |
| Python: execution | 161 | 29 | 70 | 18 | 7,119 | 2.9× |
| `src/bridge` | 124 | 23 | 41 | 14 | 2,953 | 2.3× |
| `src/parallel` | 103 | 23 | 44 | 11 | 7,059 | 2.9× |
| Python: collection | 115 | 21 | 45 | 13 | 4,875 | 2.2× |
| Python: parallel worker | 49 | 15 | 9 | 7 | 1,215 | 2.0× |
| `src/worker_session` | 40 | 15 | 14 | 9 | 1,911 | 1.7× |
| Python: shared errors | 44 | 13 | 6 | 10 | 1,604 | 1.6× |
| `src/config` | 124 | 11 | 39 | 8 | 16,916 | 3.0× |
| Python: plugin API | 64 | 11 | 22 | 10 | 2,986 | 2.1× |
| `src/prescan` | 35 | 10 | 15 | 6 | 3,915 | 1.7× |
| Python: built-in fixtures | 52 | 9 | 17 | 4 | 2,186 | 1.8× |
| `src/filter` | 50 | 9 | 24 | 3 | 2,948 | 1.8× |
| `src/worker_result` | 63 | 8 | 29 | 4 | 5,028 | 2.6× |
| Python: timeout | 26 | 8 | 10 | 3 | 680 | 1.5× |
| `src/types` | 79 | 7 | 45 | 6 | 10,878 | 4.7× |
| `src/inspect` | 52 | 7 | 14 | 5 | 22,537 | 1.9× |
| `src/query` | 48 | 7 | 15 | 3 | 4,758 | 1.6× |
| `src/collector` | 46 | 7 | 10 | 5 | 1,591 | 2.8× |
| `src/lib.rs` + `test_doubles.rs` (crate root) | 67 | 6 | 21 | 3 | 2,089 | 21.5× |
| Python: async | 37 | 6 | 13 | 4 | 1,160 | 1.5× |
| `src/python_ast` | 24 | 5 | 8 | 3 | 4,318 | 4.4× |
| `src/doctest` | 20 | 5 | 7 | 4 | 4,245 | 1.3× |
| Python: seam wire types | 47 | 4 | 13 | 2 | 853 | 1.6× |
| `src/cache` | 46 | 4 | 22 | 3 | 5,429 | 3.7× |
| `src/affected` | 15 | 4 | 5 | 1 | 930 | 1.7× |
| Python: public API | 52 | 3 | 10 | 4 | 559 | 1.8× |
| `src/scheduler` | 20 | 3 | 11 | 1 | 532 | 1.7× |
| Python: query | 35 | 2 | 12 | 3 | 1,773 | 3.4× |
| `src/strict` | 23 | 2 | 9 | 2 | 1,172 | 1.5× |
| Python: doctest | 12 | 2 | 6 | 2 | 436 | 2.4× |
| `src/import_graph` | 7 | 2 | 2 | 1 | 532 | 1.6× |
| Python: assertion helpers | 15 | 1 | 6 | 1 | 512 | 1.3× |
| `src/colors` | 7 | 1 | 3 | 0 | 56 | 1.9× |
| `src/assert_rewriter` | 5 | 1 | 1 | 1 | 810 | 1.0× |
| `src/target` | 1 | 1 | 0 | 1 | 92 | 1.0× |
| `src/retry` | 15 | 0 | 9 | 0 | 307 | 1.5× |
| Python: strict checks | 11 | 0 | 5 | 0 | 292 | 3.2× |
| Python: debugger | 10 | 0 | 2 | 0 | 129 | 1.3× |
| Python: coverage | 9 | 0 | 3 | 0 | 164 | 1.2× |
| `src/marker.rs` (deleted) | 9 | 0 | 2 | 0 | 578 | — |
| Python: assert rewriter | 6 | 0 | 2 | 0 | 370 | 15.4× |
| `src/parallel_context` | 4 | 0 | 2 | 0 | 236 | 1.5× |
| `src/edit_distance` | 4 | 0 | 1 | 0 | 163 | 1.1× |
| `src/bare_asserts` | 4 | 0 | 3 | 0 | 598 | 2.6× |
| Python: affected | 4 | 0 | 2 | 0 | 224 | — |
| `src/test_returns` | 1 | 0 | 0 | 1 | 208 | 1.0× |
| `src/module_defs` | 1 | 0 | 0 | 0 | 200 | 1.0× |

The `bug` label's `area:` labels split them by language, not by part: `rust-core` 72, `python-bridge` 70, `docs` 79, `testing` 32, `ci` 25, `tooling` 20, `cli` 11. An issue can carry several. [A]

**The two seams compared.** The process seam is `worker_session`, `worker_result`, `parallel`, `parallel_context`, `scheduler`, `worker.py` and `result.py`. It has 3,366 production lines and 46 `fix` commits (13.7 per 1,000). The in-process seam is `bridge.rs`, `lib.rs`, `query/bridge.rs`, `reporter/bridge.rs` and `reporter/plugin.rs`. It has 1,623 Rust lines and 28 `fix` commits (17.3 per 1,000). `result.py` serves both seams and is counted in the first. [A]

**Reverts do not discriminate between parts.** The history holds one `git revert`, of a test commit (`33e12498`, 2026-05-22). Two more `fix:` commits revert an `__all__` export and a `Cargo.lock`. [A]

**Rewrites.** Two parts were redesigned on record more than once. [A]

- **The fixture model.** ADR-0009 "fixture system redesign" has 35 commits. The next-busiest ADR has 8. ADR-0002 "unified fixture backend" (PR #1125) came before it. Nine `test_fixtures_redesign_slice*.py` files and one `test_fixtures_redesign_async.py` remain.
- **The pipeline's internal shape.** Trait seams came in PR #275 (2026-05-21) and PR #476 (2026-05-25). They left again in PR #767 (2026-06-06) and PR #1043 (2026-06-26). A typestate came in PR #771 (2026-06-06), and PR #1043 replaced it with a runtime enum 20 days later. The pipeline lived in `lib.rs` until PR #185. That likely explains why `lib.rs` churned 21.5 times its current size.

<details><summary>Commands for Q3</summary>

```
# per-path commit types, churn and issue citations (measure.py)
$ git log -M --numstat --format='@@%H%x1f%s%x1f%b%x1e'
#   type = conventional prefix of the subject; revert = subject starts "Revert" or body has "This reverts commit"
#   issue refs = every #N in the subject; bug = issues whose labels include "bug"
$ git log --format='%h %ad %s' --date=short -i --grep='revert'
$ for f in docs/adr/*.md; do echo "$(git log --format=%h -- $f | wc -l) $f"; done | sort -rn | head -3
35 docs/adr/0009-fixture-system-redesign.md
8 docs/adr/0006-async-organizational-strategy.md
8 docs/adr/0005-immutable-by-default-interfaces.md
# seams compared
$ git log --format=%s -- <path set> | grep -c -E '^fix(\(|!|:)'      # process 46, in-process 28
```
</details>

### 4. Which parts sat outside the eight-item skeleton, and what did each cost?

The eight items in [#10](https://github.com/kalonji-tools/purba/issues/10) are collection, execution, the fixture model, the assert rewriter, the seam, outcome reporting, parallel execution and async. Sixteen parts of oxitest fall outside them. Together they hold 12,878 Rust and 4,502 Python production lines. `inspect` and configuration are the largest by lines. The plugin API cites the most defect issues (10). Timeout has the most fixes per line: 8 fixes in 446 lines. [A for the counts; the mapping of paths to parts is a judgment]

Costs use the same rules as Q3, over a fixed path set per part. The set includes deleted paths, such as `src/marker.rs` or `_bridge/plugin_lister.py`. Python test lines come from the file-name rule in Q1. A dash means that rule separates no tests for the part. [A]

| part outside the eight | Rust prod | Rust test | Python prod | Python test | commits | `fix` | `refactor` | bug issues |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| configuration (`src/config`) | 2,395 | 3,277 | 0 | — | 124 | 11 | 39 | 8 |
| `inspect` TUI | 4,271 | 7,362 | 0 | 245 | 52 | 7 | 14 | 5 |
| query language (`src/query`, `query_bridge`, `fixture_lister`) | 1,694 | 1,241 | 525 | 1,171 | 79 | 9 | 26 | 5 |
| test filter (`src/filter.rs`, deleted `marker.rs`) | 588 | 1,080 | 0 | — | 55 | 9 | 25 | 3 |
| doctest (`src/doctest`, `_doctest_runner`) | 1,376 | 1,845 | 180 | 2,171 | 31 | 7 | 13 | 6 |
| strict checks (`strict`, `bare_asserts`, `module_defs`, `test_returns`, `_violation_checkers`) | 706 | 714 | 92 | 1,180 | 36 | 2 | 17 | 2 |
| machine-readable reporters (`junit.rs`, `json.rs`, `ci.rs`) | 689 | 1,089 | 0 | — | 61 | 7 | 33 | 5 |
| cache (timings, `--lf`/`--ff` store) | 517 | 948 | 0 | 1,060 | 46 | 4 | 22 | 3 |
| affected (`affected`, `import_graph`) | 437 | 449 | 0 | 154 | 22 | 6 | 8 | 2 |
| retry | 130 | 77 | 0 | — | 15 | 0 | 9 | 0 |
| plugin API (`plugin.py`, `plugin_loader`, `_plugin_config`, `_plugin_entry`, `reporter/plugin.rs`) | 75 | 0 | 1,402 | 3,383 | 73 | 11 | 28 | 10 |
| built-in fixtures (`_builtins/`) | 0 | 0 | 1,224 | 1,500 | 52 | 9 | 17 | 4 |
| assertion helpers (`approx`, `raises`, `warns`, `importorskip`) | 0 | 0 | 390 | — | 15 | 1 | 6 | 1 |
| timeout (`_timeout.py`) | 0 | 0 | 446 | — | 26 | 8 | 10 | 3 |
| coverage integration (`_coverage.py`) | 0 | 0 | 142 | 367 | 9 | 0 | 3 | 0 |
| debugger (`_debugger.py`) | 0 | 0 | 101 | — | 10 | 0 | 2 | 0 |

For comparison, the eight skeleton items over the same rules: [A for counts; judgment for path sets]

| skeleton item | Rust prod | Python prod | commits | `fix` | bug issues |
|---|--:|--:|--:|--:|--:|
| execution (`pipeline`, `worker_session`, `worker_result`, `types`, Python execution files) | 7,376 | 2,417 | 518 | 100 | 58 |
| fixture model | 0 | 6,222 | 243 | 57 | 34 |
| collection (`collector`, `prescan`, `python_ast`, `target`, Python collection files) | 1,779 | 2,207 | 201 | 39 | 24 |
| parallel (`parallel`, `parallel_context`, `scheduler`, `worker.py`) | 1,065 | 613 | 153 | 37 | 17 |
| outcome reporting (all of `src/reporter`, `colors`, `edit_distance`) | 3,653 | 0 | 199 | 34 | 13 |
| Rust/Python seam (`bridge.rs`, `lib.rs`, `result.py`) | 1,387 | 545 | 189 | 30 | 17 |
| async | 0 | 790 | 37 | 6 | 4 |
| assert rewriter (`assert_rewriter.rs`, `_assert_error.py`, deleted `ast_rewriter.py`) | 520 | 24 | 11 | 1 | 1 |

⚠️ The query language and static prescan are one design, per [#10](https://github.com/kalonji-tools/purba/issues/10). In this table prescan sits under collection, so the query row understates that design's cost. [A for the placement; the coupling is [B]]

<details><summary>Command for Q4 (<code>q4.py</code>, abridged)</summary>

```
# for each part: its current and deleted paths as git pathspecs
$ git log --format=%s -- <paths>          # commits; fix = subjects matching ^fix(\(...\))?!?:
# bug issues = bug-labelled issue numbers cited as #N in those subjects
# lines = rsplit.json per-file prod/test for src paths; wc -l for python/oxitest paths
```
</details>

### 5. ⚠️ Which boundaries moved, and in which pull requests?

Twenty-one moves are recorded below. Fourteen fall between 2026-05-16 and 2026-06-09, and seventeen by 2026-06-29. Four Python-to-Rust moves sit in one two-day window, under the roadmap issue #661 "Rust AST opportunities". One move ran the other way: frame filtering left Rust for Python. After June, the moves remove a concept (helpers, conftest loading) or grow one (doctest coverage). Later seam commits change what crosses the wire, not where code lives. [A]

The pull request comes from GitHub's commit-to-PR link where it exists. Otherwise it comes from an identical commit headline inside a PR merged that day. `#N` in a commit subject is an issue, not a pull request. [A]

| date | move | commit | PR | method |
|---|---|---|---|---|
| 2026-05-16 | `WorkerResult` leaves the pipeline for `src/worker_result.rs` | `59fd7211` | #106 | headline |
| 2026-05-19 | the pipeline leaves `lib.rs` for `src/pipeline.rs` | `8427334a` | #185 | headline |
| 2026-05-27 | worker subprocess plumbing leaves `parallel` for `src/worker_session.rs` | `2abe098c` | #527 | headline |
| 2026-05-29 | **Rust → Python:** frame filtering leaves the Rust reporter | `02475cfa` | #588 | headline |
| 2026-05-31 | **Python → Rust:** import graph (`import_graph.py` → `src/import_graph.rs`) | `5e75a5c3` | #650 | headline |
| 2026-05-31 | **Python → Rust:** bare-assert detection (`_ast_utils.py`, `importer.py` → `src/bare_asserts.rs`) | `9738e131` | #651 | headline |
| 2026-05-31 | shared `python_ast` module is cut from the Rust analyzers | `0dad7229` | #658 | headline |
| 2026-06-01 | **Python → Rust:** the assert rewriter; the Python rewriter is deleted | `1a7cd670`, `d80958b5` | #663 | headline |
| 2026-06-02 | the leftover `ast_rewriter.py` is renamed `_assert_error.py` (now 24 lines) | `ed2784bc` | #669 | headline |
| 2026-06-02 | `plugin_lister.py` folds into the unified `query` system | `45d1fc15` | #684 | headline |
| 2026-06-05 | `-k`/`-m` selection and `src/marker.rs` give way to the query DSL (issue #719) | `41ccb527` | #732 | headline |
| 2026-06-06 | `colors.rs` leaves `reporter` for the crate root, shared with `query` | `d0d3e8f8` | #748 | headline |
| 2026-06-06 | query and reporter functions leave Python's `FixtureSession` | — | #763 | PR title |
| 2026-06-09 | `prescan` is cut from `python_ast`; `compute_optimal_workers` moves from `parallel` to `config` | `4856731b`, `d3d43ad4` | #847 | headline prefix |
| 2026-06-26 | pipeline typestate becomes a runtime enum; `ExecutionHarness` trait removed (issues #1040, #1042) | `2e33275d`, `2719bf0a` | #1043 | headline prefix |
| 2026-06-28 | `fixture_names` becomes `fixture_deps` across the seam (issues #1110, #1111) | `b38557af` | #1125 | headline prefix |
| 2026-06-29 | the name `inspect` passes from a `query` flag (now `--detail`) to a new TUI module | `15e45681`, `165d17b9` | #1128 | API link |
| 2026-07-23 | `doctest.rs` becomes `doctest/` with a coverage rule (issue #1602) | `8930b504` | #1610 | API link |
| 2026-08-01 | helpers removed from the fixture model and `inspect` (issue #1788) | `72cc9a13` | #1801 | API link |
| 2026-08-03 | async session cleanup moves to the process boundary (issue #1777) | `16593dd9` | #1872 | API link |
| 2026-08-10 | `conftest.py` fixture loading retired; conftest becomes "declaration" (issue #1720) | `f05e6d90`, `7383dd39`, `fcc35eaa` | #2031 | API link |

The fixture model was also split inside Python in June: PR #528 (async extraction), #743 (monolith split), #762 (`_fixture_context.py`), #769 (`_fixtures.py`). These moved code between fixture files, not between parts. [A, from PR titles]

**What never moved.** No fixture instantiation code ever lived in Rust. The only `src/**` paths in history with "fixture" in the name are `inspect` detail views and snapshots. The Rust functions named for fixtures only list or draw them: `query/bridge.rs`, `query/mod.rs`, `inspect/graph/builder.rs`. [A] The search for Python↔Rust moves used commit subjects. A move whose subject names neither language would be missed, so completeness is **[C]**.

<details><summary>Commands for Q5</summary>

```
$ git log --diff-filter=R --summary --format='@@ %h %ad %s' --date=short -M -- src python/oxitest
$ git log --diff-filter=A --format='%h %ad %s' --date=short -- <path> | tail -1     # first add
$ git log --diff-filter=D --format='%h %ad %s' --date=short -- <path> | head -1     # deletion
$ git log --format='%h %ad %s' --date=short | grep -i -E '(rust|python)' | grep -i -E 'move|replace|port\b|rewrite|delete|wire|from python|to rust|pure'
$ gh api repos/kalonji-tools/oxitest/commits/<full sha>/pulls --jq '.[].number'     # API link
$ gh pr view <n> -R kalonji-tools/oxitest --json commits --jq '.commits[].messageHeadline'   # headline match
$ git log --format= --name-only | grep '^src' | grep -i fixture | sort -u    # only inspect/query detail files and snapshots
```
</details>

### What this means for purba's parts — interpretation, not a finding

- **Name the worker protocol as its own part.** oxitest split it across `parallel`, `worker_session`, `worker_result`, `scheduler`, `worker.py` and `result.py`. Together they drew 46 fixes. It is a seam of its own, with a wire format, and it needs one owner.
- **Give the fixture model one part and one home language.** It is the largest Python part and the most redesigned part. It draws as many defects as the pipeline. Its boundary moved inside Python many times, but never across the seam.
- **Decide the assert rewriter's parser with the parser question.** Its high crossing count comes from building CPython AST nodes from Rust. Its defect count is low. The parser choice in #26 decides whether purba runs one parser or two.
- **Fix the orchestration shape early.** The pipeline drew the most commits and churn. Its internal shape changed three times in five weeks: traits, then typestate, then an enum.
- **Do not size parts by lines.** `inspect` is 4,271 lines with 7 fixes. `parallel` is 859 lines with 23. Lines measure what was built, not what was hard.
- **State the line-split method in every future size claim.** The same tree gave 318 and 859 for one module.

Assisted-by: Claude:claude-opus-5-5
