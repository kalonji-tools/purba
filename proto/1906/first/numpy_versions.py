import numpy, numpy.random.bit_generator as b
had = getattr(b, "randbits", None)
if had is None:
    print(numpy.__version__, "no name randbits")
else:
    b.randbits = lambda count: 7
    print(numpy.__version__, "feeds default_rng():", numpy.random.default_rng().random() == numpy.random.default_rng().random())
