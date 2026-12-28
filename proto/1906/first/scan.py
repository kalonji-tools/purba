"""What a scan of live objects finds, in which order, and at what cost."""

import gc
import random
import sys
import time

import django
from django.conf import settings

settings.configure()
django.setup()

import factory.random  # noqa: E402
import faker  # noqa: E402
import faker.generator  # noqa: E402
import model_bakery.random_gen as bakery  # noqa: E402
import numpy as np  # noqa: E402

MODULE_RANDOM = random.Random()
MODULE_RNG = np.random.default_rng()
MODULE_STATE = np.random.RandomState()
FAKE = faker.Faker()
FAKE_OWN = faker.Faker()
FAKE_OWN.seed_instance()

NAMES = {
    id(random._inst): "random",
    id(np.random.mtrand._rand): "numpy legacy",
    id(faker.generator.random): "Faker shared",
    id(factory.random.randgen): "factory_boy",
    id(bakery.baker_random): "model_bakery",
    id(MODULE_RANDOM): "module Random()",
    id(MODULE_RNG): "module default_rng()",
    id(MODULE_STATE): "module RandomState()",
    id(FAKE_OWN.random): "Faker seed_instance()",
}


def scan():
    kinds = (random.Random, np.random.Generator, np.random.RandomState)
    return [
        found
        for found in gc.get_objects()
        if isinstance(found, kinds) and not isinstance(found, random.SystemRandom)
    ]


start = time.perf_counter()
found = scan()
took = time.perf_counter() - start
print(sys.version.split()[0], "numpy", np.__version__, "faker", faker.VERSION)
print(f"objects {len(gc.get_objects())}, scan {took * 1000:.1f} ms")
print("in this order:", [NAMES.get(id(one), f"? {type(one).__module__}.{type(one).__name__}") for one in found])
print("missed:", [name for key, name in NAMES.items() if key not in {id(one) for one in found}])

# Can purba tell that a case drew? The state before and after one draw.
for name, get, draw in (
    ("random", random.getstate, random.random),
    ("numpy legacy", lambda: str(np.random.get_state()[1:3]), np.random.random),
    ("Faker shared", faker.generator.random.getstate, FAKE.pyint),
):
    before = get()
    same = get() == before
    draw()
    print(f"{name}: no draw -> same state {same}; one draw -> same state {get() == before}")

start = time.perf_counter()
for _ in range(1000):
    random.getstate() == random.getstate()
print(f"two getstate and a compare: {(time.perf_counter() - start) * 1000:.1f} us")
start = time.perf_counter()
for _ in range(1000):
    random.seed(7)
print(f"random.seed: {(time.perf_counter() - start) * 1000:.1f} us")
