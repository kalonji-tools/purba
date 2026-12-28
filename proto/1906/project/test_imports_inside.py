from say import hold, say


def test_imports_inside() -> None:
    hold()
    import faker
    import numpy as np

    say("first import in the test", "numpy's np.random", np.random.random())
    say("first import in the test", "default_rng() in the test", np.random.default_rng().random())
    got = say("first import in the test", "Faker", faker.Faker().pyint(0, 10**6))
    assert got != -1
    assert got != -2
