import gc, importlib, sys, time
base = len(gc.get_objects())
for name in sys.argv[1:]:
    try: importlib.import_module(name)
    except ImportError as err: print("no", name)
took = []
for _ in range(5):
    a = time.perf_counter(); gc.collect(); took.append((time.perf_counter() - a) * 1000)
print(sys.argv[1:], len(gc.get_objects()), "objects; first %.1f ms, median %.1f ms" % (took[0], sorted(took)[2]))
