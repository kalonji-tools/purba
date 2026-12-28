# PROTOTYPE (#1906), throwaway: what seeding costs one case.
# usage: step.py name|feed crates/execution/src/proto_seeds.py
import random
import sys
import time

mode = sys.argv[1]
names = {"MODE": mode, "GIVEN": "own", "__name__": "purba seeds"}
exec(compile(open(sys.argv[2]).read(), "<purba seeds>", "exec"), names)
names["load"](1, None)
import numpy.random, faker, factory.random
for module in ("numpy.random", "faker.generator", "factory.random"):
    names["loaded"](module)
best = 9e9
for _ in range(200):
    start = time.perf_counter()
    names["case"](5)
    best = min(best, time.perf_counter() - start)
print(f"{mode}: one case with numpy, Faker and factory_boy loaded: {best * 1e6:.0f} us at least")
