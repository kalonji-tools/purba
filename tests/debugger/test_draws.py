import random

from debugger import in_case, trace
from own import fork

top = random.Random()
trace()


def test_draws() -> None:
    in_case()
    drawn = [random.Random().random(), top.random(), random.random()]
    random.seed(7)
    fork()
    assert len(drawn) == 3
