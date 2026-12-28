# PROTOTYPE (#1906), throwaway: seeds the generators that a case draws from.
#
# `name` seeds the generator of each library in KNOWN. `feed` seeds numpy by
# name, and gives a seed to each `random.Random` that asks for none. It keeps
# those that a load built, and seeds them again before each case.
import _random
import functools
import os
import random
import sys
import weakref
import zlib

FEED = MODE == "feed"
real_seed = random.Random.seed
real_setstate = random.Random.setstate
source = _random.Random()
sequence = {"n": 0, "forks": 0, "fed": 0}
now = {"key": 0, "loads": True, "own": False, "file": None}
kept = []  # (n, a weak reference) of each generator that a load built
given = set()
begun = {}


def derive(text):
    # The lowest 32 bits, which numpy takes, hold the key and the text.
    return (now["key"] << 32) | zlib.crc32(f"{now['key']} {text}".encode())


def faker():
    return sys.modules["faker.generator"].random


def numpy_state():
    state = sys.modules["numpy.random"].get_state(legacy=False)["state"]
    return state["key"].tobytes(), state["pos"]


# The module that holds the generator, how to seed it, and how to read its state.
KNOWN = {
    "numpy": (
        "numpy.random",
        lambda seed: numpy_seed(seed % 2**32),
        numpy_state,
    ),
    "faker": ("faker.generator", lambda seed: real_seed(faker(), seed), lambda: faker().getstate()),
    "factory_boy": (
        "factory.random",
        lambda seed: real_seed(sys.modules["factory.random"].randgen, seed),
        lambda: sys.modules["factory.random"].randgen.getstate(),
    ),
    "model_bakery": (
        "model_bakery.random_gen",
        lambda seed: real_seed(sys.modules["model_bakery.random_gen"].baker_random, seed),
        lambda: sys.modules["model_bakery.random_gen"].baker_random.getstate(),
    ),
}
if FEED:
    KNOWN = {"numpy": KNOWN["numpy"]}
HOLDS = {module: name for name, (module, _, _) in KNOWN.items()}
ready = set()  # the libraries whose import ended
numpy_seed = None


def gives(name, real, says):
    """Takes the place of a function that seeds, and notes a seed of the tester."""

    @functools.wraps(real)
    def seed(*args, **kwargs):
        if now["loads"] and not now["own"] and says(args, kwargs):
            if GIVEN == "any" or (asked() if GIVEN == "asked" else sys._getframe(1).f_code.co_filename == now["file"]):
                given.add(name)
        # A call with no value asks for a new seed, and `feed` answers it.
        if FEED and real.__name__ == "seed" and not now["own"] and not says(args, kwargs):
            return real(bits(32))
        return real(*args, **kwargs)

    return seed


def asked():
    """Whether the test module's own code called for the seed, directly or via a helper, and no import did."""
    frame = sys._getframe(2)
    while frame is not None:
        if frame.f_code.co_filename == now["file"]:
            return True
        if frame.f_code.co_filename.startswith("<frozen importlib"):
            return False
        frame = frame.f_back
    return False


def some(args, kwargs):
    return bool(args and args[0] is not None) or any(value is not None for value in kwargs.values())


random.seed = gives("random", random.seed, some)
random.setstate = gives("random", random.setstate, some)


def loaded(module):
    """The import of `module` ended. Seeds the generator that it holds."""
    global numpy_seed
    name = HOLDS.get(module)
    if name is None or name in ready or module not in sys.modules:
        return
    ready.add(name)
    if name == "numpy":
        held = sys.modules["numpy.random"]
        numpy_seed = held.seed
        held.seed = gives("numpy", held.seed, some)
        held.set_state = gives("numpy", held.set_state, some)
        if FEED:
            sys.modules["numpy.random.bit_generator"].randbits = bits
    KNOWN[name][1](derive(name))
    if not now["loads"]:
        begun[name] = KNOWN[name][2]()


def bits(count):
    sequence["fed"] += 1
    return source.getrandbits(count)


if FEED:

    @functools.wraps(real_seed)
    def seed(self, a=None, version=2):
        if a is None:
            # purba's own fork: the child keeps the state of this process.
            if now["own"]:
                return None
            a = bits(128)
            if now["loads"]:
                sequence["n"] += 1
                kept.append((sequence["n"], weakref.ref(self)))
        else:
            forget(self)
        return real_seed(self, a, version)

    @functools.wraps(real_setstate)
    def setstate(self, state):
        forget(self)
        return real_setstate(self, state)

    def forget(generator):
        kept[:] = [(n, ref) for n, ref in kept if ref() is not generator]

    random.Random.seed = seed
    random.Random.setstate = setstate

    def before():
        if not now["own"]:
            sequence["forks"] += 1

    def in_child():
        if not now["own"]:
            now["key"] = derive(f"fork {sequence['forks']}")
            sequence["forks"] = 0
            source.seed(derive("source"))
            real_seed(random._inst, now["key"])

    # After the hook of `random`, and before the hook of each library.
    os.register_at_fork(before=before, after_in_child=in_child)


def reseed(key):
    now["key"] = key
    source.seed(derive("source"))
    if "random" not in given:
        real_seed(random._inst, key)
    for name in ready - given:
        if name == "faker" and sys.modules["faker.generator"].Generator._global_seed not in (None, sentinel()):
            continue
        if name == "factory_boy" and sys.modules["factory.random"].randgen.state_set:
            continue
        KNOWN[name][1](derive(name))
    for n, ref in kept:
        if (generator := ref()) is not None:
            real_seed(generator, derive(n))


def sentinel():
    return sys.modules["faker.generator"].Sentinel


def states():
    held = {name: KNOWN[name][2]() for name in ready}
    held["random"] = random.getstate()
    return held


def load(key, file):
    """Before a module or a library loads."""
    given.clear()
    now.update(loads=True, file=file)
    reseed(key)
    begun.clear()


def case(key):
    """Before a case or a replay builds its inputs."""
    now["loads"] = False
    reseed(key)
    sequence.update(forks=0, fed=0)
    begun.clear()
    begun.update(states())


def drew():
    """What the case drew from since `case`."""
    held = states()
    names = sorted(name for name in held if held[name] != begun.get(name))
    if any(ref() is not None and ref().getstate() != first for ref, first in watched()):
        names.append("a generator that the load built")
    if sequence["fed"]:
        names.append(f"{sequence['fed']} generators with no seed")
    return ", ".join(names) or "nothing"


def watched():
    for n, ref in kept:
        if ref() is not None:
            fresh = _random.Random(derive(n)).getstate()
            yield ref, (3, fresh, None)


def before_own_fork():
    now["own"] = True
    held = {"random": random.getstate()}
    if not FEED and "faker" in ready:
        held["faker"] = faker().getstate()
    return held


def after_own_fork(held):
    if held is not None:
        real_setstate(random._inst, held["random"])
        if "faker" in held:
            real_setstate(faker(), held["faker"])
    now["own"] = False
