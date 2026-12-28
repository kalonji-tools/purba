"""Which generators follow one seed when purba feeds each unseeded one.

`feed` answers for the entropy that an unseeded generator asks for: the `None`
that `random.Random.seed` gets, and the `randbits` that numpy's SeedSequence
calls. A seed that the tester gave stays as it is. Each run forks two children
after the load, as a case and its replay.
"""

import os
import random
import sys

if "feed" in sys.argv:
    source = random.Random(1234)
    given = random.Random.seed

    def seed(self, a=None, version=2):
        if self is source:
            return given(self, a, version)
        return given(self, source.getrandbits(128) if a is None else a, version)

    random.Random.seed = seed
    import numpy.random.bit_generator as bits

    print("numpy asks for entropy by", bits.randbits)
    bits.randbits = source.getrandbits
    random.seed()

import uuid  # noqa: E402

import factory.random  # noqa: E402
import faker  # noqa: E402
import numpy as np  # noqa: E402

UNSEEDED = random.Random()
SEEDED = random.Random(42)
RNG = np.random.default_rng()
FAKE = faker.Faker()


def draws():
    return {
        "random": random.random(),
        "numpy legacy": np.random.random(),
        "Faker shared": FAKE.pyint(0, 10**6),
        "factory_boy": factory.random.randgen.random(),
        "Random() at the top": UNSEEDED.random(),
        "Random(42) at the top": SEEDED.random(),
        "default_rng() at the top": RNG.random(),
        "Random() in the test": random.Random().random(),
        "default_rng() in the test": np.random.default_rng().random(),
        "uuid4()": uuid.uuid4().hex[:8],
    }


sys.stdout.flush()
for child in ("case", "replay"):
    pid = os.fork()
    if pid == 0:
        for name, value in draws().items():
            print(child, name, value if isinstance(value, (str, int)) else f"{value:.6f}", sep="\t")
        sys.stdout.flush()
        os._exit(0)
    os.waitpid(pid, 0)
