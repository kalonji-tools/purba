## State of the grilling

The grilling agreed on a candidate. [How do raters who know nothing of the design score a refusal of a check that reads only an input that no act can change, beside a run that lets it pass?](https://github.com/kalonji-tools/purba/issues/1636) rates it blind, and blocks this issue. The person decides this issue after that rating.

### The candidate

- **A check that reads only inputs of its test, where each input holds a value that no act can change, is refused as `[immutable-input]`.** Such a value is a `str`, a number, a `bool`, `bytes`, `None`, or a tuple whose items are such values, at any depth.
- **purba judges the value that each input holds at the reading, as the case runs.** An input that a fixture builds counts, as an input that a case gives does.
- **A builtin that the check calls is no read, except `open`.** `eval`, `globals` and `vars` also read more than their arguments, and stay no read.
- **A name that the test binds again is no input at the reading.**
- **The line:** `[immutable-input] line 9 reads decl, a str that no act can change; read what the act made`, in the practice tier.

### Options that the grilling weighed

| question | picked | not picked |
|---|---|---|
| the rule | the form's rule, rated beside `main` | a fork that reads each such expectation before the act too, and refuses a reading that the act did not move; both rules; neither rule, as `main` has it |
| a tuple | a tuple whose items are such values, at any depth | any tuple, as the form has it |
| the tier | practice | outcome |
| where purba looks | the value that each input holds at the reading | a literal that a case gives, before the run, as the form has it |
| a builtin in the check | no read, except `open` | every builtin is no read, as the form's runner has it; a builtin is a read, so the check passes |
| the second port | click's `test_unnormalized_explicit_name_deprecated` | click's `test_option_explicit_name_keeps_its_case`, whose act has two paths |
| the seeds | a warning that names `casefold()`, an explicit name in lower case, and the original's last line | the two seeds in click's code alone |
| the first criterion | 9, the verdict meant | 8, what the line tells |

**The grilling dropped the fork, because it refuses a right test.** A test that expects `Overdrawn` from `account.withdraw(500)` and then checks `account.balance == 100` reads a balance that the act did not move. A weak test that sorts a list that is already sorted reads a list that the act did not move too. The fork cannot tell the two apart.

### The rating

- **Ports:** loguru's `test_add_option_format.py`, and click's `test_unnormalized_explicit_name_deprecated` ([`tests/test_deprecations.py` L202-L217](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_deprecations.py#L202-L217), `656c391b`).
- **Seeds:** click's warning names `casefold()`; click lower cases an explicit name; the rater adds the original's last line to each port.
- **Criterion 9 is first, on seeds 1 and 2.** Criterion 8 scores seed 3, and "main" gets no score on it.

### The scan

A script of `ast` alone read the test files of five suites. It never imported or ran their code. A count answers only its own matcher.

**The matcher:** an assert in a `def test*` is a hit when each name that it reads is a parameter of its test, and no name is `self`. A loose hit leaves out each builtin that neither the test nor the module binds. The script then reads what each parameter holds, from `@pytest.mark.parametrize`, a fixture's `return`, or pytest's own fixtures.

| suite | commit | tests | asserts | hits | loose hits | hits that hold such a value, not bound again |
|---|---|---|---|---|---|---|
| click | `656c391b` | 641 | 1,529 | 9 | 19 | 2 |
| flask | `2c1b30d0` | 389 | 984 | 162 | 164 | 0 |
| freezegun | `92d61b3f` | 132 | 314 | 3 | 3 | 3 |
| loguru | `28349be3` | 720 | 888 | 152 | 157 | 0 |
| more-itertools | `a54fa18c` | 775 | 2 | 0 | 0 | 0 |

The five hits:

- **click, [`tests/test_deprecations.py` L217](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_deprecations.py#L202-L217):** `assert decl.lower() == expect`. Each case gives `decl` and `expect` a `str`. The line checks the table against `str.lower`, and never click. The test is legal in purba as it is written.
- **click, [`tests/test_arguments.py` L252](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_arguments.py#L242-L252):** the same line. The act of its test has two paths: `if not decl.isidentifier(): … return`.
- **freezegun, [`tests/test_class_decorator.py` L42, L49 and L56](https://github.com/spulec/freezegun/blob/92d61b3f5c31942a1039713574487bdcfcdbbfff/tests/test_class_decorator.py#L38-L56):** `assert func in ("a", "b")`. The value passes through the wrapper of `@freeze_time`, which is the code under test. purba refuses that decorator.

The loose hits that hold such a value are in three more tests of click. Each assert sits before the act, as `assert isinstance(envvar_name, str)` at [`tests/test_options.py` L658](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_options.py#L657-L659) does, or under an `if`. None of them is an expectation in purba.

Each hit that reads a fixture reads one that returns an object, such as loguru's `writer` or flask's `client`. So the scan found no hit of an input that a fixture builds.

<details><summary><code>scan.py</code>, run as <code>python -I scan.py &lt;the folder of the five clones&gt; hits.json</code> on CPython 3.12.15</summary>

```python
"""Static AST scan: asserts in test functions that read only the test's own parameters.

Usage: python -I scan.py <src_root> <out_json>
Parses with `ast` only; never imports or runs the scanned code.
"""

import ast
import builtins
import json
import os
import sys

BUILTINS = set(dir(builtins))
PYTEST_BUILTIN_FIXTURES = {
    "tmp_path", "tmp_path_factory", "tmpdir", "tmpdir_factory", "capsys", "capsysbinary",
    "capfd", "capfdbinary", "caplog", "monkeypatch", "request", "pytestconfig",
    "record_property", "record_xml_attribute", "record_testsuite_property", "recwarn",
    "cache", "doctest_namespace", "testdir", "pytester", "subtests",
}
SUITES = ["click", "flask", "freezegun", "loguru", "more-itertools"]


def is_immutable(v):
    if v is None or isinstance(v, (str, bytes, bool, int, float)):
        return True
    if isinstance(v, tuple):
        return all(is_immutable(i) for i in v)
    return False


def tuple_with_mutable(v):
    """A tuple at some depth holding a non-immutable item (list, dict, set, ...)."""
    if isinstance(v, tuple):
        return any((not is_immutable(i)) for i in v)
    return False


def dotted(node):
    parts = []
    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value
    if isinstance(node, ast.Name):
        parts.append(node.id)
    return ".".join(reversed(parts))


def decorator_calls(decos, suffix):
    for d in decos:
        if isinstance(d, ast.Call) and dotted(d.func).split(".")[-1] == suffix:
            yield d
        elif dotted(d).split(".")[-1] == suffix:  # bare @pytest.fixture
            yield d


def try_literal(node):
    try:
        return True, ast.literal_eval(node)
    except Exception:
        return False, None


def parse_argnames(node):
    ok, v = try_literal(node)
    if not ok:
        return None
    if isinstance(v, str):
        return [s.strip() for s in v.split(",") if s.strip()]
    return list(v)


def module_bindings(tree):
    """Top-level names bound in a module, and the value node of each single-target Assign."""
    names, consts = set(), {}
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            names.add(node.name)
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            names.update((a.asname or a.name).split(".")[0] for a in node.names)
        elif isinstance(node, (ast.Assign, ast.AnnAssign, ast.AugAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            for t in targets:
                names.update(n.id for n in ast.walk(t) if isinstance(n, ast.Name))
            if isinstance(node, ast.Assign) and len(targets) == 1 and isinstance(targets[0], ast.Name):
                consts[targets[0].id] = node.value
    return names, consts


def parametrize_values(call, src, module_consts):
    """Return {argname: [(ok, value, source), ...]} or {argname: 'non-literal: ...'}."""
    args = list(call.args)
    kw = {k.arg: k.value for k in call.keywords}
    names_node = args[0] if args else kw.get("argnames")
    values_node = args[1] if len(args) > 1 else kw.get("argvalues")
    if names_node is None or values_node is None:
        return {}, False
    names = parse_argnames(names_node)
    if names is None:
        return {}, False
    indirect = "indirect" in kw
    out = {n: [] for n in names}
    if isinstance(values_node, ast.Name) and values_node.id in module_consts:
        values_node = module_consts[values_node.id]  # resolve a module-level `NAME = [...]`
    if not isinstance(values_node, (ast.List, ast.Tuple)):
        for n in names:
            out[n] = "non-literal argvalues: " + ast.get_source_segment(src, values_node)[:80]
        return out, indirect
    for elt in values_node.elts:
        if isinstance(elt, ast.Call) and dotted(elt.func).split(".")[-1] == "param":
            items = list(elt.args)
        elif len(names) == 1:
            items = [elt]
        elif isinstance(elt, (ast.Tuple, ast.List)):
            items = list(elt.elts)
        else:
            for n in names:
                if isinstance(out[n], list):
                    out[n].append((False, None, ast.get_source_segment(src, elt)[:80]))
            continue
        if len(names) == 1 and len(items) != 1:
            items = [ast.Tuple(elts=items, ctx=ast.Load())] if items else []
        for n, item in zip(names, items):
            ok, v = try_literal(item)
            seg = ast.get_source_segment(src, item) if hasattr(item, "lineno") else ast.unparse(item)
            out[n].append((ok, v, (seg or "")[:80]))
    return out, indirect


def own_scope_stores(fn):
    """Line numbers where each name is (re)bound in the test's own scope (nested scopes skipped)."""
    stores = {}

    def visit(node):
        for child in ast.iter_child_nodes(node):
            if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda, ast.ClassDef)):
                continue
            if isinstance(child, (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)):
                continue
            if isinstance(child, ast.Name) and isinstance(child.ctx, (ast.Store, ast.Del)):
                stores.setdefault(child.id, []).append(child.lineno)
            if isinstance(child, ast.ExceptHandler) and child.name:
                stores.setdefault(child.name, []).append(child.lineno)
            visit(child)

    for stmt in fn.body:
        visit(ast.Module(body=[stmt], type_ignores=[]))
    return stores


def assert_reads(test_expr):
    loads, bound = set(), set()
    for n in ast.walk(test_expr):
        if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load):
            loads.add(n.id)
        elif isinstance(n, ast.comprehension):
            for t in ast.walk(n.target):
                if isinstance(t, ast.Name):
                    bound.add(t.id)
        elif isinstance(n, ast.Lambda):
            a = n.args
            for arg in a.posonlyargs + a.args + a.kwonlyargs + [a.vararg, a.kwarg]:
                if arg is not None:
                    bound.add(arg.arg)
        elif isinstance(n, ast.NamedExpr):
            bound.add(n.target.id)
    return loads - bound


def asserts_in(fn):
    """Yield (assert_node, shadowed_names) for each assert anywhere in the test body.
    shadowed_names = names bound as parameters of nested defs/lambdas enclosing the assert."""

    def walk(node, shadow):
        for child in ast.iter_child_nodes(node):
            if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)):
                a = child.args
                names = {x.arg for x in a.posonlyargs + a.args + a.kwonlyargs + [a.vararg, a.kwarg] if x}
                yield from walk(child, shadow | names | {"<nested>"})
            elif isinstance(child, ast.Assert):
                yield child, shadow
                yield from walk(child, shadow)
            else:
                yield from walk(child, shadow)

    for stmt in fn.body:
        yield from walk(ast.Module(body=[stmt], type_ignores=[]), frozenset())


def test_params(fn):
    a = fn.args
    names = [x.arg for x in a.posonlyargs + a.args + a.kwonlyargs]
    names += [x.arg for x in (a.vararg, a.kwarg) if x]
    return names


class Module:
    def __init__(self, path, root):
        self.path = path
        self.root = root
        with open(path, encoding="utf-8") as f:
            self.src = f.read()
        self.tree = ast.parse(self.src, filename=path)
        self.top_names, self.consts = module_bindings(self.tree)

    def fixtures(self, scope_body):
        found = {}
        for node in scope_body:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                for d in decorator_calls(node.decorator_list, "fixture"):
                    name = node.name
                    params_node = None
                    if isinstance(d, ast.Call):
                        for k in d.keywords:
                            if k.arg == "name":
                                ok, v = try_literal(k.value)
                                if ok:
                                    name = v
                            if k.arg == "params":
                                params_node = k.value
                    found[name] = (node, params_node)
        return found


def describe_fixture(mod_src, fnode, params_node, rel):
    rets = []

    def visit(node):
        for child in ast.iter_child_nodes(node):
            if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda, ast.ClassDef)):
                continue
            if isinstance(child, (ast.Return, ast.Yield, ast.YieldFrom)) and child.value is not None:
                rets.append(child.value)
            visit(child)

    visit(fnode)
    desc = {"fixture_def": f"{rel}:{fnode.lineno}", "returns": [], "immutable": None}
    imm = []
    for r in rets:
        seg = ast.get_source_segment(mod_src, r) or ast.unparse(r)
        if seg.strip() == "request.param" and params_node is not None:
            ok, v = try_literal(params_node)
            if ok:
                desc["returns"].append("request.param from params=" + repr(v)[:80])
                imm.append(all(is_immutable(x) for x in v))
            else:
                desc["returns"].append("request.param from non-literal params")
                imm.append(None)
            continue
        ok, v = try_literal(r)
        desc["returns"].append(("literal " + repr(v)[:80]) if ok else ("expr " + seg[:80]))
        imm.append(is_immutable(v) if ok else None)
    if not rets:
        desc["returns"].append("no return/yield value (None)")
        imm.append(True)
    if imm and all(x is True for x in imm):
        desc["immutable"] = True
    elif any(x is False for x in imm):
        desc["immutable"] = False
    return desc


def conftest_chain(path, root):
    d = os.path.dirname(path)
    out = []
    while True:
        c = os.path.join(d, "conftest.py")
        if os.path.isfile(c) and c != path:
            out.append(c)
        if os.path.abspath(d) == os.path.abspath(root):
            break
        nd = os.path.dirname(d)
        if nd == d:
            break
        d = nd
    return out


_cache = {}


def load(path, root):
    if path not in _cache:
        _cache[path] = Module(path, root)
    return _cache[path]


def classify(name, fn, class_stack, mod, root):
    rel = os.path.relpath(mod.path, root)
    # 1. parametrize on the function, enclosing classes, module pytestmark
    deco_lists = [fn.decorator_list] + [c.decorator_list for c in reversed(class_stack)]
    for node in mod.tree.body:
        if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "pytestmark" for t in node.targets):
            v = node.value
            deco_lists.append(v.elts if isinstance(v, (ast.List, ast.Tuple)) else [v])
    for decos in deco_lists:
        for call in decorator_calls(decos, "parametrize"):
            if not isinstance(call, ast.Call):
                continue
            vals, indirect = parametrize_values(call, mod.src, mod.consts)
            if name in vals:
                v = vals[name]
                info = {"kind": "parametrize", "decorator_line": call.lineno, "indirect": indirect}
                if isinstance(v, str):
                    info.update(values=v, immutable=None, tuple_with_mutable=False)
                else:
                    info["values"] = [s for _, _, s in v]
                    if all(ok for ok, _, _ in v):
                        info["immutable"] = all(is_immutable(x) for _, x, _ in v)
                        info["tuple_with_mutable"] = any(tuple_with_mutable(x) for _, x, _ in v)
                    else:
                        info["immutable"] = None
                        info["tuple_with_mutable"] = any(ok and tuple_with_mutable(x) for ok, x, _ in v)
                return info
    # 2. fixture: enclosing classes, module, conftest chain
    for c in reversed(class_stack):
        fx = mod.fixtures(c.body)
        if name in fx:
            return {"kind": "fixture", **describe_fixture(mod.src, *fx[name], rel)}
    fx = mod.fixtures(mod.tree.body)
    if name in fx:
        return {"kind": "fixture", **describe_fixture(mod.src, *fx[name], rel)}
    for c in conftest_chain(mod.path, root):
        cm = load(c, root)
        fx = cm.fixtures(cm.tree.body)
        if name in fx:
            return {"kind": "fixture", **describe_fixture(cm.src, *fx[name], os.path.relpath(c, root))}
    if name in PYTEST_BUILTIN_FIXTURES:
        return {"kind": "pytest-builtin-fixture", "immutable": False if name != "request" else False}
    return {"kind": "unknown", "immutable": None}


def test_functions(tree):
    def walk(body, stack):
        for node in body:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name.startswith("test"):
                yield node, stack
            elif isinstance(node, ast.ClassDef):
                yield from walk(node.body, stack + [node])

    yield from walk(tree.body, [])


def scan_suite(root):
    stats = {"files": 0, "parse_errors": [], "tests": 0, "asserts": 0, "strict": 0, "loose": 0}
    hits = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in {".git", ".venv", "venv", "node_modules", "build"})
        for fn_name in sorted(filenames):
            if not (fn_name.endswith(".py") and (fn_name.startswith("test_") or fn_name.endswith("_test.py"))):
                continue
            path = os.path.join(dirpath, fn_name)
            try:
                mod = load(path, root)
            except SyntaxError as e:
                stats["parse_errors"].append(f"{os.path.relpath(path, root)}: {e}")
                continue
            stats["files"] += 1
            for fn, stack in test_functions(mod.tree):
                stats["tests"] += 1
                params = [p for p in test_params(fn) if p not in ("self", "cls")]
                stores = own_scope_stores(fn)
                for a, shadow in asserts_in(fn):
                    stats["asserts"] += 1
                    reads = assert_reads(a.test)
                    eligible = lambda s: bool(s) and "self" not in s and all(n in params and n not in shadow for n in s)
                    strict = eligible(reads)
                    # a builtin name counts as the builtin only if nothing in the test or module rebinds it
                    loose_set = {
                        n for n in reads
                        if not (n in BUILTINS and n not in params and n not in stores and n not in mod.top_names)
                    }
                    loose = eligible(loose_set)
                    if not (strict or loose):
                        continue
                    stats["strict"] += strict
                    stats["loose"] += loose
                    used = sorted(loose_set)
                    hits.append({
                        "suite": os.path.basename(root),
                        "file": os.path.relpath(path, root),
                        "test": ".".join([c.name for c in stack] + [fn.name]),
                        "def_line": fn.lineno,
                        "end_line": fn.end_lineno,
                        "assert_line": a.lineno,
                        "assert_src": ast.get_source_segment(mod.src, a),
                        "strict": strict,
                        "loose": loose,
                        "reads": sorted(reads),
                        "in_nested_def": "<nested>" in shadow,
                        "params": {
                            n: {
                                **classify(n, fn, stack, mod, root),
                                "rebound_before_assert": [l for l in stores.get(n, []) if l < a.lineno],
                                "rebound_anywhere": stores.get(n, []),
                            }
                            for n in used
                        },
                    })
    return stats, hits


def main():
    src_root, out = sys.argv[1], sys.argv[2]
    result = {}
    for s in SUITES:
        stats, hits = scan_suite(os.path.join(src_root, s))
        result[s] = {"stats": stats, "hits": hits}
        print(s, json.dumps(stats))
    with open(out, "w") as f:
        json.dump(result, f, indent=1, default=repr)


if __name__ == "__main__":
    main()
```

</details>
