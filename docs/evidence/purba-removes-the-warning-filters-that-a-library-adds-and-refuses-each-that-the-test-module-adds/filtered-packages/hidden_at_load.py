"""Import a package, and count the warnings that its own kept filters hid in that load."""
import importlib, json, sys, warnings
names = sys.argv[1:]
warnings.simplefilter("always")
real = warnings.filterwarnings, warnings.simplefilter
shown = []
warnings._showwarnmsg_impl = lambda m: shown.append(f"{m.category.__name__}: {str(m.message)[:90]} ({m.filename.split('site-packages/')[-1]}:{m.lineno})")
mode = names.pop(0)
if mode == "drop":  # a library's filter outside catch_warnings has no effect
    depth = [0]
    enter, leave = warnings.catch_warnings.__enter__, warnings.catch_warnings.__exit__
    def e(self): depth[0] += 1; return enter(self)
    def x(self, *a): depth[0] -= 1; return leave(self, *a)
    warnings.catch_warnings.__enter__, warnings.catch_warnings.__exit__ = e, x
    warnings.filterwarnings = lambda *a, **k: real[0](*a, **k) if depth[0] else None
    warnings.simplefilter = lambda *a, **k: real[1](*a, **k) if depth[0] else None
for n in names:
    try: importlib.import_module(n)
    except BaseException as err: print("ERR", n, type(err).__name__)
print(mode, len(shown)); [print("  ", s) for s in sorted(set(shown))]
