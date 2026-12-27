"""Import each top-level module of one distribution, and name each warning
filter that the import left behind, who added it, and what it hides.

Usage: probe.py <distribution> [import name]
Prints one JSON line.
"""

import importlib
import importlib.metadata as md
import json
import sys
import threading
import traceback
import warnings

dist = sys.argv[1]
if len(sys.argv) > 2:
    names = [sys.argv[2]]
else:
    norm = lambda s: s.lower().replace("_", "-").replace(".", "-")
    names = sorted(
        {
            top
            for top, dists in md.packages_distributions().items()
            if norm(dist) in {norm(d) for d in dists}
            and top.isidentifier()
            and not top.startswith("_")
            and top not in {"tests", "test", "docs", "examples", "benchmarks"}
        }
    )


def filters():
    get = getattr(warnings, "_get_filters", None)
    return get() if get else warnings.filters


def show(f):
    action, message, category, module, lineno = f
    pat = lambda p: None if p is None else getattr(p, "pattern", p)
    return [action, pat(message), f"{category.__module__}.{category.__qualname__}", pat(module), lineno]


# As purba does: `always` first, then hold the filters.
warnings.simplefilter("always")
always = filters()[0]
held = list(filters())
hook, unraisable = threading.excepthook, sys.unraisablehook
shown_place = warnings.showwarning

calls = []


def wrap(name):
    real = getattr(warnings, name)

    def called(*args, **kwargs):
        frame = sys._getframe(1)
        while frame and "importlib" in frame.f_code.co_filename:
            frame = frame.f_back
        in_load = any(
            f.f_code.co_name == "<module>" and f.f_code.co_filename != __file__
            for f in iter_frames(frame)
        )
        calls.append(
            {
                "fn": name,
                "file": frame.f_code.co_filename.split("site-packages/")[-1],
                "line": frame.f_lineno,
                "in_load": in_load,
            }
        )
        return real(*args, **kwargs)

    setattr(warnings, name, called)


def iter_frames(frame):
    while frame:
        yield frame
        frame = frame.f_back


for fn in ("filterwarnings", "simplefilter", "resetwarnings"):
    wrap(fn)

# Every warning that a filter of a library would hide: the C and the Python
# paths both ask the filters, so ask them here with and without the new ones.
out = {"dist": dist, "names": names, "imported": [], "errors": {}}
try:
    out["version"] = md.version(dist)
except Exception:
    out["version"] = None
for name in names:
    try:
        importlib.import_module(name)
        out["imported"].append(name)
    except BaseException as error:  # an import may raise SystemExit
        out["errors"][name] = f"{type(error).__name__}: {str(error)[:160]}"

now = list(filters())
out["differs"] = now != held
new = [f for f in now if f not in held]
out["added"] = [show(f) for f in new]
where = now.index(always) if always in now else None
out["before_always"] = [show(f) for f in (now[:where] if where is not None else now)]
out["always_gone"] = where is None
out["reordered_only"] = now != held and not new
out["calls"] = calls
out["excepthook"] = threading.excepthook is not hook
out["unraisablehook"] = sys.unraisablehook is not unraisable
out["showwarning"] = warnings.showwarning is not shown_place
print("@@" + json.dumps(out))
